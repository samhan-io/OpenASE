//! Loopback ASE status and client arguments for the Battlefield 1942 demos.
//! The EYE1 fixtures cover both shared and demo-specific identifiers.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Protocol, game};
use openase::launch::join_args;
use openase::model::Server;
use openase::query::{QueryOptions, query_server};
use openase::settings::GameSettings;

const MULTIPLAYER: &str = "ase-battlefield-1942-demo";
const SECRET_WEAPONS: &str = "ase-battlefield-1942-secret-weapons-demo";
const QUERY_OFFSET: u16 = 123;

#[test]
fn battlefield_demos_use_the_ase_port_and_join_the_game_port() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    let wake = Status {
        tag: "bf1942d",
        name: "Wake Island demo",
        map: "Wake",
        game_type: "conquest",
        version: "v1.1",
        game_id: "bf1942",
        dedicated: "yes",
    };
    for (id, status, executable, registry_game) in [
        (
            MULTIPLAYER,
            wake,
            "BF1942Demo.EXE",
            "Battlefield 1942 Multiplayer Demo",
        ),
        (
            SECRET_WEAPONS,
            HELLENDOORN,
            "BF1942.EXE",
            "Battlefield 1942 Secret Weapons of WWII Demo",
        ),
    ] {
        let definition = game(id).unwrap();
        assert_eq!(definition.protocol, Protocol::Ase, "{id}");
        assert_eq!(definition.ase_name, status.tag, "{id}");
        assert_eq!(definition.default_port, 14567, "{id}");
        assert_eq!(definition.query_port_offset, QUERY_OFFSET, "{id}");
        assert!(definition.masters.is_empty(), "{id}");
        assert!(
            definition
                .exe_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(executable))
        );
        let registry_key = format!(r"HKEY_LOCAL_MACHINE\SOFTWARE\EA GAMES\{registry_game}");
        assert!(definition.registry.iter().any(|entry| {
            entry.key.eq_ignore_ascii_case(&registry_key)
                && entry.value.eq_ignore_ascii_case("GAMEDIR")
                && entry.exe.eq_ignore_ascii_case(executable)
        }));

        let server = loopback_status(definition, status);
        assert!(server.online, "{id}: {:?}", server.error);
        assert_eq!(server.name, status.name);
        assert_eq!(server.map, status.map);
        assert_eq!(server.game_type, status.game_type);
        assert_eq!(server.join_port, server.port);
        let address = server.join_address();
        let mut expected = vec!["+restart", "1"];
        if id == SECRET_WEAPONS {
            expected.extend(["+game", "XPack2"]);
        }
        expected.extend(["+joinServer", &address, "+isInternet", "1"]);
        assert_eq!(
            join_args(definition, &GameSettings::default(), &server, ""),
            expected
        );
        expected.extend(["+playerName", "Player One", "+password", "two words"]);
        assert_eq!(
            join_args(definition, &settings, &server, "two words"),
            expected
        );
    }

    assert!(!loopback_status(game(MULTIPLAYER).unwrap(), HELLENDOORN).online);
    assert_eq!(game("bf1942").unwrap().protocol, Protocol::Gamespy);
}

#[test]
fn secret_weapons_demo_requires_the_original_ase_server_signature() {
    let definition = game(SECRET_WEAPONS).unwrap();
    let exact_map = Status {
        name: "Sample server",
        ..HELLENDOORN
    };
    let named_demo = Status {
        name: "Sample DeMo server",
        map: "hellendoorn",
        ..HELLENDOORN
    };
    assert!(loopback_status(definition, exact_map).online);
    assert!(loopback_status(definition, named_demo).online);

    for status in [
        Status {
            tag: "bf1942d",
            ..exact_map
        },
        Status {
            map: "Wake",
            ..named_demo
        },
        Status {
            map: "hellendoorn",
            ..exact_map
        },
        Status {
            version: "v1.6",
            ..exact_map
        },
        Status {
            game_type: "objectivemode",
            ..exact_map
        },
        Status {
            game_id: "",
            ..exact_map
        },
        Status {
            game_id: "bf1942",
            ..exact_map
        },
        Status {
            dedicated: "linux",
            ..named_demo
        },
    ] {
        assert!(
            !loopback_status(definition, status).online,
            "accepted {status:?}"
        );
    }
}

#[test]
fn vietnam_sdk_test_uses_eye1_without_changing_retail_gamespy() {
    let game_def = game("ase-battlefield-vietnam-ase-sdk-test").unwrap();
    assert_eq!(game_def.default_port, 15567);
    assert_eq!(game_def.query_port_offset, 123);
    assert_eq!(game("bfv").unwrap().protocol, Protocol::Gamespy2);
    let status = Status {
        tag: "bfvietnam",
        name: "Vietnam SDK",
        map: "Hue",
        game_id: "bfvietnam",
        ..HELLENDOORN
    };
    let server = loopback_status(game_def, status);
    assert!(server.online);
    assert_eq!(server.join_port, server.port);
    assert_eq!(
        join_args(game_def, &GameSettings::default(), &server, "secret"),
        [
            "+restart",
            "1",
            "+joinServer",
            &server.join_address(),
            "+isInternet",
            "1",
            "+password",
            "secret"
        ]
    );
    assert!(!loopback_status(game_def, HELLENDOORN).online);
}

#[derive(Clone, Copy, Debug)]
struct Status {
    tag: &'static str,
    name: &'static str,
    map: &'static str,
    game_type: &'static str,
    version: &'static str,
    game_id: &'static str,
    dedicated: &'static str,
}

const HELLENDOORN: Status = Status {
    tag: "bf1942",
    name: "Secret Weapons demo",
    map: "Hellendoorn",
    game_type: "conquest",
    version: "v1.45",
    game_id: "XPack2",
    dedicated: "yes",
};

fn loopback_status(definition: &Game, status: Status) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let game_port = socket.local_addr().unwrap().port() - QUERY_OFFSET;
    let mut reply = b"EYE1".to_vec();
    for value in [
        status.tag,
        &game_port.to_string(),
        status.name,
        status.game_type,
        status.map,
        status.version,
        "0",
        "0",
        "16",
        "gameId",
        status.game_id,
        "dedicated",
        status.dedicated,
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
