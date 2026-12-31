use openase::catalog::game;
use openase::launch::join_args;
use openase::model::Server;
use openase::settings::GameSettings;

#[test]
fn lobby_and_lan_games_join_on_the_playable_port() {
    let settings = GameSettings {
        player_name: "Test Player".into(),
        ..Default::default()
    };
    for (id, args) in [
        ("ase-soldat", vec!["-join", "192.0.2.1", "23073", "test pw"]),
        (
            "ase-chaser",
            vec!["-connect", "192.0.2.1:3000", "-name", "Test Player"],
        ),
        (
            "ase-chaser-demo",
            vec!["-connect", "192.0.2.1:3000", "-name", "Test Player"],
        ),
        (
            "ase-chrome",
            vec![
                "client",
                "192.0.2.1:2177",
                "nick",
                "Test Player",
                "pass",
                "test pw",
            ],
        ),
        (
            "ase-scorched3d",
            vec![
                "-connect",
                "192.0.2.1:27270",
                "-nooptions",
                "-name",
                "Test Player",
            ],
        ),
        (
            "ase-painkiller",
            vec![
                "+connect",
                "192.0.2.1:3455",
                "+name",
                "Test Player",
                "+password",
                "test pw",
            ],
        ),
    ] {
        let g = game(id).unwrap();
        let server = Server::new(id, "192.0.2.1", g.default_port);
        assert_eq!(join_args(g, &settings, &server, "test pw"), args, "{id}");
    }
}

#[test]
fn swat4_travel_url_precedes_extra_flags() {
    // https://induktio.net/wiki/Command_line_parameters
    let settings = GameSettings {
        player_name: "Player".into(),
        extra_args: "-log -windowed".into(),
        ..GameSettings::default()
    };
    let mut server = Server::new("swat4", "192.0.2.1", 10481);
    server.join_port = 10480;
    assert_eq!(
        join_args(game("swat4").unwrap(), &settings, &server, "secret"),
        [
            "192.0.2.1:10480?Name=Player?Password=secret",
            "-log",
            "-windowed"
        ]
    );
}

#[test]
fn xmp_uses_a_single_travel_url_before_client_switches() {
    for id in ["ase-unreal-2-xmp", "ase-unreal-2-xmp-demo"] {
        let game = game(id).unwrap();
        let mut server = Server::new(id, "127.0.0.1", game.default_port);
        assert_eq!(server.port, 7778);
        server.join_port = 7777;
        let settings = GameSettings {
            player_name: "OAXmp".into(),
            extra_args: "-windowed".into(),
            ..Default::default()
        };
        assert_eq!(
            join_args(game, &settings, &server, "secret"),
            ["127.0.0.1:7777?Name=OAXmp?Password=secret", "-windowed"]
        );
        assert_eq!(
            join_args(game, &GameSettings::default(), &server, ""),
            ["127.0.0.1:7777"]
        );
    }
}

#[test]
fn qfusion_keeps_custom_ports_and_optional_launch_arguments() {
    let game = game("ase-qfusion").unwrap();
    let server = Server::new(&game.id, "127.0.0.1", 27911);
    let settings = GameSettings {
        player_name: "Player One".into(),
        config_file: "duel.cfg".into(),
        ..Default::default()
    };
    assert_eq!(
        join_args(game, &settings, &server, "two words"),
        [
            "+connect",
            "127.0.0.1:27911",
            "+exec",
            "duel.cfg",
            "+name",
            "Player One",
            "+password",
            "two words"
        ]
    );
    assert_eq!(
        join_args(game, &GameSettings::default(), &server, ""),
        ["+connect", "127.0.0.1:27911"]
    );
}

