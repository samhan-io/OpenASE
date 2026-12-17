//! Additional catalog entries and protocol separation.
use openase::{
    catalog::{game, games},
    query::{QueryOptions, query_server},
};
use std::{collections::HashSet, net::UdpSocket, thread, time::Duration};

#[test]
fn additional_titles_preserve_platforms_and_aliases() {
    let mut seen = HashSet::new();
    let mut active = 0;
    for g in games().iter().filter(|g| !g.directory_ids.is_empty()) {
        for tag in &g.directory_ids {
            assert!(seen.insert(tag.to_ascii_lowercase()));
        }
        if g.supports_queries() {
            active += 1;
            assert_ne!(g.default_port, 0);
        } else {
            assert!(g.masters.is_empty() && g.join.is_empty() && g.exe_names.is_empty());
            assert_eq!(g.default_port, 0);
        }
    }
    assert_eq!(active, 10);
    assert_eq!(
        game("poverdose").unwrap().directory_ids,
        ["poverdose", "painkillerod"]
    );
    assert_ne!(game("utdc").unwrap().id, game("ut99").unwrap().id);
    assert!(!game("aoe2demo").unwrap().supports_queries());
    assert!(!seen.contains("swbfrontpc"));
}

fn exchange(id: &str, request: &[u8], reply: &[u8]) -> openase::model::Server {
    let s = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = s.local_addr().unwrap().port();
    let timeout = Duration::from_secs(3);
    s.set_read_timeout(Some(timeout)).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut buf = [0; 200];
            let (n, peer) = s.recv_from(&mut buf).unwrap();
            assert_eq!(&buf[..n], request);
            s.send_to(reply, peer).unwrap();
        });
        query_server(
            game(id).unwrap(),
            "127.0.0.1",
            port,
            &QueryOptions {
                pings: 1,
                retries: 0,
                timeout,
            },
        )
    })
}

#[test]
fn shared_quake_header_requires_a_matching_game() {
    let request = b"\xff\xff\xff\xffgetstatus openase";
    for (id, rule) in [
        ("warsow", r"\gamename\Warsow\protocol\22"),
        ("smokinguns", r"\gamename\smokinguns\protocol\68"),
        (
            "tremulous",
            r"\gamename\base\com_gamename\Tremulous\protocol\71",
        ),
        (
            "unvanquished",
            r"\gamename\base\version\Unvanquished 0.56.2 Linux\protocol\86",
        ),
    ] {
        let packet = [
            b"\xff\xff\xff\xffstatusResponse\n\\sv_hostname\\Fixture".as_slice(),
            rule.as_bytes(),
            b"\n",
        ]
        .concat();
        assert!(exchange(id, request, &packet).online, "{id}");
        assert!(!exchange("q3", request, &packet).online);
        assert!(
            !exchange(
                id,
                request,
                b"\xff\xff\xff\xffstatusResponse\n\\gamename\\baseq3\\protocol\\68\n"
            )
            .online
        );
    }
}

#[test]
fn gamespy_titles_use_advertised_port_and_check_identity() {
    for tag in ["postal2", "undying", "jbnightfire", "rmth2003"] {
        let reply = format!(r"\gamename\{tag}\hostname\Local\hostport\23456\final\");
        let s = exchange(tag, b"\\status\\", reply.as_bytes());
        assert!(s.online);
        assert_eq!(s.join_port, 23456);
        assert!(!exchange(tag, b"\\status\\", br"\gamename\other\final\").online);
    }
}
