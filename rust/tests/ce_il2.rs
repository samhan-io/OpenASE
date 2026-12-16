//! Loopback integration tests for GameSpy directories and status queries.

use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, UdpSocket};
use std::thread;
use std::time::{Duration, Instant};

use openase::catalog::{Game, Master, game};
use openase::model::Server;
use openase::query::{QueryOptions, fetch_master, query_server};

const LOOPBACK: &str = "127.0.0.1";
const CE: &str = "ase-codename-eagle";
const IL2: &str = "ase-il-2-sturmovik-forgotten-battles";
const FIXTURE_TIMEOUT: Duration = Duration::from_secs(5);

#[test]
fn codename_eagle_directory_keeps_unique_game_endpoints() {
    assert!(matches!(
        game(CE).unwrap().masters.as_slice(),
        [Master::CodenameEagle { .. }]
    ));
    let html = r#"
        <a href="cneagle://192.0.2.1:24711">Default port</a>
        <a href="cneagle://192.0.2.1:24811">Custom port</a>
        <a href="cneagle://192.0.2.1:24711">Duplicate</a>
        <a href="cneagle://127.0.0.1:24711">Local</a>
        <a href="cneagle://192.0.2.2:0">Invalid port</a>
        <a href="https://192.0.2.3:24711">Unrelated link</a>
    "#;
    assert_eq!(
        directory_addresses(html, |url| Master::CodenameEagle { url }),
        ["192.0.2.1:24711", "192.0.2.1:24811"]
    );
}

#[test]
fn il2_directory_keeps_unique_copy_button_endpoints() {
    assert!(matches!(
        game(IL2).unwrap().masters.as_slice(),
        [Master::Il2 { .. }]
    ));
    let html = r#"
        <button class="server-row__btn server-row__btn-copy" data-copy="192.0.2.4:21000">Copy</button>
        <button class="server-row__btn-copy" data-copy="192.0.2.4:21001">Copy</button>
        <button class="server-row__btn-copy" data-copy="192.0.2.4:21000">Duplicate</button>
        <button class="server-row__btn-copy" data-copy="10.0.0.1:21000">Private</button>
        <button class="server-row__btn-copy" data-copy="192.0.2.5:65536">Invalid port</button>
        <button class="other" data-copy="192.0.2.6:21000">Unrelated button</button>
    "#;
    assert_eq!(
        directory_addresses(html, |url| Master::Il2 { url }),
        ["192.0.2.4:21000", "192.0.2.4:21001"]
    );
}

#[test]
fn codename_eagle_queries_the_fixed_port_and_keeps_the_game_endpoint() {
    let mut ce = game(CE).unwrap().clone();
    assert_eq!(ce.fixed_query_port, Some(4711));

    // Reserve separate ports so the test exercises the catalog's fixed-port
    // routing without taking ownership of UDP port 4711 on the test machine.
    let game_socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let game_port = game_socket.local_addr().unwrap().port();
    let query_socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let query_port = query_socket.local_addr().unwrap().port();
    let advertised_socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let advertised_port = advertised_socket.local_addr().unwrap().port();
    ce.fixed_query_port = Some(query_port);
    let response =
        format!(r"\gamename\cneagle\hostname\Eagle server\hostport\{advertised_port}\final\");

    let server = status_reply(&ce, game_port, &query_socket, &response);
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.name, "Eagle server");
    assert_eq!(server.address(), format!("{LOOPBACK}:{game_port}"));
    assert_eq!(server.join_port, game_port);

    let server = status_reply(&ce, game_port, &query_socket, r"\gamename\cneagle\final\");
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.join_address(), format!("{LOOPBACK}:{game_port}"));

    // A manually entered query endpoint still uses the advertised game port
    // for joining.
    let server = status_reply(&ce, query_port, &query_socket, &response);
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.address(), format!("{LOOPBACK}:{query_port}"));
    assert_eq!(
        server.join_address(),
        format!("{LOOPBACK}:{advertised_port}")
    );

    let server = status_reply(
        &ce,
        game_port,
        &query_socket,
        r"\gamename\il2sturmovikfb\final\",
    );
    assert!(!server.online);
    assert_eq!(server.error.as_deref(), Some("expected cneagle status"));
}

