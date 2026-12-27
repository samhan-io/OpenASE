//! Argument boundaries for clients that support launching without a server response.
use openase::{
    catalog::{game, games},
    launch::{direct_target, join_args},
    settings::GameSettings,
};

#[test]
fn direct_history_keeps_game_addresses_separate_from_query_ports() {
    use openase::settings::{RECENT_LIMIT, Settings};
    let mut settings: Settings = serde_json::from_str("{}").unwrap();
    let rogue = game("ase-rogue-spear").unwrap();
    let war = game("ase-real-war").unwrap();
    for port in 1..=RECENT_LIMIT + 1 {
        let target = direct_target(rogue, &format!("192.0.2.1:{port}")).unwrap();
        settings.remember_direct(rogue, &target);
    }
    let target = direct_target(rogue, "192.0.2.1:2").unwrap();
    settings.remember_direct(rogue, &target);
    settings.remember_direct(war, &direct_target(war, "192.0.2.2").unwrap());
    let restored: Settings =
        serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
    let entries = &restored.recent_addresses[&rogue.id];
    assert_eq!(entries.len(), RECENT_LIMIT);
    assert_eq!(entries[0], "192.0.2.1:2");
    assert!(!entries.iter().any(|entry| entry == "192.0.2.1:1"));
    assert_eq!(restored.recent_addresses[&war.id], ["192.0.2.2"]);
    assert!(restored.recent.is_empty() && restored.favorites.is_empty());
}

/// Check the OS process boundary and working directory independently of a
/// game installation. The recorder never contacts a server.
#[test]
fn installed_client_receives_arguments_and_starts_in_its_own_directory() {
    use openase::launch::{join, launch_lan, launch_multiplayer};
    use std::{
        env, fs,
        process::Command,
        thread,
        time::{Duration, Instant},
    };

    let installation = tempfile::Builder::new()
        .prefix("Game folder ")
        .tempdir()
        .unwrap();
    let exe = installation
        .path()
        .join(format!("Test client{}", env::consts::EXE_SUFFIX));
    let status = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args(["--edition=2024", "tests/fixtures/record_args.rs", "-o"])
        .arg(&exe)
        .status()
        .unwrap();
    assert!(status.success());

    let file = installation.path().join("args.txt");
    let settings = GameSettings {
        program_location: exe.display().to_string(),
        extra_args: r#"-profile "My profile""#.into(),
        player_name: "Test Player".into(),
        ..Default::default()
    };
    for game in openase::catalog::all_profiles().iter().filter(|g| {
        g.allows_direct_join() || g.manual_lan || g.multiplayer.is_some() || g.id == "ut3pc"
    }) {
        let expected = if game.manual_lan || game.multiplayer.is_some() {
            if game.manual_lan {
                launch_lan(game, &settings).unwrap();
            } else {
                launch_multiplayer(game, &settings).unwrap();
            }
            vec!["-profile".to_owned(), "My profile".to_owned()]
        } else if game.id == "ut3pc" {
            // Only a verified GameSpy hostport belongs in the travel URL.
            let mut target = openase::model::Server::new("ut3pc", "192.0.2.1", 6500);
            assert!(join(game, &settings, &target, "").is_err());
            target.online = true;
            target.join_port = 7792;
            target.rules.insert("hostport".into(), "7792".into());
            join(game, &settings, &target, "not forwarded").unwrap();
            vec![
                "unreal://192.0.2.1:7792".into(),
                "-profile".into(),
                "My profile".into(),
            ]
        } else {
            let address = if game.join_needs_port() {
                "192.0.2.1:2346"
            } else {
                "192.0.2.1"
            };
            let target = direct_target(game, address).unwrap();
            join(game, &settings, &target, "test password").unwrap();
            join_args(game, &settings, &target, "test password")
        };
        let start = Instant::now();
        while !file.exists() {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "no arguments recorded for {}",
                game.id
            );
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            format!("{expected:?}"),
            "{}",
            game.id
        );
        fs::remove_file(&file).unwrap();
    }
}

