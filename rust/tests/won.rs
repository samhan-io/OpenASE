//! Local UDP fixtures for retail Half-Life. No external servers are contacted.
use openase::a2s::{won_ping, won_status};
use std::{net::UdpSocket, thread, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(2);

#[test]
fn retail_clients_keep_their_own_directory_and_do_not_launch_steam() {
    use openase::{
        catalog::{Master, Protocol, game},
        launch::join_args,
        masters::configured_game,
        model::Server,
        settings::GameSettings,
    };
    for (id, folder) in [
        ("ase-half-life", "valve"),
        ("ase-counter-strike-retail", "cstrike"),
        ("ase-day-of-defeat-retail", "dod"),
        ("ase-gunman-chronicles", "rewolf"),
    ] {
        let definition = game(id).unwrap();
        assert_eq!(definition.protocol, Protocol::Won);
        assert!(definition.steam_appid.is_none());
        assert_eq!(definition.masters.len(), 2);
        let settings = GameSettings {
            player_name: "Player One".into(),
            master_servers: Some(vec!["127.0.0.1:27010".into()]),
            ..Default::default()
        };
        let custom = configured_game(definition, &settings);
        assert_eq!(
            custom.masters,
            [Master::Won {
                address: "127.0.0.1:27010".into(),
                folder: folder.into()
            }]
        );
        let server = Server::new(id, "192.0.2.1", 27018);
        assert_eq!(
            join_args(definition, &settings, &server, "two words"),
            [
                "+name",
                "Player One",
                "+password",
                "two words",
                "+connect",
                "192.0.2.1:27018"
            ]
        );
        assert_eq!(
            join_args(definition, &GameSettings::default(), &server, ""),
            ["+connect", "192.0.2.1:27018"]
        );
    }
}

fn fixture(exchanges: Vec<(&'static [u8], &'static [u8])>) -> (u16, thread::JoinHandle<()>) {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let worker = thread::spawn(move || {
        for (command, reply) in exchanges {
            let mut buffer = [0; 128];
            let (len, peer) = socket.recv_from(&mut buffer).unwrap();
            assert_eq!(&buffer[..len], [&[255; 4][..], command, &[0]].concat());
            socket
                .send_to(&[&[255; 4][..], reply].concat(), peer)
                .unwrap();
        }
    });
    (port, worker)
}

#[test]
fn retail_details_players_and_rules() {
    let (port, worker) = fixture(vec![
        (
            b"details",
            b"mlocal\0Classic\0de_dust\0cstrike\0Counter-Strike\0\x01\x10\x2edw\x01\x00",
        ),
        (b"players", b"D\x01\x00Alice\0\x05\0\0\0\0\0\x80\x3f"),
        (b"rules", b"E\x01\x00mp_timelimit\x0030\0"),
    ]);
    let (server, _) = won_status("ase-counter-strike-retail", "127.0.0.1", port, TIMEOUT).unwrap();
    worker.join().unwrap();
    assert_eq!(server.mod_name, "cstrike");
    assert_eq!(server.rules["protocol"], "46");
    assert_eq!(server.rules["mp_timelimit"], "30");
    assert!(server.password);
    assert_eq!(server.players[0].name, "Alice");
    assert_eq!(server.players[0].score, 5);
}

#[test]
fn retail_ping_accepts_short_info_and_rejects_truncation() {
    for (reply, valid) in [
        (&b"Clocal\0Game\0map\0rewolf\0Gunman\0\0\x08"[..], true),
        (b"mlocal\0Game", false),
    ] {
        let (port, worker) = fixture(vec![(b"details", reply)]);
        assert_eq!(won_ping("127.0.0.1", port, TIMEOUT).is_ok(), valid);
        worker.join().unwrap();
    }
}

#[test]
fn rejects_other_games_and_steam_protocols_before_followup_queries() {
    for reply in [
        &b"Clocal\0Game\0map\0dod\0DoD\0\0\x08\x2e"[..],
        b"Clocal\0Game\0map\0valve\0HL\0\0\x08\x2f",
    ] {
        let (port, worker) = fixture(vec![(b"details", reply)]);
        let result = won_status("ase-half-life", "127.0.0.1", port, TIMEOUT);
        worker.join().unwrap();
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
    }
}
