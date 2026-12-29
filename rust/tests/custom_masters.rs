//! Profile and loopback tests for per-game master server lists.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, UdpSocket};
use std::time::Duration;

use openase::catalog::{Master, game, games};
use openase::masters::{add, configured_game, endpoints};
use openase::query::{QueryOptions, fetch_all_masters, fetch_more, has_paged_master, query_server};
use openase::settings::{GameSettings, Settings};

#[test]
fn profiles_preserve_default_custom_and_empty_lists_per_game() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profile.json");
    std::fs::write(&path, r#"{"games":{"q2":{"player_name":"Ranger"}}}"#).unwrap();
    let mut profile = Settings::import_from(&path).unwrap();
    let q2 = game("q2").unwrap();
    let cod = game("cod").unwrap();
    let ut2004 = game("ut2004").unwrap();

    let q2_settings = profile.games.get_mut("q2").unwrap();
    assert_eq!(q2_settings.master_servers, None);
    assert_eq!(configured_game(q2, q2_settings).masters, q2.masters);

    // Saving after removing the last master must keep the list disabled.
    q2_settings.master_servers = Some(Vec::new());
    let cod_settings = profile.games.entry("cod".into()).or_default();
    add(cod, cod_settings, "127.0.0.1:20510").unwrap();
    let custom_cod = endpoints(cod, cod_settings);
    assert!(custom_cod.iter().any(|entry| entry == "127.0.0.1:20510"));
    profile.export_to(&path).unwrap();

    let mut restored = Settings::import_from(&path).unwrap();
    let mut q2_settings = restored.game("q2");
    assert_eq!(q2_settings.player_name, "Ranger");
    assert_eq!(q2_settings.master_servers, Some(Vec::new()));
    assert!(endpoints(q2, &q2_settings).is_empty());
    assert!(configured_game(q2, &q2_settings).masters.is_empty());
    assert_eq!(endpoints(cod, &restored.game("cod")), custom_cod);
    assert_eq!(
        configured_game(ut2004, &restored.game("ut2004")).masters,
        ut2004.masters
    );

    q2_settings.master_servers = None;
    restored.games.insert("q2".into(), q2_settings);
    restored.export_to(&path).unwrap();
    let reset = Settings::import_from(&path).unwrap();
    assert_eq!(configured_game(q2, &reset.game("q2")).masters, q2.masters);
    assert_eq!(endpoints(cod, &reset.game("cod")), custom_cod);
}

#[test]
fn invalid_and_duplicate_inputs_leave_the_list_intact() {
    let q2 = game("q2").unwrap();
    let mut settings = GameSettings::default();
    let before = settings.clone();
    for input in [
        "",
        "127.0.0.1:0",
        "127.0.0.1:65536",
        "127.0.0.1:invalid",
        "300.0.0.1:27900",
        "/server-list.txt",
        "lists/quake2.txt",
        "//127.0.0.1/quake2.txt",
        "file:///server-list.txt",
        "https://",
        "http://300.0.0.1/servers.txt",
        "http://player:password@127.0.0.1/servers.txt",
        "http://127.0.0.1/servers.txt#fragment",
    ] {
        assert!(add(q2, &mut settings, input).is_err(), "accepted {input:?}");
        assert_eq!(settings, before);
    }

    let shipped = endpoints(q2, &settings);
    assert!(add(q2, &mut settings, &shipped[0]).is_err());
    add(q2, &mut settings, "127.0.0.1:27900").unwrap();
    let after_add = endpoints(q2, &settings);
    assert!(add(q2, &mut settings, "127.0.0.1:27900").is_err());
    assert_eq!(endpoints(q2, &settings), after_add);

    add(q2, &mut settings, "Quake2.EXAMPLE:27900").unwrap();
    assert!(add(q2, &mut settings, "quake2.example:27900").is_err());
    add(q2, &mut settings, "http://Quake2.EXAMPLE/list").unwrap();
    assert!(add(q2, &mut settings, "http://quake2.example/list").is_err());

    // Imported profiles go through the same endpoint validation as edits.
    settings.master_servers = Some(vec![
        "/server-list.txt".into(),
        "http://player:password@127.0.0.1/servers.txt".into(),
        "http://127.0.0.1/servers.txt#fragment".into(),
        "300.0.0.1:27900".into(),
        "127.0.0.1:27900".into(),
    ]);
    assert_eq!(endpoints(q2, &settings), ["127.0.0.1:27900"]);
    assert_eq!(configured_game(q2, &settings).masters.len(), 1);
}