#[test]
fn il2_uses_the_advertised_join_port_and_game_version() {
    let il2 = game(IL2).unwrap();
    let query_socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let query_port = query_socket.local_addr().unwrap().port();
    let game_socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let game_port = game_socket.local_addr().unwrap().port();
    let response = format!(
        r"\gamename\IL2STURMOVIKFB\hostname\IL-2 server\hostport\{game_port}\gamever\4.15.1m\final\"
    );

    let server = status_reply(il2, query_port, &query_socket, &response);
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.name, "IL-2 server");
    assert_eq!(server.port, query_port);
    assert_eq!(server.join_port, game_port);
    assert_eq!(server.rule("gamever"), Some("4.15.1m"));
    assert_eq!(server.mod_name, "4.15.1m");

    let server = status_reply(
        il2,
        query_port,
        &query_socket,
        r"\gamename\il2sturmovikfb\final\",
    );
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.join_port, query_port);

    let server = status_reply(il2, query_port, &query_socket, r"\gamename\cneagle\final\");
    assert!(!server.online);
    assert_eq!(
        server.error.as_deref(),
        Some("expected il2sturmovikfb status")
    );
}

#[test]
fn classic_gamespy_clients_use_the_correct_edition_and_game_port() {
    let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let query = socket.local_addr().unwrap().port();
    let settings = openase::settings::GameSettings::default();
    for (id, tag, other, port) in [
        (
            "ase-il-2-sturmovik",
            "il2sturmovik",
            "il2sturmovikfb",
            query,
        ),
        ("ase-renegade-demo", "ccrenegadedemo", "ccrenegade", 4848),
        ("ase-terminus", "terminus", "ccrenegadedemo", 12287),
    ] {
        let g = game(id).unwrap();
        assert!(!status_reply(g, query, &socket, &format!(r"\gamename\{other}\final\")).online);
        let mut server = status_reply(g, query, &socket, &format!(r"\gamename\{tag}\final\"));
        if id != "ase-il-2-sturmovik" {
            assert_eq!(
                openase::launch::join(g, &settings, &server, "")
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::Other
            );
            server = status_reply(
                g,
                query,
                &socket,
                &format!(r"\gamename\{tag}\hostport\{port}\final\"),
            );
        }
        assert!(server.online);
        let addr = format!("{LOOPBACK}:{port}");
        let args = openase::launch::join_args(g, &settings, &server, "");
        if id == "ase-il-2-sturmovik" {
            assert_eq!(args, [addr]);
        } else {
            assert_eq!(args, ["+connect", addr.as_str()]);
        }
    }
}

#[test]
fn shared_gamespy_ports_require_the_right_game_and_an_advertised_join_port() {
    let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let settings = openase::settings::GameSettings {
        player_name: "Test Player".into(),
        ..Default::default()
    };
    for (id, tag, other) in [
        ("ase-baldur-s-gate", "bgate", "bgate2"),
        ("ase-baldur-s-gate-2", "bgate2", "bg2bhaal"),
        ("ase-baldur-s-gate-2-throne-of-bhaal", "bg2bhaal", "bgate"),
        ("ase-deer-hunter-3", "dh3", "dh4"),
        ("ase-deer-hunter-4", "DH4", "DH5"),
        ("ase-deer-hunter-5", "dh5", "dh3"),
        ("ase-trophy-hunter-3", "rmth3", "dh3"),
        ("ase-wild-wings", "wildwings", "rmth3"),
        ("ase-rally-masters", "rally", "rally2"),
        (
            "ase-rallisport-challenge",
            "rAlliSportChallenge",
            "OtherRallisport",
        ),
        ("ase-red-ace-squadron", "ras", "rally"),
    ] {
        let g = game(id).unwrap();
        assert!(
            !status_reply(
                g,
                port,
                &socket,
                &format!(r"\gamename\{other}\hostport\5123\final\")
            )
            .online,
            "{id}"
        );
        let server = status_reply(
            g,
            port,
            &socket,
            &format!(r"\gamename\{tag}\hostport\5123\final\"),
        );
        assert!(server.online, "{id}");
        let args = openase::launch::join_args(g, &settings, &server, "two words");
        if tag == "ras" {
            assert_eq!(args, ["-client", LOOPBACK]);
            continue;
        }
        assert_eq!(
            openase::launch::join(g, &settings, &server, "")
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotFound
        );
        let mut expected = vec!["+connect", "127.0.0.1:5123"];
        if id != "ase-rallisport-challenge" {
            expected.extend(["+name", "Test Player"]);
        }
        if !id.starts_with("ase-baldur") {
            expected.extend(["+password", "two words"]);
        }
        assert_eq!(args, expected, "{id}");
        for suffix in ["", r"\hostport\0", r"\hostport\65536"] {
            let missing = status_reply(
                g,
                port,
                &socket,
                &format!(r"\gamename\{tag}{suffix}\final\"),
            );
            assert!(missing.online);
            assert_eq!(
                openase::launch::join(g, &settings, &missing, "")
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::Other
            );
        }
    }
}

#[test]
fn classic_demos_require_the_demo_tag_before_joining() {
    let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let settings = openase::settings::GameSettings {
        player_name: "Test Player".into(),
        ..Default::default()
    };
    for (id, tag, retail, expected) in [
        (
            "ase-no-one-lives-forever-2-demo",
            "nolf2d",
            "nolf2",
            vec![
                "-GOMULTIJOIN",
                "1",
                "+join",
                "127.0.0.1:27888",
                "+password",
                "two words",
                "+playername",
                "Test Player",
            ],
        ),
        (
            "ase-serious-sam-the-second-encounter-demo",
            "serioussamsed",
            "serioussamse",
            vec!["+connect", "127.0.0.1:27888", "+password", "two words"],
        ),
    ] {
        let g = game(id).unwrap();
        assert_eq!(g.game_port_query_offset, 1);
        assert!(!status_reply(g, port, &socket, &format!(r"\gamename\{retail}\final\")).online);
        let s = status_reply(
            g,
            port,
            &socket,
            &format!(r"\gamename\{tag}\hostport\27888\final\"),
        );
        assert!(s.online);
        assert_eq!(
            openase::launch::join_args(g, &settings, &s, "two words"),
            expected
        );
    }
}

#[test]
fn laser_arena_joins_only_on_the_reported_game_port() {
    let game = game("ase-laser-arena").unwrap();
    let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let settings = openase::settings::GameSettings::default();
    let missing = status_reply(game, port, &socket, r"\gamename\laserarena\final\");
    assert_eq!(
        openase::launch::join(game, &settings, &missing, "")
            .unwrap_err()
            .kind(),
        io::ErrorKind::Other
    );
    let server = status_reply(
        game,
        port,
        &socket,
        r"\gamename\laserarena\hostport\26000\final\",
    );
    assert!(server.online);
    assert_eq!(
        openase::launch::join_args(game, &settings, &server, ""),
        ["+connect", LOOPBACK, "+port", "26000"]
    );
}

#[test]
fn outbreak_requires_a_verified_host_port_before_launch() {
    let game = game("ase-codename-outbreak").unwrap();
    let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let settings = openase::settings::GameSettings::default();
    for reply in [
        r"\gamename\cnoutbreak\final\",
        r"\gamename\cnoutbreak\hostport\0\final\",
        r"\gamename\kiss\hostport\15011\final\",
    ] {
        let server = status_reply(game, port, &socket, reply);
        assert_eq!(
            openase::launch::join(game, &settings, &server, "")
                .unwrap_err()
                .kind(),
            io::ErrorKind::Other
        );
    }
    let server = status_reply(
        game,
        port,
        &socket,
        r"\gamename\cnoutbreak\hostport\15011\final\",
    );
    assert!(server.online);
    assert_eq!(server.join_port, 15011);
    assert_eq!(
        openase::launch::join(game, &settings, &server, "")
            .unwrap_err()
            .kind(),
        io::ErrorKind::NotFound
    );
}

#[test]
fn kiss_resolves_a_game_address_and_checks_the_reply() {
    let game = game("ase-kiss-psycho-circus").unwrap();
    let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    socket.set_read_timeout(Some(FIXTURE_TIMEOUT)).unwrap();
    let query = socket.local_addr().unwrap().port();
    let port = query - 1;
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut buf = [0; 128];
            let (_, peer) = socket.recv_from(&mut buf).unwrap();
            socket
                .send_to(
                    format!(r"\gamename\kiss\hostport\{port}\final\").as_bytes(),
                    peer,
                )
                .unwrap();
        });
        assert_eq!(
            openase::query::resolve_query_port(game, LOOPBACK, port, FIXTURE_TIMEOUT),
            query
        );
    });
    let server = status_reply(game, query, &socket, r"\gamename\kiss\final\");
    assert!(server.online);
    assert_eq!(server.join_port, port);
    assert!(!status_reply(game, query, &socket, r"\gamename\cnoutbreak\final\").online);
}

fn directory_addresses(html: &str, master: impl FnOnce(String) -> Master) -> Vec<String> {
    let listener = TcpListener::bind((LOOPBACK, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/servers", listener.local_addr().unwrap());

    thread::scope(|scope| {
        let fixture = scope.spawn(|| {
            let deadline = Instant::now() + FIXTURE_TIMEOUT;
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error)
                        if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("No HTTP connection to the directory fixture: {error}"),
                }
            };
            // Some platforms inherit nonblocking mode from the listener.
            stream.set_nonblocking(false).unwrap();
            stream.set_read_timeout(Some(FIXTURE_TIMEOUT)).unwrap();
            stream.set_write_timeout(Some(FIXTURE_TIMEOUT)).unwrap();
            let mut request = BufReader::new(&mut stream);
            let mut line = String::new();
            request.read_line(&mut line).unwrap();
            assert!(line.starts_with("GET /servers HTTP/1."), "{line:?}");
            loop {
                line.clear();
                assert_ne!(request.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
                html.len()
            )
            .unwrap();
        });
        let list = fetch_master(&master(url), Duration::from_millis(300), "", 100).unwrap();
        fixture.join().unwrap();
        assert_eq!(list.total, None);
        list.servers
            .into_iter()
            .map(|entry| {
                assert!(entry.preview.is_none());
                entry.address
            })
            .collect()
    })
}

fn status_reply(game: &Game, address_port: u16, socket: &UdpSocket, reply: &str) -> Server {
    socket.set_read_timeout(Some(FIXTURE_TIMEOUT)).unwrap();
    socket.set_write_timeout(Some(FIXTURE_TIMEOUT)).unwrap();
    thread::scope(|scope| {
        let fixture = scope.spawn(|| {
            let mut buffer = [0; 128];
            let (size, peer) = socket.recv_from(&mut buffer).unwrap();
            assert!(peer.ip().is_loopback());
            assert_eq!(&buffer[..size], b"\\status\\");
            socket.send_to(reply.as_bytes(), peer).unwrap();
        });
        let options = QueryOptions {
            timeout: Duration::from_secs(2),
            pings: 1,
            retries: 0,
        };
        let server = query_server(game, LOOPBACK, address_port, &options);
        fixture.join().unwrap();
        server
    })
}
