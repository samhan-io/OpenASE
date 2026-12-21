//! Toolbar, friend sound and color settings.

use openase::settings::{
    ColorSettings, FriendSound, ServerRef, Settings, TOOLBAR_DEFAULT, ToolbarItem, ToolbarSettings,
};

#[test]
fn defaults_show_every_button_in_order() {
    let toolbar = ToolbarSettings::default();
    assert_eq!(toolbar.visible_ids(), TOOLBAR_DEFAULT);
    let colors = ColorSettings::default();
    assert_eq!(colors.list_bg, [0xff; 3]);
    assert_eq!(colors.selection, [0x31, 0x6a, 0xc5]);
    assert!(colors.quake_colors);
    let settings = Settings::default();
    assert_eq!(settings.colors, colors);
    assert!(settings.friend_sounds.is_empty());
    assert_eq!(settings.friend_sound("Anyone"), FriendSound::Default);
}

#[test]
fn old_settings_files_load_with_defaults() {
    let settings: Settings = serde_json::from_str(
        r#"{"friends":["Bob"],"wizard_done":true,"games":{"qw":{"player_name":"Bob"}}}"#,
    )
    .expect("old file loads");
    assert_eq!(settings.friends, ["Bob"]);
    assert_eq!(settings.game("qw").player_name, "Bob");
    assert!(settings.game("qw").extra_args.is_empty());
    assert!(settings.game("qw").custom_icon.is_empty());
    assert_eq!(settings.toolbar, ToolbarSettings::default());
    assert_eq!(settings.colors, ColorSettings::default());
    assert!(settings.friend_sounds.is_empty());
}

