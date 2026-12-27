//! Additional catalog entries and protocol separation.
use openase::{
    catalog::game,
    query::{QueryOptions, query_server},
};
use std::{collections::HashSet, net::UdpSocket, thread, time::Duration};

#[test]
fn catalog_notes_only_describe_entries_without_launch_or_query_support() {
    use openase::catalog::CatalogNote::*;
    for (id, note) in [
        ("codbigredps2", Console),
        ("wingsofpreyd", Demo),
        ("racko", LocalPlay),
        ("safecracker", SteamSinglePlayer),
    ] {
        assert_eq!(game(id).unwrap().catalog_note, Some(note));
    }
    for g in openase::catalog::all_profiles()
        .iter()
        .filter(|g| g.catalog_note.is_some())
    {
        assert!(!g.directory_ids.is_empty());
        assert!(
            !g.supports_queries() && !g.manual_lan && !g.direct_join_only(),
            "{}",
            g.id
        );
        assert!(
            g.multiplayer.is_none() && g.steam_appid.is_none(),
            "{}",
            g.id
        );
    }
}

#[test]
fn additional_titles_preserve_platforms_and_aliases() {
    let mut seen = HashSet::new();
    let mut active = 0;
    for g in openase::catalog::all_profiles()
        .iter()
        .filter(|g| !g.directory_ids.is_empty())
    {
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
    assert_eq!(active, 27);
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

#[test]
fn tesseract_master_treats_the_list_as_data_only() {
    use openase::{catalog::Master, query::fetch_master};
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let master = Master::Tesseract {
        address: listener.local_addr().unwrap().to_string(),
    };
    let timeout = Duration::from_secs(3);
    thread::scope(|scope| {
        scope.spawn(|| {
            let (mut client,_)=listener.accept().unwrap();
            client.set_read_timeout(Some(timeout)).unwrap();
            let mut command=[0;5];
            client.read_exact(&mut command).unwrap();
            assert_eq!(&command,b"list\n");
            client.write_all(b"addserver 192.0.2.1 420").unwrap();
            client.write_all(b"00\naddserver 192.0.2.1 42000\naddserver 127.0.0.1 42000\naddserver bad.host 1\naddserver 192.0.2.2 0\naddserver 192.0.2.3 1 extra\nexec file\naddserver 192.0.2.1 42001\n\0").unwrap();
        });
        let result = fetch_master(&master, timeout, "", 50).unwrap();
        assert_eq!(
            result
                .servers
                .iter()
                .map(|s| s.address.as_str())
                .collect::<Vec<_>>(),
            ["192.0.2.1:42000", "192.0.2.1:42001"]
        );
    })
}

#[test]
fn tesseract_reads_the_game_port_and_both_attribute_layouts() {
    let check = |reply: &[u8]| exchange("tesseract", b"\xff\xff\x2a", reply);
    let s = check(b"*\x02\x00\x08\x03\x06\x2f\x00test_ctf\0Public\0");
    assert!(s.online && !s.password);
    assert_eq!((s.map.as_str(), s.game_type.as_str()), ("test_ctf", "6"));
    assert_eq!(s.join_port, s.port);
    let s = check(b"*\x02\x01\x08\x05\x00\x80\x2c\x01\x04\x01\x64\0\x0c3Caf\x8b\0");
    assert!(s.online && s.password);
    assert_eq!((s.num_players, s.max_players), (1, Some(8)));
    assert_eq!(s.name, "Café");
    assert_eq!(s.rule("seconds_left"), Some("300"));
    assert_eq!(s.rule("paused"), Some("1"));
}

#[test]
fn tesseract_rejects_mismatched_truncated_and_impossible_replies() {
    let valid = b"*\x02\x00\x08\x03\x00\x00\x00map\0Server\0";
    for (index, value) in [(0, 41), (1, 1), (2, 9), (3, 0), (4, 4), (7, 5)] {
        let mut reply = *valid;
        reply[index] = value;
        assert!(!exchange("tesseract", b"\xff\xff\x2a", &reply).online);
    }
    for reply in [&valid[..valid.len() - 1], b"*\x02\x00\x08\x03\x00\x81\x00"] {
        assert!(!exchange("tesseract", b"\xff\xff\x2a", reply).online);
    }
}
