//! Direct SDK test status and join arguments using synthetic EYE1 replies.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Protocol, game};
use openase::detect::disk_search_names;
use openase::launch::join_args;
use openase::model::Server;
use openase::query::{QueryOptions, query_server};
use openase::settings::GameSettings;

const LOOPBACK: &str = "127.0.0.1";
const TIMEOUT: Duration = Duration::from_secs(3);

#[test]
fn sdk_test_queries_the_ase_port_and_joins_the_game_port() {
    let sdk = game("ase-sdk-test").unwrap();
    assert_eq!(sdk.protocol, Protocol::Ase);
    assert_eq!(sdk.ase_name, "test");
    // The address entered by the user holds the game port, per HostPort.
    assert_eq!(sdk.default_port, 500);
    assert_eq!(sdk.default_port + sdk.query_port_offset, 623);
    assert!(sdk.masters.is_empty());
    assert!(sdk.registry.is_empty());
    assert!(disk_search_names(sdk).is_empty());

    let server = loopback_status(sdk, "test");
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.name, "SDK server");
    assert_eq!(server.map, "sdk map");
    assert_eq!(server.rule("game"), Some("test"));
    assert_eq!(server.join_port, server.port);

    let address = server.address();
    assert_eq!(
        join_args(sdk, &GameSettings::default(), &server, ""),
        ["+connect", address.as_str()],
    );
    let settings = GameSettings {
        player_name: "SDK Player".into(),
        config_file: "SDK Test.cfg".into(),
        ..GameSettings::default()
    };
    assert_eq!(
        join_args(sdk, &settings, &server, "test password"),
        [
            "+connect",
            address.as_str(),
            "+name",
            "SDK Player",
            "+config",
            "SDK Test.cfg",
            "+password",
            "test password",
        ],
    );
}

#[test]
fn sdk_test_rejects_another_ase_game_on_the_query_socket() {
    let sdk = game("ase-sdk-test").unwrap();
    let server = loopback_status(sdk, "farcry");
    assert!(!server.online);
    assert_eq!(server.error.as_deref(), Some("expected test status"));
}

fn loopback_status(sdk: &Game, tag: &str) -> Server {
    let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    let query_port = socket.local_addr().unwrap().port();
    let game_port = query_port - 123;
    let mut reply = b"EYE1".to_vec();
    for field in [
        tag,
        &game_port.to_string(),
        "SDK server",
        "test",
        "sdk map",
        "1",
        "0",
        "0",
        "16",
        "",
    ] {
        reply.push(u8::try_from(field.len() + 1).unwrap());
        reply.extend_from_slice(field.as_bytes());
    }

    thread::scope(|scope| {
        scope.spawn(|| {
            let mut request = [0; 8];
            let (len, peer) = socket.recv_from(&mut request).unwrap();
            assert_eq!(&request[..len], b"s");
            socket.send_to(&reply, peer).unwrap();
        });
        let server = query_server(
            sdk,
            LOOPBACK,
            game_port,
            &QueryOptions {
                timeout: TIMEOUT,
                pings: 1,
                retries: 0,
            },
        );
        assert_eq!(server.port, game_port);
        server
    })
}
