//! Locate game-specific icon files in Steam's cache and installed game folders.

use std::path::{Path, PathBuf};

const IMAGE_EXTENSIONS: [&str; 4] = ["png", "ico", "jpg", "jpeg"];

pub(super) fn steam_icons(appid: u32) -> Vec<PathBuf> {
    steam_roots()
        .into_iter()
        .flat_map(|root| steam_cache_icons(&root.join("appcache/librarycache"), appid))
        .collect()
}

#[cfg(windows)]
fn steam_roots() -> Vec<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let registry = [
        (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (HKEY_LOCAL_MACHINE, r"Software\Valve\Steam", "InstallPath"),
        (
            HKEY_LOCAL_MACHINE,
            r"Software\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
    ];
    let mut roots = Vec::new();
    for (hkey, key, value) in registry {
        if let Ok(path) = RegKey::predef(hkey)
            .open_subkey(key)
            .and_then(|key| key.get_value::<String, _>(value))
        {
            roots.push(PathBuf::from(path));
        }
    }
    for variable in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(path) = std::env::var_os(variable) {
            roots.push(PathBuf::from(path).join("Steam"));
        }
    }
    existing_roots(roots)
}

#[cfg(not(windows))]
fn steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        for path in [
            "Library/Application Support/Steam",
            ".steam/steam",
            ".local/share/Steam",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        ] {
            roots.push(home.join(path));
        }
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        if path.is_absolute() {
            roots.push(path.join("Steam"));
        }
    }
    existing_roots(roots)
}

fn existing_roots(roots: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = std::collections::HashSet::new();
    roots
        .into_iter()
        .filter_map(|root| root.canonicalize().ok())
        .filter(|root| root.is_dir() && seen.insert(root.clone()))
        .collect()
}

fn steam_cache_icons(cache: &Path, appid: u32) -> Vec<PathBuf> {
    // Recent Steam clients use a hashed filename directly in the app directory.
    // Covers, logos and other library images use named files or subdirectories.
    let mut icons: Vec<_> = std::fs::read_dir(cache.join(appid.to_string()))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| is_steam_icon(path) && path.is_file())
        .collect();
    icons.sort();

    // Older clients use a named icon in the cache root.
    let legacy = cache.join(format!("{appid}_icon.jpg"));
    if legacy.is_file() {
        icons.push(legacy);
    }
    icons
}

fn is_steam_icon(path: &Path) -> bool {
    // Steam also caches the same unbranded placeholder for unrelated apps.
    const PLACEHOLDER: &str = "bd2b709a08caf7286f73c51d3b3937667f7aa053";
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
        return false;
    };
    stem.len() == 40
        && stem.bytes().all(|byte| byte.is_ascii_hexdigit())
        && !stem.eq_ignore_ascii_case(PLACEHOLDER)
        && has_extension(path, &IMAGE_EXTENSIONS)
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| extensions.iter().any(|name| ext.eq_ignore_ascii_case(name)))
}

pub(super) fn installed_icons(exe: &Path) -> Vec<PathBuf> {
    let mut icons = Vec::new();
    #[cfg(target_os = "macos")]
    icons.extend(bundle_icon(exe));

    // Match icon sidecars named after the executable, including native game
    // binaries with suffixes such as .x86_64.
    if let Some(name) = exe.file_name() {
        for extension in IMAGE_EXTENSIONS {
            let mut filename = name.to_os_string();
            filename.push(format!(".{extension}"));
            let appended = exe.with_file_name(filename);
            let replaced = exe.with_extension(extension);
            if appended.is_file() {
                icons.push(appended.clone());
            }
            if replaced != appended && replaced != exe && replaced.is_file() {
                icons.push(replaced);
            }
        }
    }
    icons
}

#[cfg(target_os = "macos")]
fn bundle_icon(exe: &Path) -> Option<PathBuf> {
    let bundle = exe.ancestors().find(|path| has_extension(path, &["app"]))?;
    let contents = bundle.join("Contents");
    if exe != bundle && !exe.starts_with(contents.join("MacOS")) {
        return None;
    }

    // PlistBuddy reads XML and binary property lists without loading the app.
    let plist = contents.join("Info.plist");
    for key in ["CFBundleIconFile", "CFBundleIconName"] {
        let output = std::process::Command::new("/usr/libexec/PlistBuddy")
            .args(["-c", &format!("Print :{key}")])
            .arg(&plist)
            .output()
            .ok()?;
        if output.status.success()
            && let Ok(name) = std::str::from_utf8(&output.stdout)
            && let Some(icon) = bundle_resource(&contents, name.trim_end_matches(['\r', '\n']))
        {
            return Some(icon);
        }
    }
    None
}

#[cfg(any(target_os = "macos", test))]
fn bundle_resource(contents: &Path, name: &str) -> Option<PathBuf> {
    let name = Path::new(name);
    let file = name.file_name()?;
    if file != name.as_os_str() {
        return None;
    }
    let mut path = contents.join("Resources").join(file);
    if !has_extension(&path, &["icns", "png", "ico", "jpg", "jpeg"]) {
        path.as_mut_os_string().push(".icns");
    }
    path.is_file().then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(root: &Path, name: &str) -> PathBuf {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, []).unwrap();
        path
    }

    #[test]
    fn selects_only_the_requested_steam_apps_icons_in_both_cache_layouts() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path();
        let icon = touch(cache, "10/6b0312cda02f5f777efa2f3318c307ff9acafbb5.jpg");
        let legacy = touch(cache, "10_icon.jpg");
        touch(cache, "10/header.jpg");
        touch(cache, "10/logo.png");
        touch(cache, "10/bd2b709a08caf7286f73c51d3b3937667f7aa053.jpg");
        touch(
            cache,
            "10/assets/4444444444444444444444444444444444444444.jpg",
        );
        touch(cache, "101/8888888888888888888888888888888888888888.jpg");
        touch(cache, "101_icon.jpg");

        assert_eq!(steam_cache_icons(cache, 10), [icon, legacy]);
        assert!(steam_cache_icons(cache, 1).is_empty());
    }

    #[test]
    fn selects_icon_sidecars_for_the_executable() {
        let dir = tempfile::tempdir().unwrap();
        let exe = touch(dir.path(), "Game.x86_64");
        let specific = touch(dir.path(), "Game.x86_64.png");
        let shared = touch(dir.path(), "Game.png");
        touch(dir.path(), "Other.png");
        touch(dir.path(), "icon.png");

        assert_eq!(installed_icons(&exe), [specific, shared]);
    }

    #[test]
    fn resolves_only_the_declared_macos_bundle_resource() {
        let dir = tempfile::tempdir().unwrap();
        let icon = touch(dir.path(), "Resources/Custom.game.icns");
        touch(dir.path(), "Resources/Generic.icns");
        assert_eq!(
            bundle_resource(dir.path(), "Custom.game"),
            Some(icon.clone())
        );
        assert_eq!(bundle_resource(dir.path(), "Custom.game.icns"), Some(icon));
        assert!(bundle_resource(dir.path(), "Missing").is_none());
        assert!(bundle_resource(dir.path(), "../Generic.icns").is_none());
    }
}
