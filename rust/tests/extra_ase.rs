//! Loopback ASE status and client arguments for legacy multiplayer releases.
//! The EYE1 packets are constructed fixtures.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Protocol, game};
use openase::launch::join_args;
use openase::model::Server;
use openase::query::{QueryOptions, query_server};
use openase::settings::GameSettings;

#[test]
fn legacy_clients_query_the_ase_socket_and_join_the_game_socket() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..Default::default()
    };
    for (id, tag, foreign_tag, game_port, query_port, supports_name) in [
        (
            "ase-battlecruiser-millennium-gold",
            "bcm",
            "bcg",
            2302,
            2425,
            true,
        ),
        ("ase-universal-combat", "bcg", "bcm", 2302, 2425, true),
        ("ase-new-world-order", "nwo", "bcm", 27015, 27138, false),
    ] {
        let definition = game(id).unwrap();
        assert_eq!(definition.protocol, Protocol::Ase, "{id}");
        assert_eq!(definition.ase_name, tag, "{id}");
        assert_eq!(definition.default_port, game_port, "{id}");
        assert_eq!(definition.query_port_offset, query_port - game_port, "{id}");

        let server = loopback_status(definition, tag);
        assert!(server.online, "{id}: {:?}", server.error);
        assert_eq!(server.name, "Test server");
        assert_eq!(server.map, "Test map");
        assert_eq!(server.rule("game"), Some(tag));
        assert_eq!(server.join_port, server.port);
        let address = server.address();
        assert_eq!(
            join_args(definition, &GameSettings::default(), &server, ""),
            ["+connect", address.as_str()],
            "{id}"
        );
        let mut expected = vec!["+connect", address.as_str()];
        if supports_name {
            expected.extend(["+name", "Player One"]);
        }
        expected.extend(["+password", "two words"]);
        assert_eq!(
            join_args(definition, &settings, &server, "two words"),
            expected,
            "{id}"
        );

        let foreign = loopback_status(definition, foreign_tag);
        assert!(!foreign.online, "{id} accepted {foreign_tag}");
        assert_eq!(foreign.error, Some(format!("expected {tag} status")));
    }
}

#[test]
fn legacy_editions_reject_other_clients_on_the_same_query_port() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        config_file: "Team One.cfg".into(),
        ..Default::default()
    };
    for (id, tag, other, port) in [
        ("ase-dzwords", "dzwords", "novawar", 8088),
        ("ase-novawar", "novawar", "dzwords", 8764),
        ("ase-gta3-mta", "gta3mta", "mta", 2003),
        ("ase-soldiers-heroes-of-wwii", "soldiers", "soldat", 23073),
        ("ase-splinter-cell-chaos-theory-coop", "scctc", "scct", 8888),
        (
            "ase-splinter-cell-chaos-theory-versus",
            "scct",
            "scctc",
            8888,
        ),
    ] {
        let g = game(id).unwrap();
        assert_eq!(g.default_port, port);
        assert_eq!(g.query_port_offset, 123);
        assert!(!loopback_status(g, other).online);
        let s = loopback_status(g, tag);
        assert!(s.online, "{id} {:?}", s.error);
        let address = s.address();
        let args = join_args(g, &settings, &s, "two words");
        let expected = match tag {
            "dzwords" | "novawar" => vec![
                "+connect",
                address.as_str(),
                "+name",
                "Player One",
                "+config",
                "Team One.cfg",
                "+password",
                "two words",
            ],
            "gta3mta" => vec!["+connect", address.as_str()],
            "soldiers" => vec![
                "-join",
                address.as_str(),
                "-playerName",
                "Player One",
                "-password",
                "two words",
            ],
            _ => vec!["-connect", address.as_str()],
        };
        assert_eq!(args, expected, "{id}");
    }
}

fn loopback_status(definition: &Game, tag: &str) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let game_port = socket.local_addr().unwrap().port() - 123;
    let mut reply = b"EYE1".to_vec();
    for value in [
        tag,
        &game_port.to_string(),
        "Test server",
        "Test mode",
        "Test map",
        "1.4",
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
            let mut buffer = [0; 8];
            let (size, peer) = socket.recv_from(&mut buffer).unwrap();
            assert_eq!(&buffer[..size], b"s");
            socket.send_to(&reply, peer).unwrap();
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