#[test]
fn direct_launch_uses_the_supplied_game_address_without_a_status_reply() {
    let settings = GameSettings {
        player_name: "Test Player".into(),
        ..Default::default()
    };
    let cases: &[(&str, &[&str])] = &[
        (
            "ase-hidden-dangerous",
            &[
                "net_join",
                "net_address",
                "192.0.2.1",
                "net_port",
                "12345",
                "net_player",
                "Test Player",
            ],
        ),
        (
            "ase-medal-of-honor-demo",
            &[
                "+set",
                "cl_playintro",
                "0",
                "+set",
                "name",
                "Test Player",
                "+password",
                "test password",
                "+connect",
                "192.0.2.1:12345",
            ],
        ),
        ("ase-moto-gp-2", &["-connect", "192.0.2.1"]),
        (
            "ase-razor-unit",
            &[
                "-nointro",
                "-join",
                "192.0.2.1",
                "-port",
                "12345",
                "-password",
                "test password",
            ],
        ),
        (
            "ase-razor-unit-demo",
            &[
                "-nointro",
                "-join",
                "192.0.2.1",
                "-port",
                "12345",
                "-password",
                "test password",
            ],
        ),
        ("ase-real-war", &["-S0", "-N192.0.2.1", "-PTest Player"]),
        (
            "ase-real-war-rogue-states",
            &["-S0", "-N192.0.2.1", "-PTest Player"],
        ),
        ("ase-rogue-spear", &["-client", "192.0.2.1", "12345"]),
        (
            "ase-rogue-spear-urban-ops",
            &["-client", "192.0.2.1", "12345"],
        ),
        (
            "ase-rogue-spear-black-thorn",
            &["-client", "192.0.2.1", "12345"],
        ),
    ];
    assert_eq!(
        games().iter().filter(|g| g.allows_direct_join()).count(),
        cases.len()
    );
    for &(id, expected) in cases {
        let g = game(id).unwrap();
        assert!(g.allows_direct_join());
        let addr = if g.join_needs_port() {
            "192.0.2.1:12345"
        } else {
            "192.0.2.1"
        };
        let server = direct_target(g, addr).unwrap();
        assert!(!server.online);
        assert_eq!(
            join_args(g, &settings, &server, "test password"),
            expected,
            "{id}"
        );
        let args = join_args(g, &GameSettings::default(), &server, "");
        assert!(
            !args
                .iter()
                .any(|arg| arg.contains("password") || arg.is_empty())
        );
    }
}

#[test]
fn manual_addresses_do_not_guess_ports_or_accept_command_arguments() {
    let rogue = game("ase-rogue-spear").unwrap();
    for invalid in [
        "",
        "192.0.2.1",
        "192.0.2.1:0",
        "192.0.2.1:65536",
        "-client:1",
        "0.0.0.0:1",
        "255.255.255.255:1",
        "224.0.0.1:1",
        "127.0.0.1:1 +exec foo",
    ] {
        assert!(direct_target(rogue, invalid).is_err(), "{invalid}");
    }
    for id in ["ase-moto-gp-2", "ase-rise-of-nations", "ase-sdk-test"] {
        assert!(direct_target(game(id).unwrap(), "192.0.2.1:1234").is_err());
    }
}

#[test]
fn rise_of_nations_uses_the_in_game_browser_without_an_endpoint() {
    use openase::launch::launch_lan;
    use std::io::ErrorKind;
    let ron = game("ase-rise-of-nations").unwrap();
    assert!(ron.manual_lan);
    assert!(!ron.allows_direct_join() && !ron.supports_queries());
    assert!(ron.join.is_empty() && ron.masters.is_empty());
    assert_eq!(ron.registry[0].value, "EXE Path");
    assert_eq!(ron.registry[0].exe, "Nations.exe");
    let mut settings = GameSettings::default();
    assert_eq!(
        launch_lan(ron, &settings).unwrap_err().kind(),
        ErrorKind::NotFound
    );
    let temp = tempfile::tempdir().unwrap();
    settings.program_location = temp
        .path()
        .join("Missing Nations.exe")
        .display()
        .to_string();
    assert_eq!(
        launch_lan(ron, &settings).unwrap_err().kind(),
        ErrorKind::NotFound
    );
    assert_eq!(
        launch_lan(game("ase-rogue-spear").unwrap(), &settings)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
}
