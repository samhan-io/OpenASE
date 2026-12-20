//! Independent opt-ins for Steam and other artwork. All URLs are built in.
//! No user-supplied paths, credentials or server addresses are sent.
use super::{RgbaImage, decode, square};
use std::{collections::BTreeMap, fs, path::Path, sync::LazyLock, time::Duration};

static ICONS: LazyLock<BTreeMap<u32, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("steam.json")).expect("Steam icon index"));
static ALIASES: LazyLock<BTreeMap<String, u32>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("aliases.json")).expect("Steam artwork aliases")
});

/// Demos, retail editions and non-Steam clients can share the title's artwork.
/// Keep this mapping independent of Steam launch IDs and server filters.
pub fn artwork_app(game: &crate::catalog::Game) -> Option<u32> {
    game.steam_appid.or_else(|| ALIASES.get(&game.id).copied())
}

static PROJECTS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("projects.json")).expect("project icon index")
});

/// Never derive network destinations from game settings or server replies.
pub fn project_url(id: &str) -> Option<&'static str> {
    PROJECTS.get(id).map(String::as_str)
}

const STEAM_LIMIT: u64 = 64 * 1024;
const PROJECT_LIMIT: u64 = 256 * 1024;

fn project_icon(
    id: &str,
    dir: &Path,
    fetch: impl FnOnce(&str) -> Option<Vec<u8>>,
) -> Option<RgbaImage> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let url = project_url(id)?;
    // A changed source invalidates the cache without using a URL as a path.
    let mut key = DefaultHasher::new();
    url.hash(&mut key);
    let path = dir.join(format!("{:016x}.img", key.finish()));
    cached(&path, || {
        let bytes = fetch(url)?;
        (bytes.len() as u64 <= PROJECT_LIMIT).then_some(bytes)
    })
}

fn artwork(app: u32, dir: &Path, fetch: impl FnOnce(&str) -> Option<Vec<u8>>) -> Option<RgbaImage> {
    let hash = ICONS.get(&app)?;
    let path = dir.join(format!("{app}-{hash}.jpg"));
    let url = format!(
        "https://shared.akamai.steamstatic.com/community_assets/images/apps/{app}/{hash}.jpg"
    );
    cached(&path, || {
        let bytes = fetch(&url)?;
        (bytes.len() as u64 <= STEAM_LIMIT && bytes.starts_with(b"\xff\xd8")).then_some(bytes)
    })
}

fn cached(path: &Path, download: impl FnOnce() -> Option<Vec<u8>>) -> Option<RgbaImage> {
    if let Some(icon) = super::read_icon(path).and_then(square) {
        return Some(icon);
    }
    let bytes = download()?;
    let icon = decode(&bytes).and_then(square)?;
    if fs::create_dir_all(path.parent()?).is_ok() {
        let _ = fs::write(path, bytes);
    }
    Some(icon)
}

/// Use a single HTTP client for the worker's entire batch of missing icons.
pub struct ArtworkDownloader(ureq::Agent);

impl Default for ArtworkDownloader {
    fn default() -> Self {
        Self(
            ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(5)))
                .max_redirects(0)
                .build()
                .into(),
        )
    }
}
impl ArtworkDownloader {
    pub fn load(&self, app: u32) -> Option<RgbaImage> {
        let dir = crate::settings::config_dir().join("cache/steam-icons");
        artwork(app, &dir, |url| self.fetch(url, STEAM_LIMIT))
    }

    pub fn load_project(&self, id: &str) -> Option<RgbaImage> {
        let dir = crate::settings::config_dir().join("cache/project-icons");
        project_icon(id, &dir, |url| self.fetch(url, PROJECT_LIMIT))
    }

    fn fetch(&self, url: &str, limit: u64) -> Option<Vec<u8>> {
        self.0
            .get(url)
            .call()
            .ok()?
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_icons_have_separate_sources_and_cache() {
        for (id, url) in PROJECTS.iter() {
            let game = crate::catalog::game(id).unwrap();
            assert!(artwork_app(game).is_none());
            assert!(url.starts_with("https://"));
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        assert!(project_icon("unknown", path, |_| panic!("unexpected fetch")).is_none());
        assert!(
            project_icon("xonotic", path, |_| Some(vec![
                1;
                PROJECT_LIMIT as usize + 1
            ]))
            .is_none()
        );
        assert!(project_icon("xonotic", path, |_| Some(vec![1])).is_none());
        assert_eq!(fs::read_dir(path).unwrap().count(), 0);
        let mut bytes = std::io::Cursor::new(Vec::new());
        RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]))
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        let icon = project_icon("xonotic", path, |_| Some(bytes.into_inner())).unwrap();
        assert_eq!(
            project_icon("xonotic", path, |_| panic!("cache miss")).unwrap(),
            icon
        );
        assert!(project_icon("urt", path, |_| None).is_none());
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

    #[test]
    fn catalog_has_steam_artwork() {
        for g in crate::catalog::games() {
            if let Some(app) = artwork_app(g) {
                let hash = &ICONS[&app];
                assert_eq!(hash.len(), 40);
                assert!(hash.bytes().all(|b| b.is_ascii_hexdigit()));
            }
        }
    }

    #[test]
    fn invalid_downloads_are_not_cached_and_valid_icons_are_reused() {
        let dir = tempfile::tempdir().unwrap();
        assert!(artwork(440, dir.path(), |_| Some(b"bad".to_vec())).is_none());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        let mut bytes = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut bytes)
            .encode(&[10, 20, 30], 1, 1, image::ExtendedColorType::Rgb8)
            .unwrap();
        let image = artwork(440, dir.path(), |url| {
            assert!(url.starts_with(
                "https://shared.akamai.steamstatic.com/community_assets/images/apps/440/"
            ));
            Some(bytes)
        })
        .unwrap();
        assert_eq!(
            artwork(440, dir.path(), |_| panic!("cache miss")).unwrap(),
            image
        );
        assert!(artwork(0, dir.path(), |_| panic!("unknown app")).is_none());
    }
}
