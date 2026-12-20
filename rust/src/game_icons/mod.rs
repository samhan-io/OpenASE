//! Game artwork is resolved on a worker thread. Executables are only read as resources.
//! Local resolution works offline. Network sources require separate opt-ins.
mod download;
/// Compatibility name for callers using Steam artwork only.
pub use download::ArtworkDownloader as SteamArtwork;
pub use download::{ArtworkDownloader, artwork_app, project_url};
mod pe;
mod sources;

use image::{ImageFormat, ImageReader, Limits, RgbaImage, imageops};
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

const SIDE: u32 = 64;
const MAX_INPUT: u64 = 16 * 1024 * 1024;

fn decode(bytes: &[u8]) -> Option<RgbaImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    if !matches!(
        reader.format()?,
        ImageFormat::Png | ImageFormat::Ico | ImageFormat::Jpeg
    ) {
        return None;
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    Some(reader.decode().ok()?.into_rgba8())
}

/// Modern macOS bundles store PNG renditions in length-prefixed ICNS chunks.
/// Prefer the 64px rendition. Ignore unknown or legacy payload formats.
fn icns(bytes: &[u8]) -> Option<RgbaImage> {
    fn length(header: &[u8]) -> Option<usize> {
        Some(u32::from_be_bytes(header.get(4..8)?.try_into().ok()?) as usize)
    }
    let mut rest = bytes.get(8..length(bytes)?)?;
    let mut variants = Vec::new();
    for _ in 0..128 {
        if rest.is_empty() {
            break;
        }
        let size = length(rest)?;
        let data = rest.get(8..size)?;
        if data.starts_with(b"\x89PNG\r\n\x1a\n") && data.len() >= 24 {
            let width = u32::from_be_bytes(data[16..20].try_into().ok()?);
            variants.push((width.abs_diff(SIDE), data));
        }
        rest = rest.get(size..)?;
    }
    variants.sort_by_key(|v| v.0);
    variants
        .into_iter()
        .take(6)
        .find_map(|(_, data)| decode(data))
}

