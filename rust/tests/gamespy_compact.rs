//! Compact GameSpy list and sparse-player regression tests.
use openase::gamespy::{
    is_other_w3d_game, master_list_compact, parse_compact_master_list, parse_kv, server_from_status,
};
use openase::{catalog, launch, settings::GameSettings};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

#[test]
fn compact_entries_are_query_ports_and_must_be_complete() {
    let data = b"\x33\x59\x07\x4d\x62\xd4\x33\x59\x07\x4d\x62\xd4\\final\\";
    assert_eq!(
        parse_compact_master_list(data).unwrap(),
        ["51.89.7.77:25300"]
    );
    assert!(parse_compact_master_list(&data[..data.len() - 1]).is_err());
    assert!(parse_compact_master_list(b"x\\final\\").is_err());
    assert!(parse_compact_master_list(b"\\final\\").unwrap().is_empty());
}

#[test]
fn compact_master_round_trip() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let worker = std::thread::spawn(move || {
        let (mut client, _) = listener.accept().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        client.write_all(b"\\basic\\\\secure\\IGNORE").unwrap();
        let mut buf = [0; 1024];
        let count = client.read(&mut buf).unwrap();
        assert!(
            String::from_utf8_lossy(&buf[..count])
                .contains("\\list\\cmp\\gamename\\ccrenegade\\final\\")
        );
        client
            .write_all(b"\x33\x59\x07\x4d\x62\xd4\\final\\")
            .unwrap();
    });
    let result = master_list_compact(
        &addr.to_string(),
        "ccrenegade",
        "abcdef",
        Duration::from_secs(2),
    )
    .unwrap();
    worker.join().unwrap();
    assert_eq!(result, ["51.89.7.77:25300"]);
}

#[test]
fn medal_of_honor_distinguishes_an_omitted_password_flag_from_an_open_server() {
    for id in ["mohaa", "mohaas", "mohaab", "renegade"] {
        let status = |flag: &str| {
            server_from_status(
                id,
                "127.0.0.1",
                12300,
                parse_kv(&format!("\\hostname\\Test{flag}\\final\\")),
            )
        };
        assert_eq!(status("").password_unknown(), id != "renegade");
        assert_eq!(
            status("").password_status(),
            if id == "renegade" { "false" } else { "unknown" }
        );
        for flag in ["0", "false", "1", "true"] {
            let server = status(&format!("\\password\\{flag}"));
            assert!(!server.password_unknown());
            assert_eq!(server.password_status(), server.password.to_string());
            assert_eq!(server.password, matches!(flag, "1" | "true"));
        }
    }
}

#[test]
fn status_supports_sparse_player_ids_and_numeric_password() {
    let pairs = parse_kv(
        "\\hostname\\Test\\hostport\\18700\\password\\1\\player_1\\One\\score_1\\4\\player_3\\Three\\ping_3\\50\\final\\",
    );
    let server = server_from_status("renegade", "51.89.7.77", 25300, pairs);
    assert!(server.password);
    assert_eq!(server.join_port, 18700);
    assert_eq!(
        server
            .players
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["One", "Three"]
    );
    assert_eq!(server.players[0].score, 4);
    assert_eq!(server.players[1].ping, Some(50));
}

#[test]
fn renegade_uses_the_advertised_game_port_and_excludes_other_w3d_games() {
    let game = catalog::game("renegade").unwrap();
    let mut server = server_from_status(
        &game.id,
        "192.0.2.1",
        25300,
        parse_kv("\\hostname\\Renegade\\hostport\\18700\\final\\"),
    );
    assert!(!is_other_w3d_game(&server));
    let settings = GameSettings {
        player_name: "Test Pilot".into(),
        ..GameSettings::default()
    };
    assert_eq!(
        launch::join_args(game, &settings, &server, "server password"),
        [
            "+multi",
            "+connect",
            "192.0.2.1:18700",
            "+netplayername",
            "Test Pilot",
            "+password",
            "server password"
        ]
    );
    server.rules.insert("w3dhubgame".into(), "apb".into());
    assert!(is_other_w3d_game(&server));
    server.rules.insert("w3dhubgame".into(), "ren".into());
    assert!(!is_other_w3d_game(&server));
}

#[test]
fn renegade_join_requires_a_status_reply_with_the_game_port() {
    let game = catalog::game("renegade").unwrap();
    let server = openase::model::Server::new(&game.id, "192.0.2.1", 25300);
    let error = launch::join(game, &GameSettings::default(), &server, "").unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Other);
}
