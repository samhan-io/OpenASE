//! Offline tests for the catalog, GameSpy, A2S, Steam, launch and ping stats.

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::net::{TcpListener, UdpSocket};
use std::time::Duration;

use openase::a2s::{parse_info, parse_players, parse_rules, reassemble_goldsrc};
use openase::catalog::{Master, Protocol, game, games};
use openase::gamespy::{gsseckey, parse_kv, parse_master_list, server_from_status};
use openase::launch::{expand_template, join_args, split_args};
use openase::model::Server;
use openase::quake3::{OUT_OF_BAND_PREFIX, Quake3Player, Quake3Server, parse_getservers_response};
use openase::query::{QueryOptions, apply_ping_stats, fetch_master, from_quake3, query_server};
use openase::settings::{GameSettings, ServerRef, Settings};
use openase::steam::parse_server_list;

// --- catalog ---

#[test]
fn display_order_is_alphabetical_without_changing_the_default_game() {
    let rows: Vec<_> = openase::catalog::games_by_name().collect();
    assert_eq!(games()[0].id, "q3");
    assert_eq!(rows.len(), games().len());
    assert!(
        rows.windows(2)
            .all(|pair| pair[0].name.to_lowercase() <= pair[1].name.to_lowercase())
    );
    assert!(
        games()
            .iter()
            .all(|entry| rows.iter().any(|row| std::ptr::eq(*row, entry)))
    );
}

#[test]
fn active_catalog_keeps_directory_launch_and_native_lan_profiles() {
    let active = games();
    assert_eq!(active.len(), 207);
    let without_active_reason: Vec<_> = active
        .iter()
        .filter(|game| {
            game.masters.is_empty()
                && game.join.is_empty()
                && game.id != "ase-devastation"
                && !(matches!(game.protocol, Protocol::Gamespy | Protocol::Gamespy2)
                    && !game.gamespy_name.is_empty())
        })
        .map(|game| game.id.as_str())
        .collect();
    assert!(
        without_active_reason.is_empty(),
        "{without_active_reason:?}"
    );
    assert!(active.iter().any(|game| game.id == "ase-devastation"));
}

#[test]
fn catalog_has_every_game_with_masters_and_join_template() {
    let active = games().iter().filter(|game| {
        !game.id.starts_with("ase-")
            && game.directory_ids.is_empty()
            && game.multiplayer.is_none()
            && game.protocol != Protocol::Community
    });
    let ids: Vec<&str> = active.clone().map(|game| game.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "q3",
            "urt",
            "oa",
            "et",
            "cod",
            "cod2",
            "cod4",
            "jk2",
            "jka",
            "rtcw",
            "ut99",
            "cs16",
            "tfc",
            "dod",
            "hl",
            "cz",
            "opfor",
            "dmc",
            "ricochet",
            "css",
            "dods",
            "hl2dm",
            "coduo",
            "ef",
            "ef2",
            "sof2",
            "unreal",
            "deusex",
            "rune",
            "wot",
            "mobileforces",
            "sstfe",
            "sstse",
            "nolf",
            "nolf2",
            "heretic2",
            "gore",
            "drakan",
            "turok2",
            "globalops",
            "vietcong",
            "bcommander",
            "mohaa",
            "mohaas",
            "mohaab",
            "bf1942",
            "qw",
            "q2",
            "kingpin",
            "daikatana",
            "sin",
            "descent3",
            "ut2004",
            "ut2003",
            "mta",
            "bf2",
            "bfv",
            "halo",
            "haloce",
            "swat4",
            "tribesv",
            "fear",
            "swbf",
            "renegade",
            "tribes",
            "tribes2",
            "doom3",
            "quake4",
            "sof",
            "savage",
            "ravenshield",
            "ghostrecon",
            "ghostrecond",
            "soaf",
            "soafd",
            "nwnee",
            "redfaction",
            "cs2",
            "csgo",
            "hldms",
            "blackmesa",
            "svencoop",
            "samp",
            "vcmp",
            "tf2",
            "quakelive"
        ]
    );
    for game in active {
        // No master lists the Red Storm titles any more: Add server and LAN only.
        let no_master = ["ghostrecon", "ghostrecond", "soaf", "soafd"];
        assert_eq!(
            game.masters.is_empty(),
            no_master.contains(&game.id.as_str()),
            "{} masters",
            game.id
        );
        if matches!(game.protocol, Protocol::Samp | Protocol::Vcmp) {
            assert!(game.join.is_empty());
        } else {
            assert!(
                game.join.contains("{address}") || game.join.contains("{ip}"),
                "{} join template",
                game.id
            );
        }
        assert!(
            openase::colors::parse_hex(&game.color).is_some(),
            "{} color",
            game.id
        );
    }
}

#[test]
fn legacy_catalog_preserves_editions_and_does_not_assume_query_support() {
    use std::collections::HashSet;

    let profiles = openase::catalog::all_profiles();
    let imported: Vec<_> = profiles
        .iter()
        .filter(|game| game.id.starts_with("ase-"))
        .collect();
    let all_ids: HashSet<_> = profiles.iter().map(|game| game.id.as_str()).collect();
    assert_eq!(all_ids.len(), profiles.len());
    assert_eq!(imported.len(), 105);
    assert!(imported.iter().all(|game| game.default_port > 0));
    let retail = game("ase-half-life").unwrap();
    assert_eq!(retail.name, "Half-Life (retail)");
    assert_eq!(game("hl").unwrap().steam_appid, Some(70));
    assert_ne!(
        game("ase-multi-theft-auto").unwrap().id,
        game("mta").unwrap().id
    );
    assert!(game("ase-aliens-vs-predator-2-demo").is_some());

    for entry in imported.iter().filter(|game| !game.supports_queries()) {
        assert!(entry.masters.is_empty());
        assert!(
            entry.join.is_empty()
                || entry.join.contains("{ip}")
                || entry.join.contains("{address}")
        );
    }
    let result = query_server(
        game("ase-hidden-dangerous").unwrap(),
        "not-a-real-server.invalid",
        27015,
        &QueryOptions::default(),
    );
    assert!(!result.online);
    assert_eq!(
        result.error.as_deref(),
        Some("server query protocol not verified")
    );

    let avp2 = game("ase-aliens-vs-predator-2").unwrap();
    assert_eq!(avp2.protocol, Protocol::Gamespy);
    assert_eq!(avp2.default_port, 27888);
    assert!(matches!(
        avp2.masters.as_slice(),
        [Master::Avp2 { address }] if address == "master.avp2msp.com:28900"
    ));
}