#[test]
fn endpoint_limit_applies_to_edits_and_imported_overrides() {
    let q2 = game("q2").unwrap();
    let candidates: Vec<_> = (27900..27933)
        .map(|port| format!("127.0.0.1:{port}"))
        .collect();
    let mut settings = GameSettings {
        master_servers: Some(Vec::new()),
        ..GameSettings::default()
    };
    for candidate in &candidates[..32] {
        add(q2, &mut settings, candidate).unwrap();
    }
    assert!(add(q2, &mut settings, &candidates[32]).is_err());
    assert_eq!(endpoints(q2, &settings), candidates[..32]);

    settings.master_servers = Some(candidates.clone());
    assert_eq!(endpoints(q2, &settings), candidates[..32]);
    assert_eq!(configured_game(q2, &settings).masters.len(), 32);
}

#[test]
fn overridden_defaults_keep_all_catalog_requests() {
    for game in games().iter().filter(|game| game.supports_queries()) {
        let defaults = GameSettings::default();
        let settings = GameSettings {
            master_servers: Some(endpoints(game, &defaults)),
            ..defaults
        };
        assert_eq!(
            configured_game(game, &settings).masters,
            game.masters,
            "{}",
            game.id
        );
    }
}

#[test]
fn a_shared_cod_endpoint_keeps_both_query_variants() {
    let cod = game("cod").unwrap();
    let mut settings = GameSettings {
        player_name: "Player".into(),
        extra_args: "+set r_fullscreen 0".into(),
        ..GameSettings::default()
    };
    let shipped = endpoints(cod, &settings);
    assert_eq!(shipped.len(), 1);
    add(cod, &mut settings, "127.0.0.1:20510").unwrap();

    let configured = configured_game(cod, &settings);
    let queries_at = |endpoint: &str| {
        let mut queries: Vec<_> = configured
            .masters
            .iter()
            .filter_map(|master| match master {
                Master::Quake3 { address, query } if address == endpoint => Some(query.as_str()),
                _ => None,
            })
            .collect();
        queries.sort_unstable();
        queries
    };
    for endpoint in [shipped[0].as_str(), "127.0.0.1:20510"] {
        assert_eq!(
            queries_at(endpoint),
            ["getservers 5 full empty", "getservers 6 full empty"]
        );
    }
    assert_eq!(configured.protocol, cod.protocol);
    assert_eq!(configured.join, cod.join);
    assert_eq!(settings.player_name, "Player");
    assert_eq!(settings.extra_args, "+set r_fullscreen 0");
}

#[test]
fn http_urls_follow_the_game_master_format() {
    let ut2004 = game("ut2004").unwrap();
    let q2 = game("q2").unwrap();
    let url = "http://127.0.0.1:8000/lists";
    let mut settings = GameSettings {
        master_servers: Some(Vec::new()),
        ..GameSettings::default()
    };
    let with_query = format!("{url}?r=5");
    assert!(add(ut2004, &mut settings, &with_query).is_err());
    settings.master_servers = Some(vec![with_query]);
    assert!(!has_paged_master(&configured_game(ut2004, &settings)));
    add(ut2004, &mut settings, url).unwrap();
    assert!(add(ut2004, &mut settings, &format!("{url}/")).is_err());
    let configured = configured_game(ut2004, &settings);
    assert!(has_paged_master(&configured));
    assert_eq!(
        configured.masters,
        [Master::Networks333 {
            gamename: "ut2004".into(),
            api: format!("{url}/"),
        }]
    );

    settings.master_servers = Some(vec!["127.0.0.1:28902".into()]);
    assert!(!has_paged_master(&configured_game(ut2004, &settings)));

    settings.master_servers = Some(Vec::new());
    add(q2, &mut settings, url).unwrap();
    assert_eq!(
        configured_game(q2, &settings).masters,
        [Master::HttpList { url: url.into() }]
    );
}

#[test]
fn quake2_scan_merges_custom_udp_replies_and_keeps_master_errors() {
    let q2 = game("q2").unwrap();
    let replies: [&[u8]; 3] = [
        b"\xff\xff\xff\xffservers \x7f\x00\x00\x01\x6d\x06",
        b"\xff\xff\xff\xffservers \x7f\x00\x00\x01\x6d\x06\x7f\x00\x00\x01\x6d\x07",
        b"invalid master reply",
    ];
    let sockets = replies.map(|_| UdpSocket::bind("127.0.0.1:0").unwrap());
    let addresses = sockets
        .each_ref()
        .map(|socket| socket.local_addr().unwrap().to_string());
    let mut settings = GameSettings {
        master_servers: Some(Vec::new()),
        ..GameSettings::default()
    };
    for address in &addresses {
        add(q2, &mut settings, address).unwrap();
    }
    let configured = configured_game(q2, &settings);
    assert_eq!(configured.masters.len(), addresses.len());
    for master in &configured.masters {
        assert!(
            addresses.contains(&master.label()),
            "unexpected master: {master:?}"
        );
    }

    let timeout = Duration::from_secs(2);
    let scan = std::thread::scope(|scope| {
        for (socket, reply) in sockets.into_iter().zip(replies) {
            socket.set_read_timeout(Some(timeout)).unwrap();
            scope.spawn(move || {
                let mut packet = [0; 128];
                let (size, from) = socket.recv_from(&mut packet).unwrap();
                assert_eq!(&packet[..size], b"query\n");
                socket.send_to(reply, from).unwrap();
            });
        }
        fetch_all_masters(&configured, timeout, "", 100)
    });

    let mut servers: Vec<_> = scan
        .servers
        .iter()
        .map(|server| server.address.as_str())
        .collect();
    servers.sort_unstable();
    assert_eq!(servers, ["127.0.0.1:27910", "127.0.0.1:27911"]);
    assert_eq!(scan.errors.len(), 1);
    assert!(scan.errors[0].starts_with(&addresses[2]));
}

