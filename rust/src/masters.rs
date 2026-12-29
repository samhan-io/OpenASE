//! Per-game master selection. Profiles only store destinations. Protocols,
//! request variants and game identifiers always come from the catalog.

use std::net::Ipv4Addr;

use crate::catalog::{Game, Master};
use crate::settings::GameSettings;

// Each master can start one or more concurrent requests during a refresh.
const MAX_ENDPOINTS: usize = 32;

/// Retarget every native request variant, including games with multiple
/// protocol versions on the same host. Web and Steam requests stay separate.
fn native(game: &Game, target: &str) -> impl Iterator<Item = Master> {
    game.masters.iter().cloned().filter_map(move |mut master| {
        let address = match &mut master {
            Master::Quake3 { address, .. }
            | Master::Quake2 { address, .. }
            | Master::Won { address, .. }
            | Master::Tesseract { address }
            | Master::Quakeworld { address }
            | Master::Doom3 { address, .. }
            | Master::Tribes { address }
            | Master::Redfaction { address }
            | Master::Avp2 { address }
            | Master::Unreal2 { address, .. }
            | Master::Gamespy { address, .. }
            | Master::GamespyCompact { address, .. }
            | Master::GamespySb { address, .. } => address,
            _ => return None,
        };
        target.clone_into(address);
        Some(master)
    })
}

pub fn accepts_address(game: &Game) -> bool {
    native(game, "").next().is_some()
}

/// Only the path selects the list format. API mirrors retain their base URL rules.
fn text_list(game: &Game, url: &url::Url) -> bool {
    crate::query::has_paged_master(game) && url.path().to_ascii_lowercase().ends_with(".txt")
}

/// Direct-IP games and games without a web directory can use a plain list.
/// A custom URL can never become a Steam Web API request.
fn web(game: &Game, url: String) -> Master {
    if url::Url::parse(&url).is_ok_and(|parsed| text_list(game, &parsed)) {
        return Master::HttpList { url };
    }
    for template in &game.masters {
        return match template {
            Master::TacticalOps { .. } => Master::TacticalOps { api: url },
            Master::Networks333 { gamename, .. } => Master::Networks333 {
                gamename: gamename.clone(),
                api: url,
            },
            Master::Army { .. } => Master::Army { url },
            Master::Community { feed, .. } => Master::Community { url, feed: *feed },
            Master::Samp { .. } => Master::Samp { url },
            Master::Vcmp { .. } => Master::Vcmp { url },
            Master::Soldat { .. } => Master::Soldat { url },
            Master::Beamdog { .. } => Master::Beamdog { url },
            Master::Giants { .. } => Master::Giants { url },
            Master::Freelancer { .. } => Master::Freelancer { url },
            // Preserve existing plain address lists for XMP profiles.
            Master::Xmp { .. }
                if url::Url::parse(&url)
                    .is_ok_and(|u| u.path().to_ascii_lowercase().ends_with(".xml")) =>
            {
                Master::Xmp { url }
            }
            Master::Shogo { .. } => Master::Shogo { url },
            Master::FarCry { .. } => Master::FarCry { url },
            Master::Il2 { .. } => Master::Il2 { url },
            Master::CodenameEagle { .. } => Master::CodenameEagle { url },
            Master::Csv { .. } => Master::Csv { url },
            Master::SavageDrx { .. } => Master::SavageDrx { url },
            Master::Mta { .. } => Master::Mta { url },
            _ => continue,
        };
    }
    Master::HttpList { url }
}

pub fn url_hint(game: &Game) -> &'static str {
    if game.masters.iter().any(|m| matches!(m, Master::Xmp { .. })) {
        return "XMPMS .xml URL or plain text address list";
    }
    match web(game, String::new()) {
        Master::TacticalOps { .. } => "333networks API base URL",
        Master::Networks333 { .. } => "333networks API base URL or .txt address list",
        Master::HttpList { .. } => "Plain text URL (one host:port per line)",
        _ => "Compatible directory URL",
    }
}