#[test]
fn avp2_master_lists_endpoints_before_the_connection_closes() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let fixture = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream
            .write_all(b"100\x01Ayl Master Server Version 1.0\x02")
            .unwrap();
        let mut request = [0; 3];
        stream.read_exact(&mut request).unwrap();
        assert_eq!(&request, b"001");
        stream.write_all(b"101\x012\x01192.0.2.1:27888\n").unwrap();
        stream.write_all(b"192.0.2.2:15106\n\x02").unwrap();
        assert_eq!(stream.read(&mut request).unwrap(), 0);
    });

    let list = fetch_master(&Master::Avp2 { address }, Duration::from_secs(1), "", 100).unwrap();
    assert_eq!(
        list.servers
            .iter()
            .map(|server| server.address.as_str())
            .collect::<Vec<_>>(),
        ["192.0.2.1:27888", "192.0.2.2:15106"]
    );
    fixture.join().unwrap();
}

#[test]
fn army_refresh_uses_the_listed_game_port_and_reuses_the_snapshot() {
    use std::io::{BufRead, BufReader};
    let mut definition = game("ase-america-s-army").unwrap().clone();
    let [Master::Army { url }] = definition.masters.as_mut_slice() else {
        panic!("missing AAO285 server list");
    };
    assert_eq!(url, "https://play.aao285.gg/api/servers");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    *url = format!("http://{}/servers", listener.local_addr().unwrap());
    let fixture = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut lines = BufReader::new(&stream).lines();
        assert_eq!(lines.next().unwrap().unwrap(), "GET /servers HTTP/1.1");
        for line in lines {
            if line.unwrap().is_empty() {
                break;
            }
        }
        let body = r#"{"servers":[{"name":"Coop","nativeAddress":"play.aao285.gg:1728","publicPort":1728,"status":"online"}]}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let options = QueryOptions::default();
    let list = fetch_master(&definition.masters[0], options.timeout, "", 100).unwrap();
    fixture.join().unwrap();
    assert_eq!(list.servers[0].address, "play.aao285.gg:1728");
    let server = query_server(&definition, "play.aao285.gg", 1728, &options);
    assert!(server.listed && server.ping.is_none());
    assert_eq!(server.name, "Coop");
    let absent = query_server(&definition, "play.aao285.gg", 1716, &options);
    assert!(!absent.has_info());
    assert_eq!(absent.packet_loss, None);
}

#[test]
fn legacy_games_using_the_ase_protocol_query_the_game_port_plus_123() {
    for (id, tag) in [
        ("ase-far-cry", "farcry"),
        ("ase-devastation", "devastation"),
        ("ase-chaser", "chaser"),
        ("ase-chaser", "chaserd"),
        ("ase-chaser-demo", "chaserd"),
        ("ase-chrome", "chrome"),
        ("ase-painkiller", "painkiller"),
        ("ase-scorched3d", "scorch3d"),
    ] {
        let definition = game(id).unwrap();
        let listener = UdpSocket::bind("127.0.0.1:0").unwrap();
        listener
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let query_port = listener.local_addr().unwrap().port();
        let game_port = query_port - 123;
        let server = std::thread::spawn(move || {
            let mut request = [0; 32];
            let (size, addr) = listener.recv_from(&mut request).unwrap();
            assert_eq!(&request[..size], b"s");
            let mut reply = b"EYE1".to_vec();
            let port = game_port.to_string();
            for value in [
                tag, &port, "Local", "DM", "testmap", "1", "0", "0", "16", "",
            ] {
                reply.push(u8::try_from(value.len() + 1).unwrap());
                reply.extend_from_slice(value.as_bytes());
            }
            listener.send_to(&reply, addr).unwrap();
        });
        let options = QueryOptions {
            timeout: Duration::from_secs(2),
            pings: 1,
            retries: 0,
        };
        let reply = query_server(definition, "127.0.0.1", game_port, &options);
        server.join().unwrap();
        if id == "ase-chaser" && tag == "chaserd" {
            assert!(!reply.online);
            continue;
        }
        assert!(reply.online, "{id} {:?}", reply.error);
        assert_eq!(reply.game, id);
        assert_eq!(reply.name, "Local");
        assert_eq!(reply.join_port, game_port);
    }
}

#[test]
fn catalog_protocols_match_games() {
    assert_eq!(game("cod2").unwrap().protocol, Protocol::Quake3);
    assert_eq!(game("ut99").unwrap().protocol, Protocol::Gamespy);
    assert_eq!(game("cs16").unwrap().protocol, Protocol::A2s);
    assert_eq!(game("jka").unwrap().protocol, Protocol::Quake3);
    assert_eq!(game("tfc").unwrap().protocol, Protocol::A2s);
    assert_eq!(game("dod").unwrap().steam_appid, Some(30));
    assert!(matches!(
        game("cs16").unwrap().masters[0],
        Master::SteamWeb { .. }
    ));
    assert_eq!(game("bf2").unwrap().protocol, Protocol::Gamespy3);
    assert_eq!(game("halo").unwrap().protocol, Protocol::Gamespy2);
    assert_eq!(game("bf1942").unwrap().protocol, Protocol::Gamespy);
    assert!(matches!(
        game("bf2").unwrap().masters[0],
        Master::GamespySb { .. }
    ));
}

