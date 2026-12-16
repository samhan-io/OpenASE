//! Battlefield 2 Demo status and manual connection address over loopback.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Protocol, game};
use openase::model::Server;
use openase::query::{QueryOptions, query_server};

const DEMO: &str = "ase-battlefield-2-demo";

#[test]
fn battlefield_2_demo_uses_its_own_catalog_entry() {
    let demo = game(DEMO).unwrap();
    assert_eq!(demo.protocol, Protocol::Gamespy3);
    assert_eq!(demo.gamespy_name, "battlefield2d");
    assert_eq!(demo.default_port, 29900);
    assert!(demo.masters.is_empty());
    assert!(demo.join.is_empty());
    assert!(
        demo.exe_names
            .iter()
            .any(|exe| exe.eq_ignore_ascii_case("BF2.exe"))
    );
    assert!(demo.registry.iter().any(|entry| {
        entry.key.eq_ignore_ascii_case(
            r"HKEY_LOCAL_MACHINE\SOFTWARE\Electronic Arts\EA Games\Battlefield 2 Demo",
        ) && entry.value.eq_ignore_ascii_case("InstallDir")
            && entry.exe.eq_ignore_ascii_case("BF2.exe")
    }));

    let retail = game("bf2").unwrap();
    assert_eq!(retail.protocol, Protocol::Gamespy3);
    assert!(!retail.masters.is_empty());
    assert!(!retail.join.is_empty());
}

#[test]
fn battlefield_2_demo_status_reports_the_manual_connection_address() {
    let demo = game(DEMO).unwrap();
    assert!(!loopback_status(game("bf2").unwrap(), Some("battlefield2d"), Some("16567")).online);
    for (name, port) in [("battlefield2d", "16567"), ("BATTLEFIELD2D", "16572")] {
        let server = loopback_status(demo, Some(name), Some(port));
        assert!(server.online, "{:?}", server.error);
        assert_eq!(server.name, "Gulf of Oman demo");
        assert_eq!(server.map, "gulf_of_oman");
        assert_eq!(server.game_type, "gpm_cq");
        assert_eq!(server.join_address(), format!("127.0.0.1:{port}"));
    }
}

#[test]
fn battlefield_2_demo_requires_the_demo_identity_and_a_valid_game_port() {
    let demo = game(DEMO).unwrap();
    for (name, port) in [
        (Some("battlefield2"), Some("16567")),
        (None, Some("16567")),
        (Some("battlefield2d"), None),
        (Some("battlefield2d"), Some("0")),
        (Some("battlefield2d"), Some("65536")),
        (Some("battlefield2d"), Some("invalid")),
    ] {
        assert!(
            !loopback_status(demo, name, port).online,
            "accepted gamename={name:?} hostport={port:?}"
        );
    }
}

fn loopback_status(game: &Game, name: Option<&str>, port: Option<&str>) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let query_port = socket.local_addr().unwrap().port();

    // One final GameSpy v3 packet with a rules section.
    let mut reply = b"\x00\x04\x05\x06\x07splitnum\0\x80\0".to_vec();
    reply.extend_from_slice(
        b"hostname\0Gulf of Oman demo\0mapname\0gulf_of_oman\0gametype\0gpm_cq\0",
    );
    for (key, value) in [("gamename", name), ("hostport", port)] {
        if let Some(value) = value {
            reply.extend_from_slice(format!("{key}\0{value}\0").as_bytes());
        }
    }
    reply.push(0);

    thread::scope(|scope| {
        scope.spawn(|| {
            let mut buffer = [0; 32];
            let (size, peer) = socket.recv_from(&mut buffer).unwrap();
            assert_eq!(
                &buffer[..size],
                b"\xfe\xfd\0\x04\x05\x06\x07\xff\xff\xff\x01"
            );
            let (_, challenge_peer) = socket.recv_from(&mut buffer).unwrap();
            assert_eq!(peer, challenge_peer);
            socket.send_to(&reply, peer).unwrap();
        });
        let server = query_server(
            game,
            "127.0.0.1",
            query_port,
            &QueryOptions {
                timeout: Duration::from_secs(2),
                pings: 1,
                retries: 0,
            },
        );
        assert_eq!(server.port, query_port);
        server
    })
}