#[test]
fn mta_lets_the_game_prompt_for_passwords_that_break_its_startup_uri() {
    let game = game("mta").unwrap();
    let settings = GameSettings {
        extra_args: "-window".into(),
        ..GameSettings::default()
    };
    let mut server = Server::new("mta", "192.0.2.1", 22126);
    server.join_port = 22003;

    for password in ["two words", "tab\there", "embedded\"quote"] {
        assert_eq!(
            join_args(game, &settings, &server, password),
            ["-window", "mtasa://192.0.2.1:22003"]
        );
    }
}

#[test]
fn mta_keeps_supported_passwords_verbatim_in_the_startup_uri() {
    let game = game("mta").unwrap();
    let server = Server::new("mta", "192.0.2.1", 22003);
    let settings = GameSettings::default();

    assert_eq!(
        join_args(game, &settings, &server, "literal:@%20"),
        ["mtasa://:literal:@%20@192.0.2.1:22003"]
    );
}

#[test]
fn mta_never_sends_a_truncated_password() {
    let mta = game("mta").unwrap();
    let server = Server::new("mta", "192.0.2.1", 22003);
    let args = |password: &str| join_args(mta, &GameSettings::default(), &server, password);
    let limit = "x".repeat(63);
    assert_eq!(args(&limit), [format!("mtasa://:{limit}@192.0.2.1:22003")]);
    for too_long in ["x".repeat(64), "é".repeat(32)] {
        assert_eq!(args(&too_long), ["mtasa://192.0.2.1:22003"]);
    }
}

#[test]
fn documented_startup_options_use_the_game_port() {
    // See the client command-line references in ROADMAP.md. Use a distinct
    // query port and a multi-word value to catch accidental argument splits.
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    for (id, expected) in [
        (
            "sstfe",
            &[
                "+connect",
                "192.0.2.1:25600",
                "+quickjoin",
                "+password",
                "two words",
            ][..],
        ),
        (
            "sstse",
            &[
                "+connect",
                "192.0.2.1:25600",
                "+quickjoin",
                "+password",
                "two words",
            ],
        ),
        (
            "halo",
            &["-connect", "192.0.2.1:25600", "-password", "two words"],
        ),
        (
            "haloce",
            &["-connect", "192.0.2.1:25600", "-password", "two words"],
        ),
        (
            "ase-neverwinter-nights",
            &["+connect", "192.0.2.1:25600", "+password", "two words"],
        ),
        (
            "nwnee",
            &["+connect", "192.0.2.1:25600", "+password", "two words"],
        ),
        (
            "ase-kiss-psycho-circus",
            &[
                "+connect",
                "192.0.2.1:25600",
                "+name",
                "Player One",
                "+password",
                "two words",
            ],
        ),
        (
            "ase-codename-outbreak",
            &["+connect", "192.0.2.1:25600", "+name", "Player One"],
        ),
        ("ase-codename-eagle", &["+connect", "192.0.2.1:25600"]),
        (
            "ase-il-2-sturmovik-forgotten-battles",
            &["192.0.2.1:25600", "-name", "Player One"],
        ),
    ] {
        let mut server = Server::new(id, "192.0.2.1", 25601);
        server.join_port = 25600;
        let game = game(id).unwrap();
        assert_eq!(
            join_args(game, &settings, &server, "two words"),
            expected,
            "{id}"
        );
        let open = join_args(game, &GameSettings::default(), &server, "");
        assert!(
            !open
                .iter()
                .any(|arg| matches!(arg.as_str(), "+password" | "-password" | "-name"))
        );
    }
}

#[test]
fn il2_sends_the_endpoint_before_switches() {
    for id in ["ase-il-2-sturmovik", "ase-il-2-sturmovik-forgotten-battles"] {
        let il2 = game(id).unwrap();
        let settings = GameSettings {
            player_name: "Pilot".into(),
            extra_args: "-window".into(),
            ..GameSettings::default()
        };
        let server = Server::new(&il2.id, "192.0.2.1", 21000);
        assert_eq!(
            join_args(il2, &settings, &server, ""),
            ["192.0.2.1:21000", "-name", "Pilot", "-window"]
        );
    }
}