#[test]
fn game_type_names_are_mapped() {
    assert_eq!(
        game("cod2").unwrap().game_type_name("sd"),
        "Search and Destroy"
    );
    assert_eq!(game("q3").unwrap().game_type_name("4"), "CTF");
    assert_eq!(
        game("ut99").unwrap().game_type_name("CTFGame"),
        "Capture the Flag"
    );
    assert_eq!(
        game("bf1942").unwrap().game_type_name("objectivemode"),
        "Objective"
    );
    assert_eq!(game("jk2").unwrap().game_type_name("6"), "Saga");
    assert_eq!(game("jka").unwrap().game_type_name("4"), "Power Duel");
    assert_eq!(game("jka").unwrap().game_type_name("7"), "Siege");
    assert_eq!(game("rtcw").unwrap().game_type_name("5"), "Objective");
    assert_eq!(game("rtcw").unwrap().game_type_name("6"), "Stopwatch");
    assert_eq!(game("q3").unwrap().game_type_name("99"), "99");
    assert_eq!(game("bf2").unwrap().game_type_name("gpm_cq"), "Conquest");
    assert_eq!(game("bfv").unwrap().game_type_name("coop"), "Co-op");
}

// --- Quake 3 family ---

#[test]
fn cod_master_packet_with_newline_header_and_eof() {
    let mut packet = OUT_OF_BAND_PREFIX.to_vec();
    packet.extend_from_slice(b"getserversResponse\n\0\\");
    packet.extend_from_slice(&[192, 168, 1, 10, 0x70, 0xe0]);
    packet.extend_from_slice(b"\\EOF");
    assert_eq!(
        parse_getservers_response(&packet).unwrap(),
        vec!["192.168.1.10:28896".to_string()]
    );
}

#[test]
fn elite_force_master_hex_addresses() {
    let mut packet = OUT_OF_BAND_PREFIX.to_vec();
    packet.extend_from_slice(b"getserversResponse \\c0df186a6d38\\4A5B74856D39\\EOT");
    assert_eq!(
        parse_getservers_response(&packet).unwrap(),
        vec![
            "192.223.24.106:27960".to_string(),
            "74.91.116.133:27961".to_string()
        ]
    );
}

#[test]
fn quake3_status_is_normalized() {
    let raw = Quake3Server {
        host: "1.2.3.4".into(),
        port: 28960,
        online: true,
        info: BTreeMap::from([
            ("sv_hostname".to_string(), "^1Red".to_string()),
            ("mapname".to_string(), "mp_toujane".to_string()),
            ("g_gametype".to_string(), "sd".to_string()),
            ("fs_game".to_string(), "mods/pam".to_string()),
            ("sv_maxclients".to_string(), "20".to_string()),
            ("pswrd".to_string(), "1".to_string()),
        ]),
        players: vec![
            Quake3Player {
                score: 5,
                ping: 40,
                name: "A".into(),
            },
            Quake3Player {
                score: 1,
                ping: 0,
                name: "Bot".into(),
            },
        ],
        error: None,
        ping_ms: Some(30),
    };
    let server = from_quake3(game("cod2").unwrap(), raw);
    assert_eq!(server.name, "^1Red");
    assert_eq!(server.map, "mp_toujane");
    assert_eq!(server.game_type, "sd");
    assert_eq!(server.mod_name, "mods/pam");
    assert_eq!(
        (server.num_players, server.max_players, server.bots),
        (2, Some(20), 1)
    );
    assert!(server.password);
}

// --- GameSpy ---

#[test]
fn gsseckey_matches_reference_vectors() {
    assert_eq!(gsseckey(b"DMCGWJ", b"Z5Nfb0"), "J/tBHrv9");
    assert_eq!(gsseckey(b"ABCDEF", b"Z5Nfb0"), "5OOIQ5Ha");
    assert_eq!(gsseckey(b"Ui4Lq8", b"Z5Nfb0"), "H68DUrhv");
}

#[test]
fn gamespy_master_list_is_parsed() {
    let data = b"\\ip\\1.2.3.4:7778\\ip\\5.6.7.8:9000\\final\\";
    assert_eq!(
        parse_master_list(data),
        vec!["1.2.3.4:7778", "5.6.7.8:9000"]
    );
}

#[test]
fn gamespy_status_builds_server_and_players() {
    let pairs = parse_kv(
        "\\hostname\\My UT\\hostport\\7777\\mapname\\CTF-Face\\gametype\\CTFGame\\numplayers\\2\\maxplayers\\16\\password\\True\\player_0\\Alice\\frags_0\\12\\ping_0\\ 48\\player_1\\Bob\\frags_1\\-1\\ping_1\\90\\queryid\\12.1\\final\\",
    );
    let server = server_from_status("ut99", "9.9.9.9", 7778, pairs);
    assert_eq!(server.name, "My UT");
    assert_eq!(server.join_address(), "9.9.9.9:7777");
    assert_eq!(server.game_type, "CTFGame");
    assert_eq!((server.num_players, server.max_players), (2, Some(16)));
    assert!(server.password);
    assert_eq!(server.players.len(), 2);
    assert_eq!(
        (server.players[0].score, server.players[0].ping),
        (12, Some(48))
    );
    assert!(!server.rules.contains_key("player_0"));
}

