//! Tactical Ops uses the UT directory and GameSpy query socket.
use openase::{
    catalog::game,
    launch::join_args,
    query::{QueryOptions, fetch_all_masters, query_server},
    settings::GameSettings,
};
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, UdpSocket},
    thread,
    time::Duration,
};

#[test]
fn directory_excludes_unrelated_ut_modes_before_counting() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut game = game("ase-tactical-ops").unwrap().clone();
    let [openase::catalog::Master::TacticalOps { api }] = game.masters.as_mut_slice() else {
        panic!()
    };
    *api = format!("http://{}/json/", listener.local_addr().unwrap());
    let worker = thread::spawn(move || {
        let (mut client, _) = listener.accept().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut lines = BufReader::new(&client).lines();
        let request = lines.next().unwrap().unwrap();
        assert!(request.starts_with("GET /json/ut?r=1000&p=1&s=numplayers&o=d "));
        for line in lines {
            if line.unwrap().is_empty() {
                break;
            }
        }
        let entries: Vec<_> = ["TO340", "to350", "s_SwatGame", "DeathMatchPlus", ""]
            .into_iter()
            .enumerate()
            .map(|(i, mode)| {
                serde_json::json!({
                    "ip":"127.0.0.1","queryport":7778+i,"hostport":7777+i,
                    "gametype":mode,"gamename":"ut"
                })
            })
            .collect();
        let body = serde_json::json!([entries,{"total":5}]).to_string();
        write!(
            client,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        )
        .unwrap();
    });
    let list = fetch_all_masters(&game, Duration::from_secs(1), "", 500);
    worker.join().unwrap();
    assert!(list.errors.is_empty(), "{:?}", list.errors);
    assert_eq!(list.paged_total, None);
    assert_eq!(list.servers.len(), 3);
    let server = list.servers[0].preview.as_ref().unwrap();
    assert_eq!(server.game, game.id);
    assert_eq!(
        join_args(&game, &GameSettings::default(), server, "secret"),
        ["127.0.0.1:7777/?Password=secret"]
    );
}

#[test]
fn direct_query_checks_mode_and_tag() {
    let game = game("ase-tactical-ops").unwrap();
    for (tag, mode, valid) in [
        ("ut", "TO350", true),
        ("ut", "CTFGame", false),
        ("other", "TO350", false),
    ] {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let port = socket.local_addr().unwrap().port();
        let worker = thread::spawn(move || {
            let (_, peer) = socket.recv_from(&mut [0; 128]).unwrap();
            socket
                .send_to(
                    format!(r"\gamename\{tag}\gametype\{mode}\hostport\7777\final\").as_bytes(),
                    peer,
                )
                .unwrap();
        });
        let result = query_server(
            game,
            "127.0.0.1",
            port,
            &QueryOptions {
                timeout: Duration::from_secs(2),
                pings: 1,
                retries: 0,
            },
        );
        worker.join().unwrap();
        assert_eq!(result.online, valid);
    }
}
