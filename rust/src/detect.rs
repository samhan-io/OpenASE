//! Finding installed games: Windows registry first, then a disk search
//! (ASE's "Auto-Search").

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::catalog::Game;

/// Return the first executable found through the game's registry entries.
pub fn detect_from_registry(game: &Game) -> Option<PathBuf> {
    game.registry.iter().find_map(|entry| {
        let value = registry_value(&entry.key, &entry.value)?;
        registered_executable(&value, &entry.exe)
    })
}

fn registered_executable(value: &str, relative_exe: &str) -> Option<PathBuf> {
    let path = PathBuf::from(value.trim().trim_matches('"'));
    if path.as_os_str().is_empty() {
        return None;
    }
    let candidate = if relative_exe.is_empty() {
        path
    } else {
        path.join(relative_exe)
    };
    candidate.is_file().then_some(candidate)
}

#[cfg(windows)]
fn registry_value(key: &str, value: &str) -> Option<String> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let (root_name, subkey) = key.split_once('\\')?;
    let root = match root_name {
        "HKEY_LOCAL_MACHINE" => RegKey::predef(HKEY_LOCAL_MACHINE),
        "HKEY_CURRENT_USER" => RegKey::predef(HKEY_CURRENT_USER),
        _ => return None,
    };
    // 32-bit games on 64-bit Windows register under WOW6432Node.
    let wow = subkey
        .strip_prefix("SOFTWARE\\")
        .or_else(|| subkey.strip_prefix("Software\\"))
        .map(|rest| format!("SOFTWARE\\WOW6432Node\\{rest}"));
    std::iter::once(subkey.to_string())
        .chain(wow)
        .find_map(|path| {
            root.open_subkey(path)
                .ok()?
                .get_value::<String, _>(value)
                .ok()
        })
}

#[cfg(not(windows))]
fn registry_value(_key: &str, _value: &str) -> Option<String> {
    None
}

/// Folders searched by Auto-Search, most likely first.
pub fn search_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .collect();
    if cfg!(windows) {
        for letter in b'C'..=b'Z' {
            let drive = PathBuf::from(format!("{}:\\", letter as char));
            if drive.is_dir() {
                roots.push(drive);
            }
        }
    } else {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        if let Some(home) = &home {
            // Steam libraries first: that is where most games live.
            for steam in [
                ".steam/steam/steamapps/common",
                ".local/share/Steam/steamapps/common",
                ".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common",
                "Library/Application Support/Steam/steamapps/common",
            ] {
                let dir = home.join(steam);
                if dir.is_dir() {
                    roots.push(dir);
                }
            }
        }
        for system in ["/Applications", "/usr/games", "/usr/local/games", "/opt"] {
            let dir = PathBuf::from(system);
            if dir.is_dir() {
                roots.push(dir);
            }
        }
        if let Some(home) = home {
            roots.push(home);
        }
    }
    let mut seen = std::collections::HashSet::new();
    roots.retain(|root| seen.insert(root.to_string_lossy().to_lowercase()));
    roots
}

/// These editions share an executable name with retail. Only a dedicated
/// registry entry or a manual selection identifies the right installation.
pub fn disk_search_names(game: &Game) -> &[String] {
    if matches!(
        game.id.as_str(),
        "ase-battlefield-1942-secret-weapons-demo"
            | "ase-battlefield-2-demo"
            | "ase-no-one-lives-forever-2-demo"
            | "ase-serious-sam-the-second-encounter-demo"
            | crate::quake3::ET_MAP_TEST
            | "ase-unreal-tournament-2004-old"
            | "ase-battlefield-vietnam-ase-sdk-test"
    ) {
        &[]
    } else {
        &game.exe_names
    }
}

/// Search `roots` for any of `exe_names`, reporting each folder visited.
/// Stops early when `cancel` is set. Returns every match found.
pub fn search(
    roots: &[PathBuf],
    exe_names: &[String],
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(&Path),
    found: &mut dyn FnMut(&Path),
) {
    if exe_names.is_empty() {
        return;
    }
    let mut visited = std::collections::HashSet::new();
    for root in roots {
        walk(root, exe_names, cancel, progress, found, &mut visited);
    }
}

fn walk(
    dir: &Path,
    exe_names: &[String],
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(&Path),
    found: &mut dyn FnMut(&Path),
    visited: &mut std::collections::HashSet<String>,
) {
    if cancel.load(Ordering::Relaxed) || !visited.insert(dir.to_string_lossy().to_lowercase()) {
        return;
    }
    let skip = dir
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .is_some_and(|name| {
            matches!(
                name.as_str(),
                "windows"
                    | "$recycle.bin"
                    | "system volume information"
                    | "winsxs"
                    | ".cache"
                    | ".git"
                    | "node_modules"
                    | ".trash"
                    | "proc"
            )
        });
    if skip {
        return;
    }
    progress(dir);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            subdirs.push(entry.path());
        } else if file_type.is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            if exe_names.iter().any(|exe| names_match(&name, exe)) {
                found(&entry.path());
            }
        }
    }
    for subdir in subdirs {
        walk(&subdir, exe_names, cancel, progress, found, visited);
    }
}

fn names_match(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

#[cfg(test)]
mod tests {
    use super::{disk_search_names, registered_executable};
    use crate::catalog::game;

    #[test]
    fn battlefield_demo_search_does_not_offer_retail_by_filename() {
        let demo = game("ase-battlefield-1942-secret-weapons-demo").unwrap();
        assert!(disk_search_names(demo).is_empty());
        assert!(!demo.registry.is_empty());
        for id in ["bf1942", "ase-battlefield-1942-demo"] {
            assert!(!disk_search_names(game(id).unwrap()).is_empty());
        }
    }

    #[test]
    fn resolves_install_folder_and_quoted_executable() {
        let folder = tempfile::tempdir().unwrap();
        let game_dir = folder.path().join("Game Folder");
        std::fs::create_dir(&game_dir).unwrap();
        let exe = game_dir.join("Game.exe");
        std::fs::File::create(&exe).unwrap();
        let quoted_exe = format!(" \"{}\" ", exe.display());

        assert_eq!(registered_executable(&quoted_exe, ""), Some(exe.clone()));
        assert_eq!(
            registered_executable(game_dir.to_str().unwrap(), "Game.exe"),
            Some(exe)
        );
        assert_eq!(registered_executable(game_dir.to_str().unwrap(), ""), None);
        assert_eq!(registered_executable("\"\"", "Game.exe"), None);
    }
}