#[test]
fn bridge_commander_reads_game_type_from_mapname() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let port = socket.local_addr().unwrap().port();
    let responder = std::thread::spawn(move || {
        let (_, client) = socket.recv_from(&mut [0; 128]).unwrap();
        socket
            .send_to(
                br"\hostname\Bridge Commander\mapname\SBA\system\Vesuvi\final\",
                client,
            )
            .unwrap();
    });
    let game = game("bcommander").unwrap();
    let options = QueryOptions {
        timeout: Duration::from_secs(2),
        pings: 1,
        retries: 0,
    };
    let server = query_server(game, "127.0.0.1", port, &options);
    responder.join().unwrap();
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.game_type, "SBA");
    assert_eq!(
        game.game_type_name(&server.game_type),
        "Starbase Attack/Defend"
    );
}

// --- A2S ---

#[test]
fn a2s_source_info_is_parsed() {
    let mut body = vec![b'I', 48];
    for text in ["Name", "de_dust2", "cstrike", "Counter-Strike"] {
        body.extend_from_slice(text.as_bytes());
        body.push(0);
    }
    body.extend_from_slice(&[10, 0, 12, 32, 2, b'd', b'w', 1, 1]);
    body.extend_from_slice(b"1.1.2.7\0");
    let info = parse_info(&body).unwrap();
    assert_eq!(
        (info.name.as_str(), info.map.as_str(), info.folder.as_str()),
        ("Name", "de_dust2", "cstrike")
    );
    assert_eq!((info.players, info.max_players, info.bots), (12, 32, 2));
    assert!(info.password && info.vac);
    assert_eq!(info.version, "1.1.2.7");
}

#[test]
fn a2s_goldsrc_info_is_parsed() {
    let mut body = vec![b'm'];
    for text in [
        "1.2.3.4:27015",
        "Old",
        "de_nuke",
        "cstrike",
        "Counter-Strike",
    ] {
        body.extend_from_slice(text.as_bytes());
        body.push(0);
    }
    body.extend_from_slice(&[5, 20, 47, b'd', b'w', 0, 0, 1, 3]);
    let info = parse_info(&body).unwrap();
    assert_eq!((info.name.as_str(), info.map.as_str()), ("Old", "de_nuke"));
    assert_eq!((info.players, info.max_players, info.bots), (5, 20, 3));
    assert!(info.vac && !info.password);
}

#[test]
fn a2s_players_and_rules_are_parsed() {
    let mut body = vec![b'D', 1, 0];
    body.extend_from_slice(b"Alice\0");
    body.extend_from_slice(&7i32.to_le_bytes());
    body.extend_from_slice(&125.5f32.to_le_bytes());
    let players = parse_players(&body).unwrap();
    assert_eq!(players[0].name, "Alice");
    assert_eq!((players[0].score, players[0].time_secs), (7, Some(125)));

    let mut rules = vec![b'E', 2, 0];
    rules.extend_from_slice(b"mp_timelimit\x0020\x00sv_gravity\x00800\x00");
    assert_eq!(
        parse_rules(&rules).unwrap()[1],
        ("sv_gravity".to_string(), "800".to_string())
    );
}

#[test]
fn a2s_goldsrc_split_packets_are_reassembled_in_order() {
    let header = [0xfe, 0xff, 0xff, 0xff, 1, 2, 3, 4];
    let mut first = header.to_vec();
    first.push(0x02); // index 0, total 2
    first.extend_from_slice(&[0xff, 0xff, 0xff, 0xff, b'E', 1]);
    let mut second = header.to_vec();
    second.push(0x12); // index 1, total 2
    second.extend_from_slice(b"\0a\0b\0");
    let body = reassemble_goldsrc(&[second, first]).unwrap();
    assert_eq!(
        parse_rules(&body).unwrap(),
        vec![("a".to_string(), "b".to_string())]
    );
}

// --- Steam ---

