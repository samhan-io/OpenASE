use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
};

use image::{ImageFormat, ImageReader, Limits, RgbaImage};

/// Read PE32 and PE32+ resources as data, without loading executable code.
pub(super) fn extract(path: &Path) -> Option<RgbaImage> {
    const MAX_FILE: u64 = 256 * 1024 * 1024;
    let file = File::open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > MAX_FILE {
        return None;
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_FILE + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_FILE {
        return None;
    }
    let resources = pelite::PeFile::from_bytes(&bytes).ok()?.resources().ok()?;
    // Prefer the first application icon group. Bound work on malformed files.
    for (_, group) in resources.icons().take(8).flatten() {
        let mut entries: Vec<_> = group.entries().iter().take(64).collect();
        entries.sort_by_key(|e| {
            let size = |n: u8| if n == 0 { 256 } else { u32::from(n) };
            std::cmp::Reverse((size(e.bWidth) * size(e.bHeight), e.wBitCount))
        });
        for entry in entries {
            if let Ok(data) = group.image(entry.nId)
                && let Some(icon) = decode(data, entry.bWidth, entry.bHeight, entry.wBitCount)
            {
                return Some(icon);
            }
        }
    }
    None
}

/// RT_ICON stores a PNG or DIB payload. Rebuild a single-entry ICO so a
/// corrupt variant cannot prevent decoding the remaining sizes.
fn decode(data: &[u8], width: u8, height: u8, depth: u16) -> Option<RgbaImage> {
    if data.len() > 2 * 1024 * 1024 {
        return None;
    }
    let mut ico = vec![0, 0, 1, 0, 1, 0, width, height, 0, 0, 1, 0];
    ico.extend(depth.to_le_bytes());
    ico.extend((data.len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend_from_slice(data);
    let mut reader = ImageReader::with_format(Cursor::new(ico), ImageFormat::Ico);
    let mut limits = Limits::default();
    limits.max_image_width = Some(256);
    limits.max_image_height = Some(256);
    limits.max_alloc = Some(8 * 1024 * 1024);
    reader.limits(limits);
    Some(reader.decode().ok()?.into_rgba8())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_png_preserves_alpha() {
        let source = RgbaImage::from_pixel(16, 16, image::Rgba([1, 2, 3, 128]));
        let mut png = Cursor::new(Vec::new());
        source.write_to(&mut png, ImageFormat::Png).unwrap();
        assert_eq!(decode(png.get_ref(), 16, 16, 32).unwrap(), source);
        assert!(decode(b"invalid", 16, 16, 32).is_none());
    }

    #[test]
    fn rejects_truncated_executable() {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), b"MZ").unwrap();
        assert!(extract(file.path()).is_none());
    }

    #[test]
    #[ignore = "set OPENASE_TEST_GAME_EXE to a local game with an embedded icon"]
    fn installed_game_icon() {
        let path = std::env::var_os("OPENASE_TEST_GAME_EXE").unwrap();
        let icon = extract(Path::new(&path)).unwrap();
        assert!(icon.pixels().any(|pixel| pixel[3] != 0));
        eprintln!("{:?} {:?}", path, icon.dimensions());
    }
}
