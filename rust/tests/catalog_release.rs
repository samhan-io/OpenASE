//! Release-wide checks for active profiles and their offline assets.
use openase::{catalog, game_icons, launch::join_args, model::Server, settings::GameSettings};
use std::collections::HashSet;

#[test]
fn active_profiles_have_unique_ids_and_decodable_bundled_artwork() {
    let games = catalog::games();
    assert_eq!(games.len(), 207);
    let mut ids = HashSet::new();
    for game in games {
        assert!(ids.insert(&game.id), "duplicate profile: {}", game.id);
        assert!(!game.name.trim().is_empty(), "{}", game.id);
        let bytes =
            game_icons::bundled(game).unwrap_or_else(|| panic!("missing icon: {}", game.id));
        let icon = image::load_from_memory(bytes)
            .unwrap_or_else(|e| panic!("invalid icon {}: {e}", game.id));
        assert!(icon.width() > 0 && icon.height() > 0, "{}", game.id);
        assert!(
            icon.to_rgba8().pixels().any(|pixel| pixel[3] != 0),
            "transparent icon: {}",
            game.id
        );
    }
}

#[test]
fn configured_join_templates_expand_to_the_requested_destination() {
    let settings = GameSettings {
        player_name: "Test Player".into(),
        config_file: "test.cfg".into(),
        ..Default::default()
    };
    for game in catalog::games().iter().filter(|game| !game.join.is_empty()) {
        let server = Server::new(&game.id, "192.0.2.42", 23456);
        let args = join_args(game, &settings, &server, "secret");
        assert!(
            args.iter().all(|arg| !arg.contains(['{', '}'])),
            "unexpanded placeholder for {}: {args:?}",
            game.id
        );
        if game.join.contains("{address}") || game.join.contains("{ip}") {
            assert!(
                args.iter().any(|arg| arg.contains("192.0.2.42")),
                "missing destination for {}: {args:?}",
                game.id
            );
        }
        if game.join.contains("{address}") || game.join.contains("{port}") {
            assert!(
                args.iter().any(|arg| arg.contains("23456")),
                "missing port for {}: {args:?}",
                game.id
            );
        }
    }
}