#[test]
fn steam_server_list_json_is_parsed() {
    let json = r#"{"response":{"servers":[{"addr":"1.2.3.4:27015","gameport":27015},{"addr":"5.6.7.8:27016"}]}}"#;
    assert_eq!(
        parse_server_list(json).unwrap(),
        vec!["1.2.3.4:27015", "5.6.7.8:27016"]
    );
    assert!(parse_server_list(r#"{"response":{}}"#).unwrap().is_empty());
}

// --- launch ---

#[test]
fn quakeworld_extra_args_precede_join_arguments() {
    let settings = GameSettings {
        extra_args: r#"-basedir "C:\Quake Files" -game qw +set marker "{address}""#.into(),
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    let server = Server::new("qw", "127.0.0.1", 27500);
    assert_eq!(
        join_args(game("qw").unwrap(), &settings, &server, ""),
        [
            "-basedir",
            r"C:\Quake Files",
            "-game",
            "qw",
            "+set",
            "marker",
            "{address}",
            "+name",
            "Player One",
            "+connect",
            "127.0.0.1:27500",
        ],
    );
}

#[test]
fn legacy_clients_get_their_join_options_and_game_port() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    let mut server = Server::new("", "127.0.0.1", 28001);
    server.join_port = 28000;
    for (id, expected) in [
        (
            "nolf",
            &[
                "+connect",
                "127.0.0.1:28000",
                "+NetPlayerName",
                "Player One",
            ][..],
        ),
        (
            "nolf2",
            &[
                "-GOMULTIJOIN",
                "1",
                "+join",
                "127.0.0.1:28000",
                "+password",
                "two words",
            ],
        ),
        (
            "gore",
            &["--connect", "127.0.0.1:28000", "--password", "two words"],
        ),
        (
            "vietcong",
            &[
                "-ip",
                "127.0.0.1",
                "-hostport",
                "28000",
                "-password",
                "two words",
            ],
        ),
        (
            "tribesv",
            &["127.0.0.1:28000?Name=Player One?JoinPassword=two words"],
        ),
    ] {
        assert_eq!(
            join_args(game(id).unwrap(), &settings, &server, "two words"),
            expected,
            "{id}"
        );
    }
}

#[test]
fn classic_gamespy_clients_use_advertised_or_supplied_ports() {
    for (id, tag, command) in [
        // Battlezone II 1.3, BZone.exe flags: https://matesfamily.org/bz2/Readme13.pdf#page=18
        ("ase-battlezone-ii", "bz2", "-connect"),
        ("ase-blood-2", "blood2", "+Connect"),
        ("ase-shogo", "shogo", "+Connect"),
    ] {
        let definition = game(id).unwrap();
        assert_eq!(definition.protocol, Protocol::Gamespy);
        match definition.masters.as_slice() {
            [Master::Shogo { url }] if tag == "shogo" => {
                assert_eq!(url, "https://www.shogoservers.com/")
            }
            [
                Master::Networks333 { gamename, .. },
                Master::HttpList { url },
            ] if tag == "blood2" => {
                assert_eq!(gamename, tag);
                assert_eq!(url, "https://maraakate.org/gamespy/blood2.txt");
            }
            [Master::Networks333 { gamename, .. }] if tag == "bz2" => assert_eq!(gamename, tag),
            _ => panic!("missing directory for {id}"),
        }
        let mut server = server_from_status(id, "192.0.2.1", 27888, vec![]);
        assert_eq!(server.join_port, 27888);
        server = server_from_status(id, "192.0.2.1", 27888, parse_kv("\\hostport\\17771"));
        assert_eq!(
            join_args(definition, &GameSettings::default(), &server, ""),
            [command, "192.0.2.1:17771"]
        );
        let row = serde_json::json!({"ip":"192.0.2.1", "queryport":17771, "gamename":tag});
        assert_eq!(
            openase::networks333::preview(&row).unwrap().join_port,
            17771
        );
    }
}

#[test]
fn classic_gamespy_direct_queries_allow_missing_but_not_conflicting_tags() {
    let options = QueryOptions {
        pings: 1,
        retries: 0,
        timeout: Duration::from_millis(300),
    };
    for (id, tag) in [("ase-battlezone-ii", "BZ2"), ("ase-blood-2", "Blood2")] {
        for (fields, valid) in [
            (String::new(), true),
            (format!(r"\gsgamename\{tag}"), true),
            (r"\gamename\shogo".into(), false),
            (format!(r"\gamename\{tag}\gsgamename\shogo"), false),
        ] {
            let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
            let port = socket.local_addr().unwrap().port();
            let fixture = std::thread::spawn(move || {
                socket
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let (_, peer) = socket.recv_from(&mut [0; 32]).unwrap();
                let reply = format!(r"\hostname\Test{fields}\final\");
                socket.send_to(reply.as_bytes(), peer).unwrap();
            });
            let server = query_server(game(id).unwrap(), "127.0.0.1", port, &options);
            fixture.join().unwrap();
            assert_eq!(server.online, valid, "{id}: {server:?}");
        }
    }
}

#[test]
fn lithtech_fallback_uses_only_the_matching_game_port() {
    for (id, offset, matches) in [
        ("ase-blood-2", 166, true),
        ("ase-shogo", 149, true),
        ("ase-shogo", 149, false),
    ] {
        // A whole block of consecutive ports may be reserved on Windows.
        // Try spaced pairs below the ephemeral range and keep both sockets
        // bound so that concurrent tests cannot reuse either endpoint.
        let (game_socket, query_socket) = (0..100u16)
            .find_map(|index| {
                let port = 20000 + index * 257;
                let game = UdpSocket::bind(("127.0.0.1", port)).ok()?;
                let query = UdpSocket::bind(("127.0.0.1", port + offset)).ok()?;
                Some((game, query))
            })
            .expect("could not reserve a loopback LithTech port pair");
        let port = game_socket.local_addr().unwrap().port();
        let fixture = std::thread::spawn(move || {
            query_socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut buf = [0; 32];
            let (len, peer) = query_socket.recv_from(&mut buf).unwrap();
            assert_eq!(&buf[..len], b"\\status\\");
            let hostport = if matches { port } else { port + 1 };
            let reply = format!("\\hostname\\Test\\hostport\\{hostport}\\final\\");
            query_socket.send_to(reply.as_bytes(), peer).unwrap();
        });
        let options = QueryOptions {
            timeout: Duration::from_millis(300),
            pings: 1,
            retries: 0,
        };
        let server = query_server(game(id).unwrap(), "127.0.0.1", port, &options);
        fixture.join().unwrap();
        assert_eq!(server.online, matches);
        assert_eq!((server.port, server.join_port), (port, port));
    }
}

#[test]
fn flashpoint_editions_use_separate_servers_and_query_the_next_port() {
    let classic = game("ase-operation-flashpoint").unwrap();
    let resistance = game("ase-operation-flashpoint-resistance").unwrap();
    assert!(
        matches!(classic.masters.as_slice(), [Master::Networks333 { gamename, .. }] if gamename == "opflash")
    );
    assert_eq!(classic.default_port, 2234);
    assert!(
        matches!(resistance.masters.as_slice(), [Master::HttpList { url }]
        if url == "https://master.ofpisnotdead.com/servers.txt")
    );
    for (game, expected) in [(classic, "opflash"), (resistance, "opflashr")] {
        check_flashpoint(game, expected);
    }
}

fn check_flashpoint(game: &openase::catalog::Game, expected: &str) {
    let options = QueryOptions {
        timeout: Duration::from_secs(2),
        pings: 1,
        retries: 0,
    };
    assert!(!query_server(game, "127.0.0.1", u16::MAX, &options).online);
    for (fields, valid) in [
        (r"\gamename\opflash", expected == "opflash"),
        (r"\gamename\opflashr", expected == "opflashr"),
        (r"\gamename\other", false),
        (r"\gamename\\gsgamename\ OpFlash ", expected == "opflash"),
        (r"\gamename\  \gsgamename\opflashr", expected == "opflashr"),
        (
            r"\gamename\opflash\gsgamename\opflashr",
            expected == "opflash",
        ),
        (r"\gamename\other\gsgamename\opflash", false),
    ] {
        let listener = UdpSocket::bind("127.0.0.1:0").unwrap();
        listener.set_read_timeout(Some(options.timeout)).unwrap();
        let port = listener.local_addr().unwrap().port() - 1;
        let fixture = std::thread::spawn(move || {
            let mut buf = [0; 32];
            let (len, peer) = listener.recv_from(&mut buf).unwrap();
            assert_eq!(&buf[..len], b"\\status\\");
            let status = format!("{fields}\\hostport\\{port}\\mod\\RES\\password\\1\\final\\");
            listener.send_to(status.as_bytes(), peer).unwrap();
        });
        let server = query_server(game, "127.0.0.1", port, &options);
        fixture.join().unwrap();
        assert_eq!(server.online, valid, "{fields} for {expected}");
        if server.online {
            assert_eq!((server.port, server.join_port), (port, port));
            assert_eq!(server.mod_name, "RES");
            assert!(server.password);
            let settings = GameSettings {
                player_name: "Player One".into(),
                ..Default::default()
            };
            assert_eq!(
                join_args(game, &settings, &server, "two words"),
                [
                    "-connect=127.0.0.1",
                    &format!("-port={port}"),
                    "-name=Player One",
                    "-password=two words"
                ]
            );
        }
    }
}

#[test]
fn joins_use_the_game_port_and_omit_empty_options() {
    let settings = GameSettings::default();
    let mut server = Server::new("", "192.0.2.1", 2303);
    server.join_port = 2302;
    let args = |id, password| join_args(game(id).unwrap(), &settings, &server, password);
    assert_eq!(
        args("ase-operation-flashpoint-resistance", ""),
        ["-connect=192.0.2.1", "-port=2302"]
    );
    assert_eq!(
        args("ase-giants-citizen-kabuto", ""),
        ["-join", "192.0.2.1", "-port", "2302"]
    );
    assert_eq!(args("fear", ""), ["+join", "192.0.2.1:2302"]);
    assert_eq!(
        args("fear", "two words"),
        ["+join", "192.0.2.1:2302", "+password", "two words"]
    );
    assert_eq!(args("mta", ""), ["mtasa://192.0.2.1:2302"]);
    assert_eq!(args("mta", "secret"), ["mtasa://:secret@192.0.2.1:2302"]);
    assert_eq!(
        args("qw", "secret"),
        ["+password", "secret", "+connect", "192.0.2.1:2302"]
    );
}

#[test]
fn medal_of_honor_checks_the_advertised_port_before_switching_sockets() {
    let timeout = Duration::from_secs(2);
    for id in ["mohaa", "mohaas", "mohaab"] {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.set_read_timeout(Some(timeout)).unwrap();
        let query = socket.local_addr().unwrap().port();
        let port = query - 97;
        for advertised in [port, port + 1] {
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let (_, peer) = socket.recv_from(&mut [0; 128]).unwrap();
                    let reply = format!(r"\gamename\{id}\hostport\{advertised}\final\");
                    socket.send_to(reply.as_bytes(), peer).unwrap();
                });
                let resolved = openase::query::resolve_query_port(
                    game(id).unwrap(),
                    "127.0.0.1",
                    port,
                    timeout,
                );
                assert_eq!(resolved, if advertised == port { query } else { port });
            });
        }
    }
}

