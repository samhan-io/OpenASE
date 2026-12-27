//! Keep manual client launches separate from directory listings and UDP servers.
use openase::{
    catalog::{Multiplayer, Protocol, all_profiles, game},
    launch::{join_args, launch_multiplayer},
    model::Server,
    settings::GameSettings,
};
use std::io::ErrorKind;

#[test]
fn configured_pc_clients_require_an_executable() {
    for (id, mode) in [
        ("marvlegpcam", Multiplayer::Retired),
        ("baseballmogul2010", Multiplayer::InGame),
        ("dawnofmagic2", Multiplayer::Retired),
        ("lionheart", Multiplayer::Lan),
        ("mcjava", Multiplayer::InGame),
        ("mcbedrock", Multiplayer::InGame),
        ("poriginpcjp", Multiplayer::InGame),
        ("scrabble", Multiplayer::InGame),
        ("actofwarhtd", Multiplayer::Lan),
        ("aoe2demo", Multiplayer::InGame),
        ("vietnamsod", Multiplayer::InGame),
        ("saturdayns", Multiplayer::Lan),
        ("axisallies", Multiplayer::Lan),
        ("betonsoldier", Multiplayer::Lan),
        ("leadfoot", Multiplayer::Lan),
        ("rscovertops", Multiplayer::Lan),
        ("warmonger", Multiplayer::Lan),
        ("sbk09pcam", Multiplayer::InGame),
        ("fifaman10", Multiplayer::Retired),
        ("dh2005", Multiplayer::Lan),
        ("risk2", Multiplayer::Lan),
        ("fallenearth", Multiplayer::InGame),
        ("gorese", Multiplayer::InGame),
        ("thawpc", Multiplayer::InGame),
        ("thps4pc", Multiplayer::InGame),
        ("asterixobelix96", Multiplayer::Local),
        ("asterixmaxi", Multiplayer::Local),
        ("gp4", Multiplayer::Lan),
        ("monopolytycoon", Multiplayer::Lan),
        ("robotarena", Multiplayer::Lan),
        ("robotarena2", Multiplayer::Lan),
        ("testdrive2002", Multiplayer::Local),
        ("vrally99", Multiplayer::Local),
    ] {
        let entry = game(id).unwrap();
        assert_eq!(entry.multiplayer, Some(mode));
        assert_eq!(entry.steam_appid, None);
        assert_eq!(
            launch_multiplayer(entry, &GameSettings::default())
                .unwrap_err()
                .kind(),
            ErrorKind::NotFound
        );
    }
}

#[test]
fn multiplayer_editions_do_not_invent_servers_or_connection_flags() {
    let manual: Vec<_> = all_profiles()
        .iter()
        .filter(|g| g.multiplayer.is_some())
        .collect();
    assert_eq!(manual.len(), 475);
    // Store products and their playable multiplayer clients can have different IDs.
    for (id, app) in [
        ("codbo2", 202990),
        ("moh2010", 47830),
        ("codwarzone", 1938090),
        ("s-blackopsmultipla", 42710),
        ("bioshock2mp", 8850),
        ("cc3kwcdam", 24810),
    ] {
        assert_eq!(game(id).unwrap().steam_appid, Some(app));
    }
    assert_eq!(
        game("universalcombatsem").unwrap().multiplayer,
        Some(Multiplayer::InGame)
    );
    // The Platinum bundle supplies artwork only for the original edition.
    assert_eq!(game("spellforce").unwrap().steam_appid, None);
    for entry in manual {
        assert!(!entry.supports_queries() && !entry.allows_direct_join());
        assert!(entry.masters.is_empty() && entry.join.is_empty());
        assert_eq!(entry.default_port, 0);
    }
    for id in [
        "aoe",
        "aom",
        "carmageddon",
        "nfsu2",
        "nfs6",
        "facesofwar",
        "flatout2pc",
        "kohan",
        "bsmidwaypc",
        "outrun06",
        "srow2pc",
        "sniperelpc",
        "spellforce",
        "starcraft",
    ] {
        assert_eq!(game(id).unwrap().multiplayer, Some(Multiplayer::Lan));
    }
    for id in ["nfsu", "crysis3", "farcry3", "motogp08d2d", "juicedpc"] {
        assert_eq!(game(id).unwrap().multiplayer, Some(Multiplayer::Retired));
    }
    assert_eq!(game("farcry5").unwrap().steam_appid, Some(552520));
    assert_ne!(
        game("rfguerrilla").unwrap().id,
        game("rfgrlaonliveam").unwrap().id
    );
    assert_eq!(
        launch_multiplayer(game("nfsu").unwrap(), &GameSettings::default())
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
    assert_eq!(
        launch_multiplayer(game("redfaction").unwrap(), &GameSettings::default())
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    // A configured executable always takes precedence over opening Steam.
    let temp = tempfile::tempdir().unwrap();
    let settings = GameSettings {
        program_location: temp.path().join("not-installed.exe").display().to_string(),
        ..Default::default()
    };
    assert_eq!(
        launch_multiplayer(game("farcry5").unwrap(), &settings)
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
}

#[test]
fn publisher_editions_preserve_launch_ids_and_local_modes() {
    let mut apps = std::collections::HashSet::new();
    for game in all_profiles().iter().filter(|g| g.multiplayer.is_some()) {
        if let Some(app) = game.steam_appid {
            assert!(apps.insert(app), "duplicate launch ID for {}", game.name);
        }
    }
    for (app, mode) in [
        (1172470, Multiplayer::InGame),
        (1551360, Multiplayer::InGame),
        (310790, Multiplayer::Local),
        (254760, Multiplayer::Lan),
        (24960, Multiplayer::Retired),
        (594650, Multiplayer::InGame),
        (1151340, Multiplayer::InGame),
        (2221490, Multiplayer::InGame),
        (389900, Multiplayer::Local),
        (359630, Multiplayer::Lan),
        (410990, Multiplayer::Lan),
        (2315690, Multiplayer::Local),
        (7770, Multiplayer::Lan),
        (204100, Multiplayer::InGame),
        (12830, Multiplayer::Lan),
        (21000, Multiplayer::Local),
    ] {
        let entry = game(&format!("steam{app}")).unwrap();
        assert_eq!(entry.steam_appid, Some(app));
        assert_eq!(entry.multiplayer, Some(mode));
    }
}

#[test]
fn community_lobbies_and_red_faction_have_distinct_launch_paths() {
    for id in ["crysis", "crysiswars", "nfsworld", "farcry2"] {
        let entry = game(id).unwrap();
        assert_eq!(entry.protocol, Protocol::Community);
        assert!(entry.join.is_empty());
        assert_eq!(entry.masters.len(), 1);
    }
    let rf = game("redfaction").unwrap();
    assert_eq!(rf.protocol, Protocol::Redfaction);
    let s = Server::new("redfaction", "192.0.2.1", 7756);
    assert_eq!(
        join_args(rf, &GameSettings::default(), &s, ""),
        ["-url", "rf://192.0.2.1:7756"]
    );
}
