//! Loopback ASE status and join arguments for games with multiple editions.
//! The EYE1 replies are constructed fixtures.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Protocol, game};
use openase::launch::join_args;
use openase::model::Server;
use openase::query::{QueryOptions, query_server};
use openase::settings::GameSettings;

const IGI: &str = "ase-igi2";
const IGI_DEMO: &str = "ase-igi2-demo";
const PURGE: &str = "ase-purge-jihad";
const PURGE_DEMO: &str = "ase-purge-demo";

#[test]
fn direct_query_catalog_distinguishes_igi_game_port_and_purge_query_port() {
    for (id, tag, port, offset) in [
        (IGI, "igi2", 26001, 123),
        (IGI_DEMO, "igi2", 26001, 123),
        (PURGE, "purge", 27777, 0),
        (PURGE_DEMO, "purge", 27777, 0),
    ] {
        let definition = game(id).unwrap();
        assert_eq!(definition.protocol, Protocol::Ase, "{id}");
        assert_eq!(definition.ase_name, tag, "{id}");
        assert_eq!(definition.default_port, port, "{id}");
        assert_eq!(definition.query_port_offset, offset, "{id}");
    }
}

#[test]
fn ase_status_identifies_igi_and_purge_editions_by_tag_and_version() {
    for (id, tag, version, other_version, other_tag) in [
        (IGI, "igi2", "1.0", "0.9", "purge"),
        (IGI_DEMO, "igi2", "0.4", "1.0", "purge"),
        (PURGE, "purge", "2.0.1", "2.0.1d", "igi2"),
        (PURGE_DEMO, "purge", "2.0.1d", "2.0.1", "igi2"),
    ] {
        let definition = game(id).unwrap();
        let status = loopback_status(definition, tag, version);
        assert!(status.online, "{id}: {:?}", status.error);
        assert_eq!(status.name, "Test server");
        assert_eq!(status.map, "Test map");
        assert_eq!(status.rule("version"), Some(version));
        assert!(status.password);
        assert_eq!(status.max_players, Some(16));

        assert!(
            !loopback_status(definition, tag, other_version).online,
            "{id}"
        );
        assert!(
            !loopback_status(definition, other_tag, version).online,
            "{id}"
        );
    }
    assert!(!loopback_status(game(IGI_DEMO).unwrap(), "igi2", "0.3").online);
}

#[test]
fn direct_join_uses_igi_game_port_and_purge_advertised_port() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    for (id, version) in [(IGI, "1.2"), (IGI_DEMO, "0.9")] {
        let definition = game(id).unwrap();
        let status = loopback_status(definition, "igi2", version);
        assert!(status.online, "{id}: {:?}", status.error);
        assert_eq!(status.join_port, status.port);
        let port_arg = format!("port{}", status.join_port);
        assert_eq!(
            join_args(definition, &GameSettings::default(), &status, ""),
            ["ip127.0.0.1", port_arg.as_str()]
        );
        assert_eq!(
            join_args(definition, &settings, &status, "two words"),
            [
                "ip127.0.0.1",
                &port_arg,
                "playerPlayer One",
                "passwordtwo words"
            ]
        );
    }

    for (id, version) in [(PURGE, "2.0.1"), (PURGE_DEMO, "2.0.1d")] {
        let definition = game(id).unwrap();
        let status = loopback_status_with_port(definition, "purge", version, Some(27888));
        assert!(status.online, "{id}: {:?}", status.error);
        assert_eq!(status.join_port, 27888);
        let base_args = ["+ASE", "1", "+ASE_IP", "127.0.0.1", "+ASE_Port", "27888"];
        assert_eq!(
            join_args(definition, &GameSettings::default(), &status, ""),
            base_args
        );
        assert_eq!(
            join_args(definition, &settings, &status, "two words"),
            [
                base_args.as_slice(),
                &["+ASE_PW", "two words", "+ASE_Name", "Player One"]
            ]
            .concat()
        );
        assert!(!loopback_status_with_port(definition, "purge", version, Some(0)).online);
    }
}