#[test]
fn medal_of_honor_sets_optional_password_before_the_connect_command() {
    let settings = GameSettings::default();
    for id in ["mohaa", "mohaas", "mohaab"] {
        let definition = game(id).unwrap();
        let mut server = Server::new(id, "127.0.0.1", 12300);
        server.join_port = 12203;
        let named = GameSettings {
            player_name: "Test Player".into(),
            ..Default::default()
        };
        assert_eq!(
            join_args(definition, &named, &server, "pw"),
            [
                "+set",
                "name",
                "Test Player",
                "+password",
                "pw",
                "+connect",
                "127.0.0.1:12203"
            ]
        );
        assert_eq!(
            join_args(definition, &settings, &server, ""),
            ["+connect", "127.0.0.1:12203"]
        );
        assert_eq!(
            join_args(definition, &settings, &server, "two words"),
            ["+password", "two words", "+connect", "127.0.0.1:12203"]
        );
        let literal = "one\" two {address}";
        assert_eq!(
            join_args(definition, &settings, &server, literal),
            ["+password", literal, "+connect", "127.0.0.1:12203"]
        );
    }
}

#[test]
fn serious_sam_uses_quick_join_and_optional_password() {
    for id in ["sstfe", "sstse"] {
        let game = game(id).unwrap();
        let server = Server::new(id, "127.0.0.1", 25600);
        let settings = GameSettings::default();
        assert_eq!(
            join_args(game, &settings, &server, ""),
            ["+connect", "127.0.0.1:25600", "+quickjoin"],
        );
        assert_eq!(
            join_args(game, &settings, &server, "two words"),
            [
                "+connect",
                "127.0.0.1:25600",
                "+quickjoin",
                "+password",
                "two words"
            ],
        );
    }
}