fn local_directory(
    bodies: &'static [&'static str],
) -> (String, std::thread::JoinHandle<Vec<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let mut requests = Vec::new();
        for body in bodies {
            let (mut connection, _) = listener.accept().unwrap();
            connection
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let request: Vec<_> = BufReader::new(&connection)
                .lines()
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .collect();
            write!(
                connection,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            requests.push(request);
        }
        requests
    });
    (url, server)
}

#[test]
fn community_text_lists_keep_the_path_and_query() {
    for id in [
        "ase-battlezone-ii",
        "ase-blood-2",
        "ase-qfusion",
        "ase-kiss-psycho-circus",
        "ase-il-2-sturmovik",
        "ase-neverwinter-nights",
        "ase-operation-flashpoint",
    ] {
        let original = game(id).unwrap();
        let mut settings = GameSettings {
            master_servers: Some(vec![]),
            ..Default::default()
        };
        let list = "https://example.org/worlds.TXT?rev=1";
        add(original, &mut settings, list).unwrap();
        assert!(
            matches!(configured_game(original,&settings).masters.as_slice(), [Master::HttpList {url}] if url == list),
            "{id}"
        );
        if has_paged_master(original) {
            assert!(
                add(
                    original,
                    &mut settings,
                    "https://example.org/api?file=x.txt"
                )
                .is_err()
            );
        }
    }
}

