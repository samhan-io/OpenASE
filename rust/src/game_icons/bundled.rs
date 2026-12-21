//! Offline catalog artwork. Image bytes stay in the executable's read-only data.
use std::{collections::BTreeMap, sync::LazyLock};
include!(concat!(env!("OUT_DIR"), "/icons.rs"));

static ALIASES: LazyLock<BTreeMap<String, u32>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("aliases.json")).expect("Steam artwork aliases")
});

/// Demos, retail editions and non-Steam clients can share the title's artwork.
/// Keep this mapping independent of Steam launch IDs and server filters.
pub fn artwork_app(game: &crate::catalog::Game) -> Option<u32> {
    game.steam_appid.or_else(|| ALIASES.get(&game.id).copied())
}

/// Raw image bytes for the offline fallback, shared across catalog variants.
pub fn bundled(game: &crate::catalog::Game) -> Option<&'static [u8]> {
    artwork_app(game)
        .and_then(steam)
        .or_else(|| project(&game.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_images_decode_offline() {
        let sources: BTreeMap<String, String> =
            serde_json::from_str(include_str!("projects.json")).unwrap();
        for (id, url) in sources {
            assert!(url.starts_with("https://"));
            assert!(crate::catalog::game(&id).is_some(), "{id}");
        }
        let mut count = 0;
        for g in crate::catalog::games() {
            if artwork_app(g).is_some() {
                assert!(project(&g.id).is_none());
            } else if project(&g.id).is_none() {
                continue;
            }
            let icon = bundled(g)
                .and_then(super::super::decode)
                .and_then(super::super::square)
                .unwrap_or_else(|| panic!("missing or invalid icon for {}", g.id));
            assert_eq!(icon.dimensions(), (64, 64));
            assert!(icon.pixels().any(|p| p[3] != 0), "{}", g.id);
            count += 1;
        }
        assert_eq!(count, 340);
        assert!(project("unknown").is_none());
    }
    #[test]
    fn artwork_aliases_do_not_enable_steam_launch() {
        for (id, app) in ALIASES.iter() {
            let game = crate::catalog::game(id).expect("unknown artwork alias");
            assert!(
                game.steam_appid.is_none(),
                "redundant artwork alias for {id}"
            );
            assert_eq!(artwork_app(game), Some(*app));
        }
        for (id, app) in [
            ("ase-half-life", 70),
            ("ase-unreal-tournament-2004-demo", 13230),
            ("aquanox", 39630),
            ("ase-battlezone-ii", 624970),
            ("ase-neverwinter-nights", 704450),
        ] {
            assert_eq!(artwork_app(crate::catalog::game(id).unwrap()), Some(app));
        }
    }
}
