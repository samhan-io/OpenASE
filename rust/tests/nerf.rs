//! Nerf ArenaBlast catalog and loopback tests for the GameSpy status and Join paths.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Master, Protocol, game};
use openase::launch::join_args;
use openase::networks333::parse_page;
use openase::query::{QueryOptions, query_server, resolve_query_port};
use openase::settings::GameSettings;

const NERF: &str = "ase-nerf-arenablast";
const LOOPBACK: &str = "127.0.0.1";
const TIMEOUT: Duration = Duration::from_secs(3);

#[test]
fn nerf_uses_the_community_directory_and_separate_query_port() {
    let nerf = game(NERF).unwrap();
    assert_eq!(nerf.protocol, Protocol::Gamespy);
    assert_eq!(nerf.default_port, 4445);
    assert_eq!(nerf.game_port_query_offset, 1);
    assert_eq!(nerf.gamespy_name, "nerfarena");
    assert!(nerf.masters.iter().any(|master| matches!(
        master,
        Master::Networks333 { gamename, .. } if gamename == "nerfarena"
    )));
    assert!(nerf.registry.iter().any(|entry| {
        entry.key == r"HKEY_LOCAL_MACHINE\SOFTWARE\Unreal Technology\Installed Apps\Nerf"
            && entry.value == "Folder"
            && entry.exe == r"System\Nerf.EXE"
    }));

    // Recorded empty response from https://master.333networks.com/json/nerfarena.
    let page = parse_page(br#"[[],{"players":0,"total":0}]"#).unwrap();
    assert_eq!(page.total, 0);
    assert!(page.servers.is_empty());
}

#[test]
fn nerf_resolves_game_addresses_and_joins_the_game_port() {
    let nerf = game(NERF).unwrap();
    let query_socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let query_port = query_socket.local_addr().unwrap().port();
    let game_port = query_port - 1;

    let fixture = thread::spawn(move || {
        let response = format!(
            r"\gamename\nerfarena\hostname\Nerf server\mapname\PM-Thunder\hostport\{game_port}\password\1\final\"
        );
        respond_to_status(&query_socket, &response);
        respond_to_status(&query_socket, &response);
    });

    let resolved = resolve_query_port(nerf, LOOPBACK, game_port, TIMEOUT);
    assert_eq!(resolved, query_port);
    let server = query_server(nerf, LOOPBACK, resolved, &query_options());
    fixture.join().unwrap();

    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.name, "Nerf server");
    assert_eq!(server.map, "PM-Thunder");
    assert!(server.password);
    assert_eq!(server.join_address(), format!("{LOOPBACK}:{game_port}"));

    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    assert_eq!(
        join_args(nerf, &settings, &server, "server password"),
        [format!(
            "{LOOPBACK}:{game_port}/?Name=Player One?Password=server password"
        )]
    );
    assert_eq!(
        join_args(nerf, &GameSettings::default(), &server, ""),
        [format!("{LOOPBACK}:{game_port}/")]
    );
}

#[test]
fn nerf_ignores_other_gamespy_games() {
    let nerf = game(NERF).unwrap();
    let query_socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let query_port = query_socket.local_addr().unwrap().port();
    let fixture = thread::spawn(move || {
        respond_to_status(&query_socket, r"\gamename\ut\hostname\Unreal server\final\");
    });

    let server = query_server(nerf, LOOPBACK, query_port, &query_options());
    fixture.join().unwrap();
    assert!(!server.online);
    assert_eq!(server.error.as_deref(), Some("expected nerfarena status"));
}

fn respond_to_status(socket: &UdpSocket, response: &str) {
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    let mut buffer = [0; 128];
    let (size, peer) = socket.recv_from(&mut buffer).unwrap();
    assert_eq!(&buffer[..size], br"\status\");
    socket.send_to(response.as_bytes(), peer).unwrap();
}

fn query_options() -> QueryOptions {
    QueryOptions {
        timeout: TIMEOUT,
        pings: 1,
        retries: 0,
    }
}