#[test]
fn template_drops_groups_with_empty_values() {
    let vars = HashMap::from([
        ("address", "1.2.3.4:28960".to_string()),
        ("name", "Thomas".to_string()),
        ("password", String::new()),
    ]);
    assert_eq!(
        expand_template(
            "[+name \"{name}\" ][+password \"{password}\" ]+connect {address}",
            &vars
        ),
        "+name \"Thomas\" +connect 1.2.3.4:28960"
    );
}

#[test]
fn split_args_honors_quotes() {
    assert_eq!(
        split_args("+name \"Big Boss\" +connect 1.2.3.4"),
        vec!["+name", "Big Boss", "+connect", "1.2.3.4"]
    );
}

#[test]
fn join_args_use_mod_and_unreal_join_port() {
    let mut server = Server::new("q3", "1.2.3.4", 27960);
    server.mod_name = "osp".into();
    let settings = GameSettings {
        player_name: "Me".into(),
        ..GameSettings::default()
    };
    assert_eq!(
        join_args(game("q3").unwrap(), &settings, &server, ""),
        vec![
            "+set",
            "fs_game",
            "osp",
            "+name",
            "Me",
            "+connect",
            "1.2.3.4:27960"
        ]
    );

    server.mod_name = "baseq3".into();
    assert_eq!(
        join_args(game("q3").unwrap(), &GameSettings::default(), &server, "pw"),
        vec!["+password", "pw", "+connect", "1.2.3.4:27960"]
    );

    let mut ut = Server::new("ut99", "5.6.7.8", 7778);
    ut.join_port = 7777;
    assert_eq!(
        join_args(game("ut99").unwrap(), &settings, &ut, ""),
        vec!["5.6.7.8:7777?Name=Me"]
    );

    let mut bf2 = Server::new("bf2", "9.8.7.6", 29900);
    bf2.join_port = 16567;
    bf2.mod_name = "pr".into();
    assert_eq!(
        join_args(game("bf2").unwrap(), &GameSettings::default(), &bf2, ""),
        vec![
            "+modPath",
            "mods/pr",
            "+joinServer",
            "9.8.7.6",
            "+port",
            "16567",
            "+menu",
            "1",
            "+fullscreen",
            "1"
        ]
    );
}

// --- ping stats and settings ---

#[test]
fn ping_flux_and_loss_are_computed() {
    let mut server = Server::new("q3", "h", 1);
    let samples = [40, 50, 60].map(Duration::from_millis);
    apply_ping_stats(&mut server, &samples, 4);
    assert_eq!(
        (server.ping, server.flux, server.packet_loss),
        (Some(50), Some(10), Some(25))
    );
}

#[test]
fn favorites_and_recent_are_managed() {
    let mut settings = Settings::default();
    let a = ServerRef {
        game: "q3".into(),
        address: "1.1.1.1:27960".into(),
    };
    settings.toggle_favorite(a.clone());
    assert!(settings.is_favorite(&a));
    settings.toggle_favorite(a.clone());
    assert!(!settings.is_favorite(&a));
    for i in 0..25 {
        settings.add_recent(ServerRef {
            game: "q3".into(),
            address: format!("1.1.1.{i}:27960"),
        });
    }
    settings.add_recent(ServerRef {
        game: "q3".into(),
        address: "1.1.1.10:27960".into(),
    });
    assert_eq!(settings.recent.len(), openase::settings::RECENT_LIMIT);
    assert_eq!(settings.recent[0].address, "1.1.1.10:27960");
}

// --- GeoIP and countries ---

#[test]
fn geoip_lookup_uses_ranges_and_skips_reserved() {
    use openase::geoip::GeoIp;
    let geoip = GeoIp::parse(
        "0.0.0.0,0.255.255.255,ZZ\n1.0.0.0,1.0.0.255,AU\n2.26.0.0,2.26.0.255,FI\n2001:200::,2001:200:ffff:ffff:ffff:ffff:ffff:ffff,JP\n",
    );
    assert_eq!(geoip.len(), 3);
    assert_eq!(geoip.lookup_host("1.0.0.42"), Some("AU"));
    assert_eq!(geoip.lookup_host("2.26.0.255"), Some("FI"));
    assert_eq!(geoip.lookup_host("2.26.1.0"), None);
    assert_eq!(geoip.lookup_host("0.1.2.3"), None);
    assert_eq!(geoip.lookup_host("example.org"), None);
}

#[test]
fn geoip_month_and_url() {
    use openase::geoip::{download_url, year_month_from_days};
    assert_eq!(year_month_from_days(0), (1970, 1));
    assert_eq!(year_month_from_days(20_399), (2025, 11)); // 2025-11-07
    assert_eq!(year_month_from_days(20_818), (2026, 12)); // 2026-12-31
    assert_eq!(year_month_from_days(19_782), (2024, 2)); // 2024-02-29
    assert_eq!(
        download_url(2026, 1),
        "https://download.db-ip.com/free/dbip-country-lite-2026-01.csv.gz"
    );
}

#[test]
fn country_names_are_short_and_sorted() {
    use openase::countries::{COUNTRIES, country_name};
    assert!(COUNTRIES.windows(2).all(|pair| pair[0].0 < pair[1].0));
    assert_eq!(country_name("FR"), Some("France"));
    assert_eq!(country_name("KR"), Some("South Korea"));
    assert_eq!(country_name("ZZ"), None);
}

// --- custom filters, LAN, updates, lists ---