pub(crate) fn valid_host(host: &str) -> bool {
    if host.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return host.parse::<Ipv4Addr>().is_ok();
    }
    host.len() <= 253
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

fn normalize(game: &Game, input: &str) -> Result<String, &'static str> {
    let accepts_native = accepts_address(game);
    let invalid = if accepts_native {
        "Use a valid host:port or HTTP(S) URL."
    } else {
        "Use a valid HTTP(S) URL."
    };
    let input = input.trim();
    if !game.supports_queries()
        || input.contains(|c: char| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(invalid);
    }
    if let Some((_, rest)) = input.split_once("://") {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let mut url = url::Url::parse(input).map_err(|_| invalid)?;
        if !matches!(url.scheme(), "http" | "https")
            || authority.is_empty()
            || authority.contains('@')
            || authority.ends_with(':')
            || url.host_str().is_none()
            || url.port() == Some(0)
            || url.fragment().is_some()
        {
            return Err(invalid);
        }
        if (crate::query::has_paged_master(game) && !text_list(game, &url))
            || game
                .masters
                .iter()
                .any(|m| matches!(m, Master::TacticalOps { .. }))
        {
            if url.query().is_some() {
                return Err("Use a 333networks API base URL without a query string.");
            }
            if !url.path().ends_with('/') {
                url.set_path(&format!("{}/", url.path()));
            }
        }
        return Ok(url.into());
    }
    let (host, port) = input.rsplit_once(':').ok_or(invalid)?;
    if !accepts_native || !valid_host(host) || !port.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid);
    }
    let port = port.parse::<u16>().ok().filter(|&p| p > 0).ok_or(invalid)?;
    Ok(format!("{}:{port}", host.to_ascii_lowercase()))
}

/// Unique destinations shown in Options. Validate overrides from disk just
/// like interactive edits, retaining the built-in Steam entry only for Steam games.
pub fn endpoints(game: &Game, settings: &GameSettings) -> Vec<String> {
    let mut list = Vec::new();
    if !game.supports_queries() {
        return list;
    }
    let Some(entries) = &settings.master_servers else {
        for master in &game.masters {
            if !list.iter().any(|entry| entry == master.endpoint()) {
                list.push(master.endpoint().to_owned());
            }
        }
        return list;
    };
    for entry in entries {
        let value = if game.masters.iter().any(|m| m.endpoint() == entry) {
            entry.clone()
        } else if let Ok(value) = normalize(game, entry) {
            value
        } else {
            continue;
        };
        if !list.contains(&value) {
            list.push(value);
        }
        if list.len() == MAX_ENDPOINTS {
            break;
        }
    }
    list
}

/// Only switch from catalog defaults to an override after a successful edit.
pub fn add(game: &Game, settings: &mut GameSettings, input: &str) -> Result<(), &'static str> {
    let value = normalize(game, input)?;
    let mut list = endpoints(game, settings);
    if list.contains(&value) {
        return Err("This master is already in the list.");
    }
    if list.len() == MAX_ENDPOINTS {
        return Err("The master list is full (32 entries).");
    }
    list.push(value);
    settings.master_servers = Some(list);
    Ok(())
}

/// Build a scan snapshot without modifying the shared catalog.
pub fn configured_game(game: &Game, settings: &GameSettings) -> Game {
    let mut configured = game.clone();
    if settings.master_servers.is_none() {
        return configured;
    }
    configured.masters.clear();
    for target in endpoints(game, settings) {
        let mut originals = game
            .masters
            .iter()
            .filter(|m| m.endpoint() == target)
            .peekable();
        if originals.peek().is_some() {
            configured.masters.extend(originals.cloned());
        } else if target.contains("://") {
            configured.masters.push(web(game, target));
        } else {
            for master in native(game, &target) {
                if !configured.masters.contains(&master) {
                    configured.masters.push(master);
                }
            }
        }
    }
    configured
}