#[test]
fn classic_nwn_combines_empty_api_with_community_list() {
    let original = game("ase-neverwinter-nights").unwrap();
    let mut settings = GameSettings {
        master_servers: Some(vec![]),
        ..Default::default()
    };
    let (api, first) = local_directory(&[r#"[[],{"total":0}]"#]);
    let (text, second) = local_directory(&[include_str!("../../docs/servers/nwn.txt")]);
    add(original, &mut settings, &api).unwrap();
    add(original, &mut settings, &format!("{text}/nwn.txt")).unwrap();
    let configured = configured_game(original, &settings);
    let result = fetch_all_masters(&configured, Duration::from_secs(2), "", 100);
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert!(
        result
            .servers
            .iter()
            .any(|s| s.address == "victoriannordock.com:5121")
    );
    assert!(first.join().unwrap()[0][0].starts_with("GET /nwn?"));
    assert!(second.join().unwrap()[0][0].starts_with("GET /nwn.txt "));
}

#[test]
fn blood2_merges_directory_results_and_distinguishes_empty_from_html() {
    let mut game = game("ase-blood-2").unwrap().clone();
    let (api, first) = local_directory(&[r#"[[],{"total":0}]"#]);
    let (text, second) = local_directory(&[
        "\u{feff}# 192.0.2.9:28054\r\n  ; 192.0.2.8:28054\n// 192.0.2.7:28054\n192.0.2.3:28054 # old 192.0.2.6:28054\r\n192.0.2.3:28054\r\n",
        "",
        "<html>Directory moved to 192.0.2.4:28054</html>",
    ]);
    let [
        Master::Networks333 { api: base, .. },
        Master::HttpList { url },
    ] = game.masters.as_mut_slice()
    else {
        panic!("missing Blood II directories");
    };
    *base = format!("{api}/");
    *url = format!("{text}/blood2.txt");
    let scan = || fetch_all_masters(&game, Duration::from_secs(1), "", 100);
    let result = scan();
    assert!(result.errors.is_empty());
    assert_eq!(result.paged_total, Some(0));
    assert_eq!(result.servers.len(), 1);
    assert_eq!(result.servers[0].address, "192.0.2.3:28054");
    let empty = scan();
    assert!(empty.errors.is_empty() && empty.servers.is_empty());
    let bad = scan();
    assert!(bad.servers.is_empty());
    assert_eq!(bad.errors.len(), 1);
    assert!(bad.errors[0].contains("received markup"));
    assert!(first.join().unwrap()[0][0].starts_with("GET /blood2?"));
    assert_eq!(second.join().unwrap().len(), 3);
}

#[test]
fn xmp_custom_xml_uses_query_ports_and_keeps_plain_lists() {
    let game = game("ase-unreal-2-xmp").unwrap();
    let (base, server) = local_directory(&[
        r#"<servers xmlns:s="http://ms.aybab2u.com/xmlns/server"><s:server><s:ip>192.0.2.3</s:ip><s:port>7737</s:port><s:queryport>7738</s:queryport></s:server></servers>"#,
    ]);
    let mut profile = GameSettings {
        master_servers: Some(Vec::new()),
        ..Default::default()
    };
    add(
        game,
        &mut profile,
        &format!("{base}/serverlist.xml?view=full"),
    )
    .unwrap();
    let configured = configured_game(game, &profile);
    assert!(matches!(
        configured.masters.as_slice(),
        [Master::Xmp { .. }]
    ));
    let scan = fetch_all_masters(&configured, Duration::from_secs(2), "", 100);
    assert!(scan.errors.is_empty(), "{:?}", scan.errors);
    assert_eq!(scan.servers[0].address, "192.0.2.3:7738");
    assert_eq!(server.join().unwrap().len(), 1);
    add(game, &mut profile, &format!("{base}/servers.txt")).unwrap();
    assert!(matches!(
        configured_game(game, &profile).masters[1],
        Master::HttpList { .. }
    ));
}

#[test]
fn custom_http_list_never_receives_the_steam_key() {
    let cs16 = game("cs16").unwrap();
    let (base, server) = local_directory(&["127.0.0.1:27015\n"]);
    let url = format!("{base}/servers.txt");
    let mut settings = GameSettings {
        master_servers: Some(Vec::new()),
        ..GameSettings::default()
    };
    add(cs16, &mut settings, &url).unwrap();
    let configured = configured_game(cs16, &settings);
    assert_eq!(configured.masters, [Master::HttpList { url }]);

    let fake_key = "not-a-real-steam-key";
    let scan = fetch_all_masters(&configured, Duration::from_secs(1), fake_key, 100);
    assert!(scan.errors.is_empty(), "{:?}", scan.errors);
    assert_eq!(scan.servers.len(), 1);
    assert_eq!(scan.servers[0].address, "127.0.0.1:27015");
    let requests = server.join().unwrap();
    let request = &requests[0];
    assert_eq!(request[0], "GET /servers.txt HTTP/1.1");
    assert!(request.iter().all(|line| !line.contains(fake_key)));
}

#[test]
fn custom_mirrors_use_the_same_game_and_page_without_doubling_the_total() {
    const PAGES: &[&str] = &[
        r#"[[{"ip":"127.0.0.1","queryport":7778}],{"total":101}]"#,
        r#"[[{"ip":"127.0.0.1","queryport":7788}],{"total":101}]"#,
    ];
    let (first, first_requests) = local_directory(PAGES);
    let (second, second_requests) = local_directory(PAGES);
    let settings = GameSettings {
        master_servers: Some(vec![first, second]),
        ..GameSettings::default()
    };
    let game = configured_game(game("ut99").unwrap(), &settings);
    let timeout = Duration::from_secs(1);
    let start = fetch_all_masters(&game, timeout, "", 100);
    assert!(start.errors.is_empty(), "{:?}", start.errors);
    assert_eq!(start.servers.len(), 1);
    assert_eq!(start.paged_total, Some(101));
    let more = fetch_more(&game, 2, timeout).unwrap();
    assert_eq!(more.servers.len(), 1);
    assert_eq!(more.servers[0].address, "127.0.0.1:7788");
    assert_eq!(more.total, 101);
    for server in [first_requests, second_requests] {
        let requests = server.join().unwrap();
        assert!(requests[0][0].starts_with("GET /ut?r=100&p=1&"));
        assert!(requests[1][0].starts_with("GET /ut?r=100&p=2&"));
    }
}

#[test]
fn row_refresh_uses_the_selected_army_directories() {
    let (empty, _) = local_directory(&[r#"{"servers":[]}"#]);
    let (active, _) = local_directory(&[
        r#"{"servers":[{"nativeAddress":"play.aao285.gg:1728","publicPort":1728,"status":"online","name":"Local test"}]}"#,
    ]);
    let settings = GameSettings {
        master_servers: Some(vec![empty, active]),
        ..GameSettings::default()
    };
    let game = configured_game(game("ase-america-s-army").unwrap(), &settings);
    let server = query_server(&game, "play.aao285.gg", 1728, &QueryOptions::default());
    assert_eq!(server.name, "Local test");
    assert!(server.listed);
}
