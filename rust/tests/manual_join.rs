//! Argument boundaries for clients without a verified server query protocol.
use openase::{
    catalog::{game, games},
    launch::{direct_target, join_args},
    settings::GameSettings,
};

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
        games().iter().filter(|g| g.direct_join_only()).count(),
        cases.len()
    );
    for &(id, expected) in cases {
        let g = game(id).unwrap();
        assert!(g.direct_join_only());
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
