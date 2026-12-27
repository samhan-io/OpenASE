//! Discover Steam libraries and match catalog App IDs against local manifests.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

use regex::Regex;

use super::{path_identity, registry_values, search};

pub(super) fn libraries() -> Vec<PathBuf> {
    configured_libraries(client_roots())
}

fn configured_libraries(roots: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut libraries = Vec::new();
    for root in roots {
        let configured = fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf"))
            .map(|contents| library_paths(&contents))
            .unwrap_or_default();
        for library in std::iter::once(root).chain(configured) {
            if library.is_absolute()
                && library.join("steamapps").is_dir()
                && seen.insert(path_identity(&library))
            {
                libraries.push(library);
            }
        }
    }
    libraries
}

fn client_roots() -> Vec<PathBuf> {
    if cfg!(windows) {
        registry_values(r"HKEY_CURRENT_USER\Software\Valve\Steam", "SteamPath")
            .into_iter()
            .chain(registry_values(
                r"HKEY_LOCAL_MACHINE\Software\Valve\Steam",
                "InstallPath",
            ))
            .map(PathBuf::from)
            .chain(
                ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"]
                    .into_iter()
                    .filter_map(std::env::var_os)
                    .map(|path| PathBuf::from(path).join("Steam")),
            )
            .collect()
    } else {
        let mut roots = Vec::new();
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            roots.extend(
                [
                    ".steam/steam",
                    ".local/share/Steam",
                    ".var/app/com.valvesoftware.Steam/.local/share/Steam",
                    "Library/Application Support/Steam",
                ]
                .map(|path| home.join(path)),
            );
        }
        if let Some(data) = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
            roots.push(data.join("Steam"));
        }
        roots
    }
}

#[derive(Default)]
pub(super) struct Installations {
    folders: HashMap<u32, Vec<PathBuf>>,
}

impl Installations {
    pub(super) fn scan(libraries: &[PathBuf]) -> Self {
        let mut installations = Self::default();
        for library in libraries {
            let steamapps = library.join("steamapps");
            let Ok(entries) = fs::read_dir(&steamapps) else {
                continue;
            };
            for entry in entries.flatten() {
                let filename = entry.file_name();
                let Some(appid) = filename
                    .to_str()
                    .and_then(|name| name.strip_prefix("appmanifest_"))
                    .and_then(|name| name.strip_suffix(".acf"))
                    .and_then(|id| id.parse().ok())
                else {
                    continue;
                };
                let Ok(contents) = fs::read_to_string(entry.path()) else {
                    continue;
                };
                if let Some(path) = install_dir(&steamapps, appid, &contents) {
                    installations.folders.entry(appid).or_default().push(path);
                }
            }
        }
        installations
    }

    pub(super) fn find(&self, appid: u32, exe_names: &[String]) -> Option<PathBuf> {
        let folders = self.folders.get(&appid)?;
        for folder in folders {
            // Most launches use a top-level executable. Search below it for
            // layouts such as bin/ or Binaries/ when the top-level check fails.
            if let Some(path) = exe_names
                .iter()
                .map(|exe| folder.join(exe))
                .find(|path| path.is_file())
            {
                return Some(path);
            }
            let stop = AtomicBool::new(false);
            let mut executable = None;
            search(
                std::slice::from_ref(folder),
                exe_names,
                &stop,
                &mut |_| {},
                &mut |path| {
                    executable = Some(path.to_owned());
                    stop.store(true, Ordering::Relaxed);
                },
            );
            if executable.is_some() {
                return executable;
            }
        }
        None
    }
}

fn library_paths(contents: &str) -> Vec<PathBuf> {
    let Some(folders) = Vdf::parse(contents).and_then(|root| root.into_entry("libraryfolders"))
    else {
        return Vec::new();
    };
    folders
        .into_entries()
        .into_iter()
        .filter(|(index, _)| index.parse::<u32>().is_ok())
        .filter_map(|(_, entry)| match entry {
            // The older format used pairs such as "1" "D:\\SteamLibrary".
            Vdf::Text(path) => Some(decode(path)),
            Vdf::Object(_) => entry.into_entry("path")?.into_text(),
        })
        .map(PathBuf::from)
        .collect()
}

fn install_dir(steamapps: &Path, appid: u32, contents: &str) -> Option<PathBuf> {
    let mut state = Vdf::parse(contents)?.into_entry("AppState")?.into_entries();
    let manifest_appid = take_entry(&mut state, "appid")?.into_text()?;
    if manifest_appid.parse::<u32>().ok()? != appid {
        return None;
    }
    let name = take_entry(&mut state, "installdir")?.into_text()?;
    // Steam names an immediate child of common, so ignore paths outside it.
    let mut components = Path::new(&name).components();
    if !matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    ) {
        return None;
    }
    let folder = steamapps.join("common").join(name);
    folder.is_dir().then_some(folder)
}

