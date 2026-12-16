use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Protocol, game};
use openase::launch::join_args;
use openase::model::Server;
use openase::query::{QueryOptions, query_server};
use openase::settings::GameSettings;

// Captured from the stock MTA 0.5 Linux dedicated server, Patch 1 Hotfix.
const VICE_CITY_REPLY: &[u8] = b"EYE1\x04mta\x052003\x0fMTA 0.5 Server\x07MTA:VC\x17Vice City : Deathmatch\x040.5\x020\x020\x0326\x02 \x02 \x0dListenServer\x03no\x01";

#[test]
fn classic_mta_queries_ase_and_passes_the_game_port_to_the_client() {
    let classic = game("ase-multi-theft-auto").unwrap();
    assert_eq!(classic.protocol, Protocol::Ase);
    assert_eq!(classic.ase_name, "mta");
    assert_eq!(classic.default_port, 2003);
    assert_eq!(classic.query_port_offset, 123);
    assert!(classic.masters.is_empty());

    let server = loopback_status(classic, VICE_CITY_REPLY);
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.name, "MTA 0.5 Server");
    assert_eq!(server.map, "Vice City : Deathmatch");
    assert_eq!(server.game_type, "MTA:VC");
    assert_eq!(server.rule("version"), Some("0.5"));
    assert_eq!(server.rule("ListenServer"), Some("no"));
    assert_eq!(server.max_players, Some(26));
    assert_eq!(server.join_port, server.port);

    let address = server.address();
    assert_eq!(
        join_args(classic, &GameSettings::default(), &server, ""),
        ["+connect", address.as_str()]
    );
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    assert_eq!(
        join_args(classic, &settings, &server, "two words"),
        [
            "+connect",
            &address,
            "+name",
            "Player One",
            "+password",
            "two words"
        ]
    );
}

#[test]
fn direct_status_distinguishes_the_three_mta_editions() {
    let classic = game("ase-multi-theft-auto").unwrap();
    let san_andreas = game("mta").unwrap();
    let gta3 = game("ase-gta3-mta").unwrap();
    let classic_gta3 = eye1_reply("mta", "GTA3:MTA", "0.4.1");
    let early_gta3 = eye1_reply("gta3mta", "GTA3:MTA", "0.3");
    // MTA:SA lets scripts change the game type, including to a classic name.
    let modern = eye1_reply("mta", "MTA:VC", "1.6");
    let ambiguous = eye1_reply("mta", "Freeroam", "0.5");

    assert!(loopback_status(classic, &classic_gta3).online);
    assert!(loopback_status(gta3, &early_gta3).online);
    assert!(loopback_status(san_andreas, &modern).online);
    assert!(!loopback_status(gta3, &classic_gta3).online);
    assert!(!loopback_status(classic, &early_gta3).online);
    assert!(!loopback_status(classic, &modern).online);
    assert!(!loopback_status(san_andreas, VICE_CITY_REPLY).online);
    assert!(!loopback_status(san_andreas, &early_gta3).online);
    assert!(!loopback_status(classic, &ambiguous).online);
    assert!(!loopback_status(san_andreas, &ambiguous).online);
}

fn eye1_reply(tag: &str, mode: &str, version: &str) -> Vec<u8> {
    let mut reply = b"EYE1".to_vec();
    for value in [
        tag,
        "2003",
        "Test server",
        mode,
        "Test map",
        version,
        "0",
        "0",
        "26",
        "",
    ] {
        reply.push(u8::try_from(value.len() + 1).unwrap());
        reply.extend_from_slice(value.as_bytes());
    }
    reply
}

fn loopback_status(definition: &Game, reply: &[u8]) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let game_port = socket.local_addr().unwrap().port() - definition.query_port_offset;
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut query = [0; 8];
            let (len, peer) = socket.recv_from(&mut query).unwrap();
            assert_eq!(&query[..len], b"s");
            socket.send_to(reply, peer).unwrap();
        });
        let server = query_server(
            definition,
            "127.0.0.1",
            game_port,
            &QueryOptions {
                timeout: Duration::from_secs(2),
                pings: 1,
                retries: 0,
            },
        );
        assert_eq!(server.port, game_port);
        server
    })
}
