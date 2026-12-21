//! Embed catalog artwork on every platform and the application icon on Windows.

// Generate a static lookup from checked-in files only. Editions with the same
// source URL share one image. No network or user cache is needed at build time.
fn embed_icons() {
    use std::{collections::BTreeMap, fs, path::PathBuf};
    let root = PathBuf::from("assets/game-icons");
    println!("cargo:rerun-if-changed=assets/game-icons");
    println!("cargo:rerun-if-changed=src/game_icons/projects.json");
    println!("cargo:rerun-if-changed=src/game_icons/steam.json");
    let projects: BTreeMap<String, String> =
        serde_json::from_str(include_str!("src/game_icons/projects.json")).unwrap();
    let steam: BTreeMap<u32, String> =
        serde_json::from_str(include_str!("src/game_icons/steam.json")).unwrap();
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(root.join("projects")).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() || path.file_name().unwrap().to_string_lossy().starts_with('.') {
            continue;
        }
        let id = path.file_stem().unwrap().to_str().unwrap();
        let source = projects
            .get(id)
            .unwrap_or_else(|| panic!("missing source for {id}"));
        assert!(
            files.insert(source, path).is_none(),
            "duplicate image for {source}"
        );
    }
    let mut code = String::new();
    code.push_str("fn steam(id: u32) -> Option<&'static [u8]> { match id {\n");
    for id in steam.keys() {
        code.push_str(&image_arm(
            &id.to_string(),
            &root.join(format!("steam/{id}.jpg")),
        ));
    }
    code.push_str("_ => None, } }\n");
    code.push_str("fn project(id: &str) -> Option<&'static [u8]> { match id {\n");
    for (id, source) in &projects {
        let path = files
            .get(source)
            .unwrap_or_else(|| panic!("missing image for {id}"));
        code.push_str(&image_arm(&format!("{id:?}"), path));
    }
    code.push_str("_ => None, } }\n");
    fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icons.rs"),
        code,
    )
    .unwrap();
}

fn image_arm(key: &str, path: &std::path::Path) -> String {
    let relative = format!("/{}", path.to_str().unwrap().replace('\\', "/"));
    format!("{key} => Some(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {relative:?}))),\n")
}

fn main() {
    embed_icons();
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icon.ico");
        resource.set("ProductName", "OpenASE");
        resource.set("FileDescription", "OpenASE game server browser");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=could not embed the Windows icon: {error}");
        }
    }
}