// Steam writes quoted values, braces and optional comments in these files.
// Retaining object boundaries keeps nested app IDs and metadata out of the
// library and manifest fields that have the same names.
enum Vdf<'a> {
    Text(&'a str),
    Object(Vec<(&'a str, Self)>),
}

impl<'a> Vdf<'a> {
    fn parse(contents: &'a str) -> Option<Self> {
        static TOKEN: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r#"(?m)//[^\r\n]*|"(?:\\.|[^"\\])*"|[{}]|\S+"#).unwrap());
        let mut tokens = TOKEN
            .find_iter(contents.trim_start_matches('\u{feff}'))
            .map(|capture| capture.as_str())
            .filter(|token| !token.starts_with("//"));
        Self::parse_object(&mut tokens, 0)
    }

    fn parse_object(tokens: &mut impl Iterator<Item = &'a str>, depth: u8) -> Option<Self> {
        if depth > 16 {
            return None;
        }
        let mut entries = Vec::new();
        while let Some(key) = tokens.next() {
            if key == "}" {
                return (depth > 0).then_some(Self::Object(entries));
            }
            let value = match tokens.next()? {
                "{" => Self::parse_object(tokens, depth + 1)?,
                token => Self::Text(unquote(token)?),
            };
            entries.push((unquote(key)?, value));
        }
        (depth == 0).then_some(Self::Object(entries))
    }

    fn into_entries(self) -> Vec<(&'a str, Self)> {
        match self {
            Self::Object(entries) => entries,
            Self::Text(_) => Vec::new(),
        }
    }

    fn into_entry(self, name: &str) -> Option<Self> {
        take_entry(&mut self.into_entries(), name)
    }

    fn into_text(self) -> Option<String> {
        match self {
            Self::Text(value) => Some(decode(value)),
            Self::Object(_) => None,
        }
    }
}

fn take_entry<'a>(entries: &mut Vec<(&'a str, Vdf<'a>)>, name: &str) -> Option<Vdf<'a>> {
    let index = entries
        .iter()
        .position(|(key, _)| key.eq_ignore_ascii_case(name))?;
    Some(entries.swap_remove(index).1)
}

fn unquote(token: &str) -> Option<&str> {
    token.strip_prefix('"')?.strip_suffix('"')
}

fn decode(value: &str) -> String {
    let mut decoded = String::new();
    let mut chars = value.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\\' && matches!(chars.peek(), Some('\\' | '"')) {
            decoded.push(chars.next().unwrap());
        } else {
            decoded.push(character);
        }
    }
    decoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_current_and_legacy_steam_library_paths() {
        let contents = r#"
            "libraryfolders" {
                "0" {
                    "path" "C:\\Program Files (x86)\\Steam"
                    "apps" { "220" "123456" "path" "ignored" }
                }
                // Legacy entry
                "1" "D:\\SteamLibrary"
                "2" { "path" "/mnt/Steam Library" }
                "metadata" { "path" "ignored" }
            }
        "#;
        assert_eq!(
            library_paths(contents),
            [
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"D:\SteamLibrary"),
                PathBuf::from("/mnt/Steam Library"),
            ],
        );
        assert!(library_paths(r#""libraryfolders" { "0" { "#).is_empty());
    }

    #[test]
    fn finds_only_executables_from_the_matching_installed_app() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let first_apps = first.path().join("steamapps");
        let second_apps = second.path().join("steamapps");
        for path in [
            first_apps.join("common").join("Shared Engine"),
            second_apps
                .join("common")
                .join("Expected Game")
                .join("Binaries"),
            second_apps.join("common").join("Other Game"),
        ] {
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("game.exe"), []).unwrap();
        }
        for (root, filename, app, directory) in [
            (&first_apps, 42, 900, "Shared Engine"),
            (&second_apps, 42, 42, "Expected Game"),
            (&second_apps, 111, 111, "Missing Game"),
            (&second_apps, 222, 222, "../common/Other Game"),
            (&second_apps, 900, 900, "Other Game"),
        ] {
            let manifest =
                format!(r#""AppState" {{ "appid" "{app}" "installdir" "{directory}" }}"#);
            fs::write(root.join(format!("appmanifest_{filename}.acf")), manifest).unwrap();
        }

        let configured_path = second.path().to_str().unwrap().replace('\\', r"\\");
        let config = format!(r#""libraryfolders" {{ "1" {{ "path" "{configured_path}" }} }}"#);
        fs::write(first_apps.join("libraryfolders.vdf"), config).unwrap();
        let libraries = configured_libraries(vec![first.path().to_owned()]);
        assert_eq!(libraries, [first.path(), second.path()]);

        let installations = Installations::scan(&libraries);
        let executables = ["game.exe".to_owned()];
        assert_eq!(
            installations.find(42, &executables),
            Some(
                second_apps
                    .join("common")
                    .join("Expected Game")
                    .join("Binaries")
                    .join("game.exe")
            )
        );
        for id in [111, 222, 1234] {
            assert!(installations.find(id, &executables).is_none());
        }
        assert!(installations.find(900, &[]).is_none());
    }
}