#[test]
fn custom_filter_rules_match_numbers_text_and_rules() {
    use openase::rules::{CustomFilter, Op, Rule};
    let mut server = Server::new("cod2", "1.2.3.4", 28960);
    server.name = "^1Big ^7Server".into();
    server.map = "mp_toujane".into();
    server.num_players = 12;
    server.ping = Some(40);
    server.game_type = "sd".into();
    server.rules.insert("scr_killcam".into(), "1".into());
    let rule = |key: &str, op, value: &str| Rule {
        key: key.into(),
        op,
        value: value.into(),
    };

    assert!(rule("name", Op::Contains, "big server").matches(&server));
    assert!(rule("players", Op::Greater, "10").matches(&server));
    assert!(!rule("ping", Op::Greater, "50").matches(&server));
    assert!(rule("gametype", Op::Equals, "Search and Destroy").matches(&server));
    assert!(rule("scr_killcam", Op::Equals, "1").matches(&server));
    assert!(rule("missing_key", Op::NotEquals, "x").matches(&server));
    assert!(!rule("missing_key", Op::Equals, "x").matches(&server));

    let filter = CustomFilter {
        name: "Busy S&D".into(),
        game: "cod2".into(),
        rules: vec![
            rule("players", Op::Greater, "5"),
            rule("map", Op::Contains, "toujane"),
        ],
        color: Some("#ffe0a0".into()),
        legacy: None,
    };
    assert!(filter.matches(&server));
    assert!(
        !CustomFilter {
            game: "q3".into(),
            ..filter.clone()
        }
        .matches(&server)
    );
}

#[test]
fn lan_answers_are_mapped_to_games() {
    use openase::lan::guess_quake3_game;
    let info = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    assert_eq!(
        guess_quake3_game(&info(&[("protocol", "68"), ("gamename", "baseq3")]), 27960),
        "q3"
    );
    assert_eq!(
        guess_quake3_game(&info(&[("protocol", "68"), ("gamename", "q3urt43")]), 27960),
        "urt"
    );
    assert_eq!(guess_quake3_game(&info(&[("protocol", "71")]), 27960), "oa");
    assert_eq!(guess_quake3_game(&info(&[("protocol", "84")]), 27960), "et");
    assert_eq!(
        guess_quake3_game(&info(&[("protocol", "118")]), 28960),
        "cod2"
    );
    assert_eq!(
        guess_quake3_game(&info(&[("protocol", "6"), ("shortversion", "1.7")]), 28960),
        "cod4"
    );
    assert_eq!(
        guess_quake3_game(&info(&[("protocol", "6"), ("shortversion", "1.5")]), 28960),
        "cod"
    );
}

#[test]
fn update_versions_compare() {
    use openase::update::{is_newer, parse_version};
    assert_eq!(parse_version("v0.6.1"), Some((0, 6, 1)));
    assert!(is_newer("v0.7.0", "0.6.0"));
    assert!(is_newer("v0.9.11", "0.9.10"));
    assert!(!is_newer("v0.9.10", "0.9.11"));
    assert!(is_newer("v0.9.10", "0.9.9"));
    assert!(!is_newer("v0.9.9", "0.9.10"));
    assert!(is_newer("1.0", "0.9.9"));
    assert!(!is_newer("v0.6.0", "0.6.0"));
    assert!(!is_newer("garbage", "0.6.0"));
}

#[test]
fn server_list_files_are_parsed() {
    use openase::settings::parse_address_list;
    let text = "1.2.3.4:27960\n\\ip\\5.6.7.8:7778\\ip\\ 5.6.7.8:7778\nplay.example.org:28960 junk 999.1:2 nohost:12";
    assert_eq!(
        parse_address_list(text),
        vec!["1.2.3.4:27960", "5.6.7.8:7778", "play.example.org:28960"]
    );
}

#[test]
fn favorite_groups_default_and_move() {
    let mut settings = Settings::default();
    let server = ServerRef {
        game: "q3".into(),
        address: "1.1.1.1:27960".into(),
    };
    settings.toggle_favorite(server.clone());
    assert_eq!(settings.favorite_group(&server), "Favorites1");
    settings.add_favorite_to(server.clone(), "Favorites3");
    assert_eq!(settings.favorites.len(), 1);
    assert_eq!(settings.favorites_in("Favorites3"), vec![server]);
}

#[test]
fn launch_mod_skips_base_mod_and_display_strings() {
    let rtcw = game("rtcw").unwrap();
    assert_eq!(rtcw.launch_mod("main"), "");
    assert_eq!(rtcw.launch_mod("shrub"), "shrub");
    assert_eq!(rtcw.launch_mod("Dark-MoD v5.1"), "");
    assert_eq!(rtcw.launch_mod(""), "");
}

#[test]
fn game_to_query_port_offsets() {
    let expected = [
        "postal2",
        "undying",
        "ase-kiss-psycho-circus",
        "ase-nerf-arenablast",
        "ase-no-one-lives-forever-2-demo",
        "ase-serious-sam-the-second-encounter-demo",
        "ase-tribes-vengeance-demo",
        "ase-unreal-2-xmp",
        "ase-unreal-2-xmp-demo",
        "ase-tactical-ops",
        "ut99",
        "unreal",
        "deusex",
        "rune",
        "wot",
        "mobileforces",
        "ut2004",
        "ut2003",
        "ase-unreal-tournament-2003-demo",
        "ase-unreal-tournament-2004-demo",
        "swat4",
        "tribesv",
    ];
    for game in openase::catalog::all_profiles() {
        let offset = if expected.contains(&game.id.as_str()) {
            1
        } else if matches!(
            game.id.as_str(),
            "mohaa"
                | "mohaas"
                | "mohaab"
                | "ase-medal-of-honor-pacific-assault"
                | "ase-medal-of-honor-pacific-assault-demo"
        ) {
            97
        } else if game.id == "ase-unreal-tournament-2004-old" {
            10
        } else {
            0
        };
        assert_eq!(game.game_port_query_offset, offset, "{}", game.id);
    }
}