#[test]
fn sacred_and_pandora_require_their_own_tag_and_a_playable_port() {
    for (id, tag, query, port, password) in [
        ("ase-sacred-underworld", "sacrund", 2004, 2006, true),
        (
            "ase-splinter-cell-pandora-tomorrow",
            "scpt",
            2346,
            2456,
            false,
        ),
    ] {
        let game = game(id).unwrap();
        assert_eq!(game.default_port, query);
        let status = loopback_status_with_port(game, tag, "1", Some(port));
        assert!(status.online);
        assert_eq!(status.join_port, port);
        let mut expected = vec!["+connect".to_owned(), format!("127.0.0.1:{port}")];
        if password {
            expected.extend(["+password".to_owned(), "two words".to_owned()]);
        }
        assert_eq!(
            join_args(game, &GameSettings::default(), &status, "two words"),
            expected
        );
        assert!(!loopback_status_with_port(game, tag, "1", Some(0)).online);
        assert!(!loopback_status_with_port(game, "other", "1", Some(port)).online);
    }
}

#[test]
fn racing_clients_and_scrapland_choose_matching_hosts() {
    let settings = GameSettings {
        player_name: "Test Player".into(),
        ..Default::default()
    };
    for demo in [false, true] {
        let suffix = if demo { "-demo" } else { "" };
        for (id, tag, version, offset) in [
            (
                "xpand-rally",
                "xpandrally",
                if demo { "0.9.0.0en" } else { "1.0" },
                123,
            ),
            (
                "scrapland",
                if demo { "scraplandd" } else { "scrapland" },
                "1",
                123,
            ),
            ("cross-racing-championship-2005", "crc2005", "1", 0),
        ] {
            let g = game(&format!("ase-{id}{suffix}")).unwrap();
            assert_eq!(g.query_port_offset, offset);
            let s = loopback_status(g, tag, version);
            assert!(s.online, "{id} {:?}", s.error);
            let args = join_args(g, &settings, &s, "two words");
            match id {
                "xpand-rally" => {
                    assert_eq!(
                        args,
                        [
                            "-join",
                            "127.0.0.1",
                            "-password",
                            "two words",
                            "-profile",
                            "Test Player"
                        ]
                    );
                    assert!(
                        !loopback_status(g, tag, if demo { "1.0" } else { "0.9.0.0en" }).online
                    );
                }
                "scrapland" => {
                    assert!(
                        !loopback_status(g, if demo { "scrapland" } else { "scraplandd" }, version)
                            .online
                    );
                    assert_eq!(
                        args,
                        [
                            "-JoinServerOnStartup:1",
                            &format!("-DefaultServerPort:{}", s.port),
                            "-DefaultServerAddress:127.0.0.1",
                            "-PlayerName:Test Player"
                        ]
                    );
                }
                _ => assert_eq!(
                    args,
                    [
                        "+connect",
                        &s.address(),
                        "+name",
                        "Test Player",
                        "+password",
                        "two words"
                    ]
                ),
            }
        }
    }
}

fn loopback_status(definition: &Game, tag: &str, version: &str) -> Server {
    loopback_status_with_port(definition, tag, version, None)
}

fn loopback_status_with_port(
    definition: &Game,
    tag: &str,
    version: &str,
    advertised_port: Option<u16>,
) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let query_port = socket.local_addr().unwrap().port();
    let address_port = query_port - definition.query_port_offset;
    let advertised_port = advertised_port.unwrap_or(address_port);
    let mut reply = b"EYE1".to_vec();
    for value in [
        tag,
        &advertised_port.to_string(),
        "Test server",
        "Test mode",
        "Test map",
        version,
        "1",
        "0",
        "16",
        "",
    ] {
        reply.push(u8::try_from(value.len() + 1).unwrap());
        reply.extend_from_slice(value.as_bytes());
    }
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut buffer = [0; 128];
            let (size, peer) = socket.recv_from(&mut buffer).unwrap();
            assert_eq!(&buffer[..size], b"s");
            socket.send_to(&reply, peer).unwrap();
        });
        query_server(
            definition,
            "127.0.0.1",
            address_port,
            &QueryOptions {
                timeout: Duration::from_secs(2),
                pings: 1,
                retries: 0,
            },
        )
    })
}
