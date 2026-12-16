//! Loopback fixtures for clients sharing a query port with retail editions.
use openase::{
    catalog::{Master, game},
    launch::join_args,
    model::Server,
    query::{QueryOptions, query_server},
    settings::GameSettings,
};
use std::{net::UdpSocket, thread, time::Duration};

fn reply(id: &str, data: &[u8]) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let timeout = Duration::from_secs(2);
    socket.set_read_timeout(Some(timeout)).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut request = [0; 64];
            let (n, sender) = socket.recv_from(&mut request).unwrap();
            if data.starts_with(&[0]) {
                assert_eq!(&request[..n], openase::gamespy2::v2_request());
            } else {
                assert!(request[..n].starts_with(b"\xff\xff\xff\xffgetstatus"));
            }
            socket.send_to(data, sender).unwrap();
        });
        query_server(
            game(id).unwrap(),
            "127.0.0.1",
            port,
            &QueryOptions {
                timeout,
                pings: 1,
                retries: 0,
            },
        )
    })
}

#[test]
fn binary_demos_validate_identity_and_use_the_game_address() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        extra_args: "-windowed".into(),
        ..Default::default()
    };
    for (id, tag, port, args) in [
        (
            "ase-fear-demo",
            "feard",
            "27888",
            vec![
                "-windowed",
                "+join",
                "127.0.0.1:27888",
                "+password",
                "secret",
                "+playername",
                "Player One",
            ],
        ),
        (
            "ase-tribes-vengeance-demo",
            "tribesvd",
            "7777",
            vec![
                "127.0.0.1:7777/?Name=Player One?Password=secret",
                "-windowed",
            ],
        ),
    ] {
        let status = |name: &str, p: &str| {
            let mut packet = vec![0];
            packet.extend(openase::gamespy2::REQUEST_ID);
            packet.extend_from_slice(format!("gamename\0{name}\0hostport\0{p}\0\0").as_bytes());
            reply(id, &packet)
        };
        let s = status(tag, port);
        assert!(s.online, "{id} {:?}", s.error);
        assert_eq!(join_args(game(id).unwrap(), &settings, &s, "secret"), args);
        assert!(!status(tag.trim_end_matches('d'), port).online);
        if tag == "tribesvd" {
            assert!(!status(tag, "0").online);
        }
    }
}

#[test]
fn demo_game_addresses_resolve_only_when_the_adjacent_server_confirms_the_port() {
    for (id, tag) in [
        ("ase-no-one-lives-forever-2-demo", "nolf2d"),
        ("ase-serious-sam-the-second-encounter-demo", "serioussamsed"),
        ("ase-tribes-vengeance-demo", "tribesvd"),
    ] {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let query = socket.local_addr().unwrap().port();
        let port = query - 1;
        let timeout = Duration::from_secs(2);
        socket.set_read_timeout(Some(timeout)).unwrap();
        thread::scope(|scope| {
            scope.spawn(|| {
                for reported in [port, query] {
                    let mut buf = [0; 64];
                    let (_, sender) = socket.recv_from(&mut buf).unwrap();
                    let packet = if tag == "tribesvd" {
                        let mut binary = vec![0];
                        binary.extend(openase::gamespy2::REQUEST_ID);
                        binary.extend_from_slice(
                            format!("gamename\0{tag}\0hostport\0{reported}\0\0").as_bytes(),
                        );
                        binary
                    } else {
                        format!(r"\gamename\{tag}\hostport\{reported}\final\").into_bytes()
                    };
                    socket.send_to(&packet, sender).unwrap();
                }
            });
            for expected in [query, port] {
                assert_eq!(
                    openase::query::resolve_query_port(
                        game(id).unwrap(),
                        "127.0.0.1",
                        port,
                        timeout
                    ),
                    expected,
                    "{id}"
                );
            }
        });
    }
}

#[test]
fn sof2_test_only_accepts_protocol_2001() {
    let id = "ase-soldier-of-fortune-2-mp-test";
    let g = game(id).unwrap();
    assert!(
        matches!(g.masters.as_slice(),[Master::Quake3{address,query}] if address=="master.1fxmod.org:20110" && query=="getservers 2001 full empty")
    );
    for (tag, protocol, accept) in [
        ("sof2mp", "2001", true),
        ("sof2mp", "2002", false),
        ("sof2mp", "2004", false),
        ("other", "2001", false),
    ] {
        let mut packet = b"\xff\xff\xff\xffstatusResponse\n".to_vec();
        packet.extend_from_slice(
            format!(r"\gamename\{tag}\protocol\{protocol}\mapname\mp_shop\g_gametype\inf")
                .as_bytes(),
        );
        let s = reply(id, &packet);
        assert_eq!(s.online, accept, "{tag} {protocol} {:?}", s.error);
        if accept {
            assert!(!reply("sof2", &packet).online);
            assert_eq!(s.game_type, "inf");
            assert_eq!(
                join_args(g, &GameSettings::default(), &s, "test pw"),
                ["+password", "test pw", "+connect", &s.address()]
            );
        }
    }
}
