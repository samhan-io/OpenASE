//! GameSpy 1 status and launch compatibility for Pacific Assault editions.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Protocol, game};
use openase::launch::join_args;
use openase::model::Server;
use openase::query::{QueryOptions, query_server, resolve_query_port};
use openase::settings::GameSettings;

const RETAIL: &str = "ase-medal-of-honor-pacific-assault";
const DEMO: &str = "ase-medal-of-honor-pacific-assault-demo";

#[test]
fn pacific_assault_editions_use_their_own_executable_and_registry_entry() {
    for (id, executable, registry_key, registry_value) in [
        (
            RETAIL,
            "MOHPA.EXE",
            r"HKEY_LOCAL_MACHINE\software\ea games\Medal of Honor Pacific Assault\1.0",
            "path",
        ),
        (
            DEMO,
            "MOHPA_MPDemo.EXE",
            r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{50A74CBC-D522-4B6E-B144-F60EEB5A7573}",
            "InstallLocation",
        ),
    ] {
        let entry = game(id).unwrap();
        assert_eq!(entry.protocol, Protocol::Gamespy);
        assert_eq!(entry.default_port, 13300);
        assert!(entry.masters.is_empty());
        assert!(
            entry
                .exe_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(executable))
        );
        assert!(entry.registry.iter().any(|registry| {
            registry.key.eq_ignore_ascii_case(registry_key)
                && registry.value.eq_ignore_ascii_case(registry_value)
                && registry.exe.eq_ignore_ascii_case(executable)
        }));
    }
}

#[test]
fn pacific_assault_status_separates_retail_and_demo_by_version() {
    for (id, version, other_version) in [(RETAIL, "1.1", "d1.00"), (DEMO, "d1.00", "1.1")] {
        let game = game(id).unwrap();
        let status = loopback_status(game, version);
        assert!(status.online, "{id}: {:?}", status.error);
        assert_eq!(status.name, "Sample server");
        assert_eq!(status.join_address(), "127.0.0.1:13203");
        assert!(!loopback_status(game, other_version).online);
    }
}

#[test]
fn pacific_assault_resolves_a_manually_entered_game_port() {
    let game = game(RETAIL).unwrap();
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let timeout = Duration::from_secs(2);
    socket.set_read_timeout(Some(timeout)).unwrap();
    let query_port = socket.local_addr().unwrap().port();
    let game_port = query_port - 97;
    let response = format!(
        r"\gamename\mohpa\hostname\Sample server\hostport\{game_port}\gamever\1.1\gametype_i\6\game\Invader\final\"
    );

    thread::scope(|scope| {
        scope.spawn(|| reply_to_status(&socket, &response));
        assert_eq!(
            resolve_query_port(game, "127.0.0.1", game_port, timeout),
            query_port
        );
    });
}

#[test]
fn pacific_assault_launch_arguments_use_the_game_address() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };

    for id in [RETAIL, DEMO] {
        let entry = game(id).unwrap();
        let mut server = Server::new(id, "127.0.0.1", 13300);
        server.join_port = 13203;
        assert_eq!(
            join_args(entry, &GameSettings::default(), &server, ""),
            ["+set", "cl_playintro", "0", "+connect", "127.0.0.1:13203"]
        );
        assert_eq!(
            join_args(entry, &settings, &server, "two words"),
            [
                "+set",
                "cl_playintro",
                "0",
                "+name",
                "Player One",
                "+password",
                "two words",
                "+connect",
                "127.0.0.1:13203",
            ]
        );
    }
}

fn loopback_status(game: &Game, version: &str) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let address = socket.local_addr().unwrap();
    // A native demo tag must still pass the version and game mode checks.
    let tag = if game.id == DEMO { "mohpad" } else { "mohpa" };
    let response = format!(
        r"\gamename\{tag}\hostname\Sample server\hostport\13203\gamever\{version}\gametype_i\6\game\Invader\final\"
    );

    thread::scope(|scope| {
        scope.spawn(|| reply_to_status(&socket, &response));
        query_server(
            game,
            "127.0.0.1",
            address.port(),
            &QueryOptions {
                timeout: Duration::from_secs(2),
                pings: 1,
                retries: 0,
            },
        )
    })
}

fn reply_to_status(socket: &UdpSocket, response: &str) {
    let mut buffer = [0; 128];
    let (size, peer) = socket.recv_from(&mut buffer).unwrap();
    assert_eq!(&buffer[..size], b"\\status\\");
    socket.send_to(response.as_bytes(), peer).unwrap();
}