fn read_icon(path: &Path) -> Option<RgbaImage> {
    if path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    {
        return pe::extract(path);
    }
    let file = fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > MAX_INPUT {
        return None;
    }
    let mut bytes = vec![];
    file.take(MAX_INPUT + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_INPUT {
        return None;
    }
    if bytes.starts_with(b"icns") {
        icns(&bytes)
    } else {
        decode(&bytes)
    }
}

fn square(icon: RgbaImage) -> Option<RgbaImage> {
    let (w, h) = icon.dimensions();
    if w == 0 || h == 0 || !icon.pixels().any(|p| p[3] != 0) {
        return None;
    }
    let longest = w.max(h);
    let scale = |v: u32| ((v * SIDE + longest / 2) / longest).max(1);
    let resized = imageops::resize(&icon, scale(w), scale(h), imageops::FilterType::Lanczos3);
    let mut canvas = RgbaImage::new(SIDE, SIDE);
    imageops::overlay(
        &mut canvas,
        &resized,
        ((SIDE - resized.width()) / 2).into(),
        ((SIDE - resized.height()) / 2).into(),
    );
    Some(canvas)
}

// One bounded cache entry per game. Fingerprint every available candidate so
// replacing an executable or adding a higher-priority source invalidates it.
fn resolve(paths: &[PathBuf], cache: &Path) -> Option<RgbaImage> {
    let mut key = DefaultHasher::new();
    let mut files = vec![];
    for path in paths {
        if let Ok(meta) = path.metadata()
            && meta.is_file()
        {
            path.hash(&mut key);
            meta.len().hash(&mut key);
            meta.modified().ok().hash(&mut key);
            files.push(path);
        }
    }
    if files.is_empty() {
        return None;
    }
    let fingerprint = key.finish().to_le_bytes();
    let size = (SIDE * SIDE * 4) as usize;
    if let Ok(file) = fs::File::open(cache) {
        let mut bytes = Vec::new();
        if file.take((size + 9) as u64).read_to_end(&mut bytes).is_ok()
            && bytes.len() == size + 8
            && bytes.starts_with(&fingerprint)
        {
            return RgbaImage::from_raw(SIDE, SIDE, bytes.split_off(8));
        }
    }
    let icon = files
        .into_iter()
        .find_map(|path| read_icon(path).and_then(square))?;
    if let Some(dir) = cache.parent()
        && fs::create_dir_all(dir).is_ok()
    {
        let mut bytes = fingerprint.to_vec();
        bytes.extend_from_slice(icon.as_raw());
        let _ = fs::write(cache, bytes);
    }
    Some(icon)
}

/// Resolve configured executable, Steam library artwork, then custom image.
/// Callers keep the short-name badge while loading or if no artwork is usable.
pub fn load(game: &crate::catalog::Game, program: &str, custom: &str) -> Option<RgbaImage> {
    let mut candidates = Vec::new();
    let mut engine = None;
    if !program.trim().is_empty() {
        let exe = Path::new(program.trim().trim_matches('"'));
        if exe
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
        {
            // Shared Valve launchers have the same artwork across multiple games.
            if exe.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                n.eq_ignore_ascii_case("hl.exe") || n.eq_ignore_ascii_case("hl2.exe")
            }) && !game.base_mod.is_empty()
            {
                if let Some(dir) = exe.parent() {
                    candidates.push(dir.join(&game.base_mod).join("resource/game.ico"));
                }
                engine = Some(exe.to_owned());
            } else {
                candidates.push(exe.to_owned());
            }
        }
        candidates.extend(sources::installed_icons(exe));
    }
    if let Some(id) = artwork_app(game) {
        candidates.extend(sources::steam_icons(id));
    }
    candidates.extend(engine);
    if !custom.trim().is_empty() {
        candidates.push(PathBuf::from(custom.trim().trim_matches('"')));
    }
    let cache = crate::settings::config_dir()
        .join("cache")
        .join("game-icons-v1")
        .join(format!("{:016x}.rgba", {
            let mut h = DefaultHasher::new();
            game.id.hash(&mut h);
            h.finish()
        }));
    resolve(&candidates, &cache)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn sample() -> RgbaImage {
        RgbaImage::from_pixel(32, 16, Rgba([80, 100, 150, 255]))
    }

    #[test]
    fn cache_tracks_priority_replacement_removal_and_corruption() {
        let root = tempfile::tempdir().unwrap();
        let cache = root.path().join("cache/test");
        let primary = root.path().join("game.png");
        let fallback = root.path().join("custom.ico");
        let paths = [primary.clone(), fallback.clone()];
        assert!(resolve(&paths, &cache).is_none());
        fs::write(&primary, b"not a png").unwrap();
        sample().save(&fallback).unwrap();
        let first = resolve(&paths, &cache).unwrap();
        assert_eq!(first.dimensions(), (64, 64));
        assert_eq!(first.get_pixel(0, 0)[3], 0);
        assert_eq!(*first.get_pixel(32, 32), Rgba([80, 100, 150, 255]));
        let bytes = fs::read(&cache).unwrap();
        assert_eq!(bytes.len(), 8 + 64 * 64 * 4);
        assert_eq!(resolve(&paths, &cache).unwrap(), first);
        fs::write(&cache, b"incomplete").unwrap();
        assert_eq!(resolve(&paths, &cache).unwrap(), first);
        assert_eq!(fs::read(&cache).unwrap(), bytes);
        RgbaImage::from_pixel(20, 20, Rgba([10, 190, 40, 255]))
            .save(&primary)
            .unwrap();
        assert_eq!(
            *resolve(&paths, &cache).unwrap().get_pixel(32, 32),
            Rgba([10, 190, 40, 255])
        );
        fs::remove_file(primary).unwrap();
        assert_eq!(resolve(&paths, &cache).unwrap(), first);
        fs::remove_file(fallback).unwrap();
        assert!(resolve(&paths, &cache).is_none());
    }

    #[test]
    fn transparent_and_oversize_inputs_fall_through_to_jpeg_even_without_a_cache() {
        let root = tempfile::tempdir().unwrap();
        let paths = ["blank.png", "oversize.png", "good.jpg"].map(|p| root.path().join(p));
        RgbaImage::new(8, 8).save(&paths[0]).unwrap();
        fs::File::create(&paths[1])
            .unwrap()
            .set_len(MAX_INPUT + 1)
            .unwrap();
        image::DynamicImage::ImageRgba8(sample())
            .into_rgb8()
            .save(&paths[2])
            .unwrap();
        let output = resolve(&paths, &paths[2].join("unwritable")).unwrap();
        assert_eq!(output.get_pixel(32, 32)[3], 255);
    }

    #[test]
    fn mac_icon_chunk_lengths_are_checked() {
        let mut png = Cursor::new(Vec::new());
        sample().write_to(&mut png, ImageFormat::Png).unwrap();
        let bytes = png.into_inner();
        let mut file = b"icns".to_vec();
        file.extend((bytes.len() as u32 + 16).to_be_bytes());
        file.extend(b"icp6");
        file.extend((bytes.len() as u32 + 8).to_be_bytes());
        file.extend(bytes);
        assert_eq!(icns(&file).unwrap(), sample());
        assert!(icns(&file[..file.len() - 1]).is_none());
        file[12..16].fill(0);
        assert!(icns(&file).is_none());
    }
}