#[test]
fn obsolete_icon_settings_are_ignored() {
    let settings: Settings = serde_json::from_str(r#"{"download_steam_icons":true,"download_project_icons":true,"download_lutris_icons":true}"#).unwrap();
    let value = serde_json::to_value(settings).unwrap();
    for key in [
        "download_steam_icons",
        "download_project_icons",
        "download_lutris_icons",
    ] {
        assert!(value.get(key).is_none());
    }
}

#[test]
fn partial_color_object_keeps_other_defaults() {
    let settings: Settings =
        serde_json::from_str(r#"{"colors":{"selection":[1,2,3]}}"#).expect("loads");
    assert_eq!(settings.colors.selection, [1, 2, 3]);
    assert_eq!(settings.colors.list_bg, ColorSettings::default().list_bg);
    assert!(settings.colors.quake_colors);
}

#[test]
fn round_trip_keeps_every_new_field() {
    let mut settings = Settings::default();
    settings.games.entry("qw".into()).or_default().custom_icon = r"C:\icons\quake.png".into();
    settings.toolbar.items[0].visible = false;
    settings.toolbar.move_item(1, 1);
    settings.colors.list_bg = [10, 20, 30];
    settings.colors.quake_colors = false;
    settings.games.entry("qw".into()).or_default().extra_args =
        r#"-basedir "C:\Quake Files""#.into();
    settings
        .friend_sounds
        .insert("bob".into(), FriendSound::File("C:\\a\\b.wav".into()));
    settings
        .friend_sounds
        .insert("eve".into(), FriendSound::Silent);
    let text = serde_json::to_string_pretty(&settings).unwrap();
    let back: Settings = serde_json::from_str(&text).unwrap();
    assert_eq!(back.toolbar, settings.toolbar);
    assert_eq!(back.colors, settings.colors);
    assert_eq!(back.friend_sounds, settings.friend_sounds);
    assert_eq!(back.game("qw").extra_args, settings.game("qw").extra_args);
    assert_eq!(back.game("qw").custom_icon, settings.game("qw").custom_icon);
    assert!(back.game("q3").extra_args.is_empty());
    assert_eq!(
        back.friend_sound("BOB"),
        FriendSound::File("C:\\a\\b.wav".into())
    );
    assert_eq!(back.friend_sound("eve"), FriendSound::Silent);
}

#[test]
fn toolbar_normalize_drops_unknown_and_restores_missing() {
    let mut toolbar = ToolbarSettings {
        items: vec![
            ToolbarItem {
                id: "options".into(),
                visible: true,
            },
            ToolbarItem {
                id: "bogus".into(),
                visible: true,
            },
            ToolbarItem {
                id: "options".into(),
                visible: false,
            },
            ToolbarItem {
                id: "refresh".into(),
                visible: false,
            },
        ],
    };
    toolbar.normalize();
    assert_eq!(toolbar.items.len(), TOOLBAR_DEFAULT.len());
    assert_eq!(toolbar.items[0].id, "options");
    assert!(toolbar.items[0].visible);
    assert!(
        toolbar
            .items
            .iter()
            .all(|item| TOOLBAR_DEFAULT.contains(&item.id.as_str()))
    );
    assert!(!toolbar.visible_ids().contains(&"refresh"));
}

#[test]
fn toolbar_move_item_stays_in_bounds() {
    let mut toolbar = ToolbarSettings::default();
    toolbar.move_item(0, -1);
    toolbar.move_item(TOOLBAR_DEFAULT.len() - 1, 1);
    assert_eq!(toolbar, ToolbarSettings::default());
    toolbar.move_item(0, 1);
    assert_eq!(toolbar.items[0].id, "stop");
    assert_eq!(toolbar.items[1].id, "refresh");
}

#[test]
fn import_export_normalizes_the_toolbar() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profile.json");
    std::fs::write(
        &path,
        r#"{"toolbar":{"items":[{"id":"find","visible":true}]}}"#,
    )
    .unwrap();
    let settings = Settings::import_from(&path).unwrap();
    assert_eq!(settings.toolbar.items.len(), TOOLBAR_DEFAULT.len());
    assert_eq!(settings.toolbar.items[0].id, "find");
}

#[test]
fn filter_file_import_inherits_rules_and_survives_profile_export() {
    use openase::model::Server;
    use openase::rules::{LegacyImport, import_legacy_filters};

    let text = r#"
QuakeWorld
JoinTemplate: never imported
1 if servertype != "QW" remove

QuakeWorld\Sample group
1 if game ~!= "sample*" remove

QuakeWorld\Sample group\Small servers
1 if maxclients > "4" remove

QuakeWorld\Ambiguous group
1 if game != "first" remove

QuakeWorld\Ambiguous group
2 if game != "second" remove

QuakeWorld\Ambiguous group\Unsupported child
1 if map != "dm1" remove

Unknown game\Unsupported
1 if map != "dm1" remove
"#;
    let mut settings: Settings =
        serde_json::from_str(r#"{"custom_filters":[{"name":"Existing filter","game":"q2"}]}"#)
            .unwrap();
    let report = import_legacy_filters(text, &mut settings.custom_filters);
    assert_eq!(
        report,
        LegacyImport {
            added: 2,
            skipped: 4,
            duplicates: 0
        }
    );
    assert_eq!(settings.custom_filters[0].name, "Existing filter");
    settings.custom_filters[2].name = "Renamed filter".into();
    let report = import_legacy_filters(text, &mut settings.custom_filters);
    assert_eq!(
        report,
        LegacyImport {
            added: 0,
            skipped: 4,
            duplicates: 2
        }
    );

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profile.json");
    settings.export_to(&path).unwrap();
    let imported = Settings::import_from(&path).unwrap();
    assert_eq!(imported.custom_filters, settings.custom_filters);
    let filter = &imported.custom_filters[2];
    let mut server = Server::new("qw", "192.0.2.1", 27500);
    server.online = true;
    server.mod_name = "Sample mod".into();
    assert!(!filter.matches(&server)); // No reported capacity yet.
    server.max_players = Some(4);
    assert!(filter.matches(&server));
    server.mod_name = "different mod".into();
    assert!(!filter.matches(&server));
    server.mod_name = "Sample mod".into();
    server.game = "q2".into();
    assert!(!filter.matches(&server));
}

#[test]
fn replace_server_moves_every_list_and_the_group() {
    let old = ServerRef {
        game: "ut99".into(),
        address: "1.2.3.4:7777".into(),
    };
    let new = ServerRef {
        game: "ut99".into(),
        address: "1.2.3.4:7778".into(),
    };
    let mut settings = Settings::default();
    settings.add_favorite_to(old.clone(), "Favorites3");
    Settings::push_front(&mut settings.recent, old.clone());
    Settings::push_front(&mut settings.recently_added, old.clone());
    // Already present under the new address: no duplicate after the move.
    Settings::push_front(&mut settings.recently_imported, old.clone());
    Settings::push_front(&mut settings.recently_imported, new.clone());

    settings.replace_server(&old, &new);

    assert_eq!(settings.favorites, vec![new.clone()]);
    assert_eq!(settings.favorite_group(&new), "Favorites3");
    assert!(!settings.favorite_groups.contains_key(&old.key()));
    assert_eq!(settings.recent, vec![new.clone()]);
    assert_eq!(settings.recently_added, vec![new.clone()]);
    assert_eq!(settings.recently_imported, vec![new]);
}

#[test]
fn old_settings_have_not_checked_unreal_ports() {
    let settings: Settings = serde_json::from_str("{}").unwrap();
    assert!(!settings.unreal_ports_checked);
}
