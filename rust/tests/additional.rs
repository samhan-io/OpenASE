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
    assert_eq!(active, 26);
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

#[test]
fn text_status_checks_edition_and_advertised_port() {
    let status = br"\status\";
    let jack = br"\hostname\Local\gsgamename\contractjack\modname\Mod\final\";
    let server = exchange("contractjack", status, jack);
    assert!(server.online);
    assert_eq!(server.mod_name, "Mod");
    assert!(!exchange("contractjack", status, br"\gsgamename\other\final\").online);
    for port in ["23457", "0", "65536", "garbage"] {
        let reply = format!(
            r"\hostname\Local\gamever\1.1\gamevariant\No ATV\timeelapsed\0\hostport\{port}\final\"
        );
        let s = exchange("dh2004", status, reply.as_bytes());
        assert_eq!(s.online, port == "23457");
        if s.online {
            assert_eq!(s.join_port, 23457);
        }
    }
    assert!(
        !exchange(
            "dh2004",
            status,
            br"\gamename\other\gamever\1.1\gamevariant\No ATV\timeelapsed\0\hostport\23457\final\"
        )
        .online
    );
}

#[test]
fn binary_status_separates_expansion_and_vietcong() {
    let request = openase::gamespy2::v2_request();
    let fear = b"\0\x04\x05\x06\x07hostname\0Test\0gsgamename\0fearxp2\0mapname\0Labs\0\0\0\0\0";
    assert_eq!(exchange("fearxp2", &request, fear).map, "Labs");
    assert!(!exchange("fear", &request, fear).online);
    assert!(!exchange("vietcong2", &request, fear).online);
    let vc=b"\0\x04\x05\x06\x07hostname\0Test\0extinfo\0FQ\x01\0uver\0\x31\0usermapid\0\x30\0hostport\0\x35\x31\x30\x30\0\0\0\0\0";
    let s = exchange("vietcong2", &request, vc);
    assert!(s.online);
    assert_eq!(s.join_port, 5100);
    assert!(!exchange("fearxp2", &request, vc).online);
}

#[test]
fn ut3_extracts_session_properties_and_preserves_wire_rules() {
    let request = openase::gamespy2::v3_request(None);
    let props = "EngineVersion=3808,p1073741825=DM-Test,p1073741826=UTGame.UTDeathmatch";
    let packet = |map: &str| {
        let mut bytes = b"\0\x04\x05\x06\x07splitnum\0\x80\0hostname\0Test\0hostport\0".to_vec();
        bytes.extend(format!("7777\0mapname\0{map}\0\0").as_bytes());
        bytes
    };
    let ut = packet(props);
    let s = exchange("ut3pc", &request, &ut);
    assert_eq!(s.map, "DM-Test");
    assert_eq!(s.game_type, "UTGame.UTDeathmatch");
    assert_eq!(s.rule("mapname"), Some(props));
    assert_eq!(s.join_port, 7777);
    assert!(!exchange("stella", &request, &ut).online);
    let bf = packet("Suez_Canal\0gamename\0stella");
    assert!(exchange("stella", &request, &bf).online);
    assert!(!exchange("ut3pc", &request, &bf).online);
}
