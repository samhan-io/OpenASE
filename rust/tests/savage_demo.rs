//! Savage demo direct status and launch arguments.

use std::io::ErrorKind;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Protocol, game};
use openase::launch::{join, join_args};
use openase::model::Server;
use openase::query::{QueryOptions, query_server};
use openase::savage::REQUEST_PLAYERS;
use openase::settings::GameSettings;

const DEMO: &str = "ase-savage-demo";

#[test]
fn savage_demo_catalog_and_join() {
    let demo = game(DEMO).unwrap();
    assert_eq!(demo.protocol, Protocol::Savage);
    assert_eq!(demo.default_port, 11235);
    assert_eq!(demo.exe_names, ["Savage_demo.EXE"]);
    assert!(demo.masters.is_empty());

    let server = Server::new(DEMO, "demo.example", 11236);
    let settings = GameSettings {
        player_name: "Player Name".into(),
        ..GameSettings::default()
    };
    assert_eq!(
        join_args(demo, &settings, &server, "server password"),
        ["set", "autoexec", "connect demo.example:11236"]
    );
}

#[test]
fn savage_demo_rejects_addresses_that_cannot_be_passed_to_autoexec() {
    let demo = game(DEMO).unwrap();
    let settings = GameSettings::default();
    for (host, port) in [
        ("bad host", 11235),
        ("bad;host", 11235),
        ("bad%host", 11235),
        ("", 11235),
        ("127.0.0.1", 0),
        ("::1", 11235),
    ] {
        let server = Server::new(DEMO, host, port);
        assert_eq!(
            join(demo, &settings, &server, "").unwrap_err().kind(),
            ErrorKind::InvalidInput,
            "{host}:{port}"
        );
    }
}

#[test]
fn savage_demo_status_requires_demo_in_the_advertised_name() {
    let server = loopback_status(DEMO, "^900Savage DeMo");
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.name, "Savage DeMo");
    assert_eq!(server.map, "eden");
    assert_eq!(server.game_type, "RTSS");
    assert_eq!(server.num_players, 1);
    assert_eq!(server.players[0].name, "Player");
    assert_eq!(server.join_port, server.port);
    assert!(!loopback_status(DEMO, "Savage Retail").online);
    assert!(loopback_status("savage", "Savage Retail").online);
}

fn loopback_status(game_id: &str, name: &str) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let port = socket.local_addr().unwrap().port();
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut buffer = [0; 32];
            let (size, peer) = socket.recv_from(&mut buffer).unwrap();
            assert_eq!(buffer[..size], REQUEST_PLAYERS);

            let mut reply = b"\x9e\x4c\x23\x00\x00\xcf\x0c\x76\x46\x00\x00\xffname\xfe".to_vec();
            reply.extend_from_slice(name.as_bytes());
            reply.extend_from_slice(
                b"\xffworld\xfeeden\xffgametype\xfeRTSS\xffplayers\xfeTeam 1 (human)\nPlayer\n\0",
            );
            socket.send_to(&reply, peer).unwrap();
        });
        query_server(
            game(game_id).unwrap(),
            "127.0.0.1",
            port,
            &QueryOptions {
                timeout: Duration::from_secs(2),
                pings: 1,
                retries: 0,
            },
        )
    })
}
