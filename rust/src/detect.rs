//! Finding installed games through the Windows registry, Steam and disk search.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::catalog::Game;

mod steam;

/// Local sources for quick detection, reusable across the game catalog.
pub struct InstallLookup {
    steam: steam::Installations,
}

impl InstallLookup {
    pub fn scan() -> Self {
        Self {
            steam: steam::Installations::scan(&steam::libraries()),
        }
    }

    /// Prefer a registered executable, then look inside this game's Steam installations.
    pub fn find(&self, game: &Game) -> Option<PathBuf> {
        detect_from_registry(game)
            .or_else(|| self.steam.find(game.steam_appid?, disk_search_names(game)))
    }
}

/// Return the first executable found through the game's registry entries.
pub fn detect_from_registry(game: &Game) -> Option<PathBuf> {
    game.registry.iter().find_map(|entry| {
        registry_values(&entry.key, &entry.value)
            .into_iter()
            .find_map(|value| registered_executable(&value, &entry.exe))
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
fn registry_values(key: &str, value: &str) -> Vec<String> {
    use winreg::RegKey;
    use winreg::enums::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };

    let Some((root_name, subkey)) = key.split_once('\\') else {
        return Vec::new();
    };
    let root = match root_name {
        "HKEY_LOCAL_MACHINE" => RegKey::predef(HKEY_LOCAL_MACHINE),
        "HKEY_CURRENT_USER" => RegKey::predef(HKEY_CURRENT_USER),
        _ => return Vec::new(),
    };
    // The launcher can reside in a different registry view from OpenASE.
    [
        KEY_READ,
        KEY_READ | KEY_WOW64_32KEY,
        KEY_READ | KEY_WOW64_64KEY,
    ]
    .into_iter()
    .filter_map(|flags| {
        root.open_subkey_with_flags(subkey, flags)
            .ok()?
            .get_value::<String, _>(value)
            .ok()
    })
    .collect()
}

#[cfg(not(windows))]
fn registry_values(_key: &str, _value: &str) -> Vec<String> {
    Vec::new()
}

/// Folders searched by Auto-Search, most likely first.
pub fn search_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = steam::libraries()
        .into_iter()
        .map(|library| library.join("steamapps/common"))
        .filter(|root| root.is_dir())
        .collect();
    roots.extend(
        ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"]
            .iter()
            .filter_map(std::env::var_os)
            .map(PathBuf::from),
    );
    if cfg!(windows) {
        for letter in b'C'..=b'Z' {
            let drive = PathBuf::from(format!("{}:\\", letter as char));
            if drive.is_dir() {
                roots.push(drive);
            }
        }
    } else {
        let home = std::env::var_os("HOME").map(PathBuf::from);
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
    let mut seen = HashSet::new();
    roots.retain(|root| seen.insert(path_identity(root)));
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
    let mut visited = HashSet::new();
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
    visited: &mut HashSet<PathBuf>,
) {
    if cancel.load(Ordering::Relaxed) || !visited.insert(path_identity(dir)) {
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
        if cancel.load(Ordering::Relaxed) {
            return;
        }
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

fn path_identity(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_owned())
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
    use super::{disk_search_names, registered_executable, search};
    use crate::catalog::game;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[cfg(windows)]
    #[test]
    #[ignore = "requires the original Far Cry installed through GOG"]
    fn installed_far_cry_gog_client() {
        let path = super::detect_from_registry(game("ase-far-cry").unwrap()).unwrap();
        assert!(path.ends_with(r"Bin32\FarCry.exe"));
        assert!(path.is_file());
    }

    #[test]
    fn far_cry_2_uses_the_game_client_for_gog_and_disk_search() {
        let fc2 = game("farcry2").unwrap();
        assert_eq!(disk_search_names(fc2), ["farcry2.exe"]);
        let install = &fc2.registry[0];
        assert_eq!(
            install.key,
            r"HKEY_LOCAL_MACHINE\SOFTWARE\GOG.com\Games\1207659042"
        );
        assert_eq!(install.value, "path");
        assert_eq!(install.exe, r"bin\farcry2.exe");
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "requires Far Cry 2 Fortune's Edition installed through GOG"]
    fn installed_far_cry_2_gog() {
        let path = super::detect_from_registry(game("farcry2").unwrap()).unwrap();
        assert!(path.ends_with(r"bin\farcry2.exe"));
        assert!(path.is_file());
    }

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

    #[test]
    fn disk_search_stops_after_a_match_requests_cancellation() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["First.exe", "Second.exe"] {
            std::fs::write(folder.path().join(name), []).unwrap();
        }
        let cancel = AtomicBool::new(false);
        let mut matches = Vec::new();
        search(
            &[folder.path().to_owned()],
            &["First.exe".to_owned(), "Second.exe".to_owned()],
            &cancel,
            &mut |_| {},
            &mut |path| {
                matches.push(path.to_owned());
                cancel.store(true, Ordering::Relaxed);
            },
        );
        assert_eq!(matches.len(), 1);
    }
}
