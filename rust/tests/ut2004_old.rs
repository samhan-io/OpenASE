//! UT2004 advertises one game port but answers two different status protocols.
use openase::{
    catalog::game,
    launch::join_args,
    model::Listed,
    networks333::parse_page,
    query::{QueryOptions, merge_listed, query_server, resolve_query_port},
    settings::GameSettings,
};
use std::{net::UdpSocket, thread, time::Duration};

const OLD: &str = "ase-unreal-tournament-2004-old";

#[test]
fn shared_directory_keeps_native_and_gamespy_addresses_separate() {
    let page = parse_page(
        br#"[[{"ip":"127.0.0.1","hostport":7777,"queryport":7778},
        {"ip":"127.0.0.1","hostport":7777,"queryport":7779},
        {"ip":"127.0.0.1","hostport":65530,"queryport":65531}],{"total":3}]"#,
    )
    .unwrap();
    let mut entries = page.servers.clone();
    entries.push(Listed::address("localhost:8100".into()));
    let rows = merge_listed(game(OLD).unwrap(), entries);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].address, "127.0.0.1:7787");
    let server = rows[0].preview.as_ref().unwrap();
    assert_eq!(server.address(), rows[0].address);
    assert_eq!(server.join_address(), "127.0.0.1:7777");
    assert_eq!(rows[1].address, "localhost:8100");
    let native = merge_listed(game("ut2004").unwrap(), page.servers);
    assert_eq!(native[0].address, "127.0.0.1:7778");
}

#[test]
fn gamespy_query_accepts_only_ut2004_and_joins_the_playable_port() {
    let game = game(OLD).unwrap();
    assert_eq!(game.default_port, 7787);
    let timeout = Duration::from_secs(2);
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(timeout)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let play = port - 10;
    thread::scope(|scope| {
        scope.spawn(|| {
            for fields in [
                format!(r"\gamename\ut2004\hostport\{play}"),
                r"\gamename\ut2004".into(),
                r"\gamename\ut".into(),
            ] {
                let mut buf = [0; 64];
                let (n, peer) = socket.recv_from(&mut buf).unwrap();
                assert_eq!(&buf[..n], b"\\status\\");
                socket
                    .send_to(
                        format!(r"{fields}\mapname\DM-Rankin\final\").as_bytes(),
                        peer,
                    )
                    .unwrap();
            }
        });
        assert_eq!(resolve_query_port(game, "127.0.0.1", play, timeout), port);
        let query = || {
            query_server(
                game,
                "127.0.0.1",
                port,
                &QueryOptions {
                    timeout,
                    pings: 1,
                    retries: 0,
                },
            )
        };
        let status = query();
        assert!(status.online);
        assert_eq!(status.join_port, play);
        assert_eq!(
            join_args(
                game,
                &GameSettings {
                    extra_args: "-windowed".into(),
                    ..GameSettings::default()
                },
                &status,
                "secret"
            ),
            [
                format!("127.0.0.1:{play}/?Password=secret"),
                "-windowed".into()
            ]
        );
        assert!(!query().online);
    });
}
