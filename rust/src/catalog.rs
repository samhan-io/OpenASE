//! Built-in game catalog, embedded in the binary.

use std::sync::LazyLock;

use crate::community::Feed;
use serde::Deserialize;

const GAMES_JSON: &str = include_str!("games.json");
const LEGACY_GAMES_JSON: &str = include_str!("legacy_games.json");

static CATALOG: LazyLock<Vec<Game>> = LazyLock::new(|| {
    let mut games: Vec<Game> = serde_json::from_str(GAMES_JSON).expect("games.json is valid");
    let mut legacy_games: Vec<Game> =
        serde_json::from_str(LEGACY_GAMES_JSON).expect("legacy_games.json is valid");
    // The demos share mode identifiers and filters with the full games,
    // but their client paths and compatible server addresses are separate.
    for (demo, retail) in [
        ("ase-unreal-tournament-2003-demo", "ut2003"),
        ("ase-unreal-tournament-2004-demo", "ut2004"),
    ] {
        let source = games.iter().find(|g| g.id == retail).expect("UT game");
        let target = legacy_games
            .iter_mut()
            .find(|g| g.id == demo)
            .expect("UT demo");
        target.game_types.clone_from(&source.game_types);
        target.game_type_key.clone_from(&source.game_type_key);
        target.filters.clone_from(&source.filters);
    }
    games.extend(legacy_games);
    let additional: Vec<Game> = serde_json::from_str(include_str!("additional_games.json"))
        .expect("additional_games.json is valid");
    games.extend(additional);
    let multiplayer: Vec<Game> = serde_json::from_str(include_str!("multiplayer_games.json"))
        .expect("multiplayer_games.json is valid");
    games.extend(multiplayer);
    games
});

static ACTIVE_CATALOG: LazyLock<Vec<Game>> = LazyLock::new(|| {
    all_profiles()
        .iter()
        .filter(|game| game.is_active())
        .cloned()
        .collect()
});

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    /// Catalog entry whose server query protocol has not been verified.
    #[default]
    Unverified,
    Quake3,
    Gamespy,
    A2s,
    /// Freelancer DirectPlay enumeration on the game socket.
    Freelancer,
    /// DirectPlay 4 session discovery with a TCP callback.
    Directplay,
    /// DirectPlay 8 enumeration on the specified UDP session port.
    Directplay8,
    /// Xonotic and classic Nexuiz.
    Darkplaces,
    /// Medal of Honor demos have edition-specific request direction bytes.
    MohDemo,
    /// Original GoldSrc retail clients and the WON2 community network.
    Won,
    Quake2,
    #[serde(rename = "quakeworld")]
    QuakeWorld,
    Unreal2,
    Ase,
    /// Soldat refreshes server details from its public lobby.
    Soldat,
    /// Directory previews only. No UDP packets are sent to these endpoints.
    Community,
    Redfaction,
    Samp,
    Vcmp,
    /// GameSpy version 2 query (Halo, SWAT 4).
    Gamespy2,
    /// GameSpy version 3 query, also called GameSpy 4 (Battlefield 2).
    Gamespy3,
    /// Starsiege: Tribes binary query (`b` status, native ping).
    Tribes,
    /// Tribes 2 (Torque) binary query: ping 14, info 18.
    Tribes2,
    /// id Tech 4 `getInfo` query (Doom 3, Quake 4).
    Doom3,
    /// Savage: The Battle for Newerth and Savage DRX (UDP 11235).
    Savage,
    /// Raven Shield server beacon (`REPORT` on the game port + 1000).
    Ravenshield,
    /// Red Storm binary status query (Ghost Recon, The Sum of All Fears).
    Ghostrecon,
    /// Descent 3 native direct-IP UDP status query.
    Descent3,
    /// Giants 1.5 DirectPlay 8 host enumeration on the game port.
    Giants,
    /// Neverwinter Nights native server information on the game port.
    Nwn,
    /// Tesseract protocol 2 on the game port.
    Tesseract,
}

/// Where a game's server list comes from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Master {
    /// Tesseract TCP list terminated by a NUL byte.
    Tesseract {
        address: String,
    },
    /// Quake 3 style UDP master; `query` is the raw request, e.g. `getservers 68 empty full`.
    Quake3 {
        address: String,
        query: String,
    },
    /// GameSpy TCP master with `\validate\` challenge.
    Gamespy {
        address: String,
        gamename: String,
        key: String,
    },
    /// GameSpy TCP master returning binary IPv4 addresses and query ports.
    GamespyCompact {
        address: String,
        gamename: String,
        key: String,
    },
    /// AVPUNKNOWN community master (TCP 28900, `001` server list).
    Avp2 {
        address: String,
    },
    Redfaction {
        address: String,
    },
    Community {
        url: String,
        feed: Feed,
    },
    /// AAO285 public server directory with server details.
    Army {
        url: String,
    },
    Samp {
        url: String,
    },
    Vcmp {
        url: String,
    },
    /// Soldat lobby with game addresses and map previews.
    Soldat {
        url: String,
    },
    /// Beamdog publishes Enhanced Edition sessions separately from classic NWN.
    Beamdog {
        url: String,
    },
    /// Giants community directory with session previews.
    Giants {
        url: String,
    },
    /// Freelancer directory with direct game links.
    Freelancer {
        url: String,
    },
    /// Unreal II XMP Community XML directory.
    Xmp {
        url: String,
    },
    /// NetworkDLS Shogo server directory with game addresses and map previews.
    Shogo {
        url: String,
    },
    /// Far Cry game addresses published by JoinGameServers.
    FarCry {
        url: String,
    },
    /// IL-2 Forgotten Battles / 1946 endpoints published by JoinGameServers.
    Il2 {
        url: String,
    },
    /// Game endpoints from the Codename Eagle community master.
    CodenameEagle {
        url: String,
    },
    /// Steam Web API `IGameServersService/GetServerList` (needs a user API key).
    SteamWeb {
        filter: String,
    },
    /// Quake 2 family master; `query` is the raw request, usually `query`.
    Quake2 {
        address: String,
        query: String,
    },
    /// WON2 list filtered by the server game directory.
    Won {
        address: String,
        folder: String,
    },
    /// QuakeWorld master (`c` request).
    Quakeworld {
        address: String,
    },
    /// Unreal Engine 2 binary master (TCP); `client` and `version` identify
    /// the game (`UT2K4CLIENT` 3369 for UT2004, `CLIENT` 2225 for UT2003).
    Unreal2 {
        address: String,
        client: String,
        version: u32,
    },
    /// Multi Theft Auto HTTP master with a binary list (game ports).
    Mta {
        url: String,
    },
    /// 333networks JSON API serverlist for `gamename` (see `networks333`);
    /// `api` is the API base URL, the main master when empty.
    Networks333 {
        gamename: String,
        #[serde(default)]
        api: String,
    },
    /// Tactical Ops shares the UT directory and needs a mode filter.
    TacticalOps {
        #[serde(default)]
        api: String,
    },
    /// GameSpy server browsing master (TCP 28910, encoding X), as run by
    /// OpenSpy and BF2Hub.
    GamespySb {
        address: String,
        gamename: String,
        key: String,
    },
    /// Starsiege: Tribes UDP master (port 28000).
    Tribes {
        address: String,
    },
    /// Plain-text HTTP list, one `ip:port` per line (TribesNext, Descent 3).
    HttpList {
        url: String,
    },
    /// id Tech 4 master (`getServers`); `version` is the protocol as
    /// `major.minor` (`1.0` for Doom 3, `2.0` for Quake 4).
    Doom3 {
        address: String,
        version: String,
    },
    /// Savage DRX community server list (JSON over HTTPS).
    SavageDrx {
        url: String,
    },
    /// HTTP server list in CSV with `ip` and `port` columns (OpenRVS registry).
    Csv {
        url: String,
    },
}

impl Master {
    pub fn label(&self) -> String {
        match self {
            Master::TacticalOps { api } | Master::Networks333 { api, .. } if api.is_empty() => {
                "333networks".to_string()
            }
            _ => self.endpoint().to_owned(),
        }
    }

    /// Stable profile identifier, independent of translated display text.
    pub(crate) fn endpoint(&self) -> &str {
        match self {
            Master::Quake3 { address, .. }
            | Master::Gamespy { address, .. }
            | Master::GamespyCompact { address, .. }
            | Master::Redfaction { address }
            | Master::Avp2 { address }
            | Master::Quake2 { address, .. }
            | Master::Doom3 { address, .. }
            | Master::Won { address, .. }
            | Master::Tesseract { address }
            | Master::Quakeworld { address }
            | Master::Unreal2 { address, .. }
            | Master::GamespySb { address, .. }
            | Master::Tribes { address } => address,
            Master::SteamWeb { .. } => "Steam Web API",
            Master::TacticalOps { api } | Master::Networks333 { api, .. } if api.is_empty() => {
                crate::networks333::API
            }
            Master::TacticalOps { api } | Master::Networks333 { api, .. } => api,
            Master::Mta { url }
            | Master::SavageDrx { url }
            | Master::Csv { url }
            | Master::HttpList { url }
            | Master::Army { url }
            | Master::Community { url, .. }
            | Master::Samp { url }
            | Master::Vcmp { url }
            | Master::Soldat { url }
            | Master::Beamdog { url }
            | Master::FarCry { url }
            | Master::Il2 { url }
            | Master::CodenameEagle { url }
            | Master::Xmp { url }
            | Master::Shogo { url }
            | Master::Freelancer { url }
            | Master::Giants { url } => url,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GameType {
    pub value: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FilterOption {
    pub label: String,
    pub values: Vec<String>,
}

/// A group of checkbox filters on one server rule, like ASE's "Kill Cam: On/Off".
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FilterGroup {
    pub name: String,
    pub key: String,
    /// Options are built from the values seen on scanned servers.
    #[serde(default)]
    pub dynamic: bool,
    #[serde(default)]
    pub options: Vec<FilterOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RegistryEntry {
    /// Full key path, starting with `HKEY_LOCAL_MACHINE` or `HKEY_CURRENT_USER`.
    pub key: String,
    /// Value name holding the install folder or the executable path.
    pub value: String,
    /// Executable path relative to the install folder. Omit when the value
    /// already holds the full executable path.
    #[serde(default)]
    pub exe: String,
}

/// Games where the player selects a session outside OpenASE. The original
/// publisher service may have closed even when community play is possible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Multiplayer {
    Lan,
    /// Shared or split-screen play advertised for this client.
    Local,
    InGame,
    Retired,
}

/// Evidence about a directory entry, independent of launch and query support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CatalogNote {
    Console,
    Demo,
    LocalPlay,
    SteamSinglePlayer,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Game {
    #[serde(default)]
    pub catalog_note: Option<CatalogNote>,
    #[serde(default)]
    pub multiplayer: Option<Multiplayer>,
    pub id: String,
    pub name: String,
    pub short: String,
    /// Directory identifiers for display in local server snapshots. They do not select a wire protocol.
    #[serde(default)]
    pub directory_ids: Vec<String>,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub protocol: Protocol,
    /// Zero for catalog-only titles without a verified endpoint.
    #[serde(default)]
    pub default_port: u16,
    /// An operator-published game address for Add Server. Never used as a
    /// directory or contacted automatically when refreshing the catalog.
    #[serde(default)]
    pub example_server: Option<String>,
    #[serde(default)]
    pub steam_appid: Option<u32>,
    #[serde(default)]
    pub masters: Vec<Master>,
    #[serde(default)]
    pub game_type_key: String,
    #[serde(default)]
    pub game_types: Vec<GameType>,
    #[serde(default)]
    pub mod_key: String,
    #[serde(default)]
    pub base_mod: String,
    #[serde(default)]
    pub filters: Vec<FilterGroup>,
    #[serde(default)]
    pub registry: Vec<RegistryEntry>,
    #[serde(default)]
    pub exe_names: Vec<String>,
    #[serde(default)]
    pub join: String,
    /// Start the client and let the player choose the session in its LAN menu.
    #[serde(default)]
    pub manual_lan: bool,
    /// Added to the host port to reach the query port (123 for ASE in Multi
    /// Theft Auto). Server addresses then hold the host port players join.
    #[serde(default)]
    pub query_port_offset: u16,
    /// A fixed status socket independent of the advertised game port.
    #[serde(default)]
    pub fixed_query_port: Option<u16>,
    /// Required GameSpy gamename for directories that can contain other
    /// games or editions. Leave empty for games that omit this field.
    #[serde(default)]
    pub gamespy_name: String,
    /// Require an advertised game port when the GameSpy socket is query-only.
    #[serde(default)]
    pub require_hostport: bool,
    /// Expected EYE1 game tag, including distinct tags for demo editions.
    #[serde(default)]
    pub ase_name: String,
    /// Application identifier used to select matching DirectPlay sessions.
    #[serde(default)]
    pub directplay_guid: String,
    /// Some games answer queries on the game port + this offset (usually 1),
    /// and server addresses hold that query port. Players share the game
    /// port, so an address typed by hand is checked with
    /// [`crate::query::resolve_query_port`] and never queried on the game port.
    #[serde(default)]
    pub game_port_query_offset: u16,
    /// GameSpy (v1) request used for extra ping samples; `\info\` when empty.
    /// Some servers (SWAT 4 with stats mods) only answer `\status\`.
    #[serde(default)]
    pub ping_request: String,
}

impl Game {
    /// RalliSport variants share a prefix. Pacific Assault also checks the edition by version.
    /// A missing identifier must never classify an unrelated LAN response.
    pub(crate) fn matches_gamespy_name(&self, name: &str) -> bool {
        // A shared retail tag still requires the demo version in matches_mode.
        if self.id == "ase-medal-of-honor-pacific-assault-demo"
            && name.eq_ignore_ascii_case("mohpa")
        {
            return true;
        }
        if let Some(prefix) = self.gamespy_name.strip_suffix('*') {
            return !prefix.is_empty()
                && name
                    .get(..prefix.len())
                    .is_some_and(|s| s.eq_ignore_ascii_case(prefix));
        }
        !name.is_empty() && self.gamespy_name.eq_ignore_ascii_case(name)
    }

    /// These clients can take an address without a prior status reply.
    /// Their server protocol is still unknown, so keep them out of scans.
    pub fn direct_join_only(&self) -> bool {
        !self.supports_queries() && !self.join.is_empty()
    }

    /// Keep direct launch available for the Allied Assault demo even if the host is silent.
    pub fn allows_direct_join(&self) -> bool {
        self.direct_join_only() || self.id == crate::quake3::AA_DEMO
    }

    /// Whether a manual destination needs an explicit game port.
    pub fn join_needs_port(&self) -> bool {
        self.join.contains("{port}") || self.join.contains("{address}")
    }

    pub fn supports_queries(&self) -> bool {
        self.protocol != Protocol::Unverified
    }

    fn has_directory_or_join(&self) -> bool {
        (self.supports_queries() && !self.masters.is_empty()) || !self.join.is_empty()
    }

    /// Identify profiles exposed for native LAN discovery alone.
    pub fn supports_lan_discovery_only(&self) -> bool {
        !self.has_directory_or_join()
            && (self.id == "ase-devastation"
                || (matches!(self.protocol, Protocol::Gamespy | Protocol::Gamespy2)
                    && !self.gamespy_name.is_empty()))
    }

    /// Show profiles with a directory, a client join command, or native LAN discovery.
    pub fn is_active(&self) -> bool {
        self.has_directory_or_join() || self.supports_lan_discovery_only()
    }

    /// Display name for a raw game type value.
    pub fn game_type_name(&self, value: &str) -> String {
        self.game_types
            .iter()
            .find(|game_type| game_type.value.eq_ignore_ascii_case(value))
            .map(|game_type| game_type.name.clone())
            .unwrap_or_else(|| value.to_string())
    }

    /// Badge color as RGB.
    pub fn rgb(&self) -> [u8; 3] {
        crate::colors::parse_hex(&self.color).unwrap_or([0x80, 0x80, 0x80])
    }

    /// Mod name to pass on the command line, or empty for the base game.
    pub fn launch_mod(&self, mod_name: &str) -> String {
        // Some servers report a display string ("Dark-MoD v5.1") instead of
        // the mod folder: passing it as fs_game would break the join.
        let is_folder = mod_name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
        if mod_name.is_empty() || !is_folder || mod_name.eq_ignore_ascii_case(&self.base_mod) {
            String::new()
        } else {
            mod_name.to_string()
        }
    }
}

/// Active profiles in catalog order. The order determines defaults and the first match for shared mods.
pub fn games() -> &'static [Game] {
    &ACTIVE_CATALOG
}

/// All embedded profiles, including historical definitions used by protocol and compatibility tests.
pub fn all_profiles() -> &'static [Game] {
    &CATALOG
}

/// Display order for game pickers and lists. Cache the references so the
/// immediate-mode UI doesn't allocate and sort the catalog on every frame.
pub fn games_by_name() -> impl Iterator<Item = &'static Game> {
    static SORTED: LazyLock<Vec<&Game>> = LazyLock::new(|| {
        let mut entries: Vec<_> = games().iter().collect();
        entries.sort_by_cached_key(|game| game.name.to_lowercase());
        entries
    });
    SORTED.iter().copied()
}

/// Find an embedded profile by ID, even if it is outside the active catalog.
pub fn game(id: &str) -> Option<&'static Game> {
    all_profiles().iter().find(|game| game.id == id)
}

/// Find a profile that the application offers for browsing or joining servers.
pub fn active_game(id: &str) -> Option<&'static Game> {
    games().iter().find(|game| game.id == id)
}

#[cfg(test)]
mod tests {
    use super::{active_game, all_profiles, game, games, games_by_name};

    #[test]
    fn active_catalog_requires_directory_join_command_or_lan_discovery() {
        assert!(active_game("q3").is_some());
        assert!(active_game("tesseract").is_some());
        assert!(active_game("ase-moto-gp-2").is_some());

        for id in ["ase-devastation", "aquanox"] {
            assert!(active_game(id).unwrap().supports_lan_discovery_only());
        }
        assert!(
            !active_game("renegade")
                .unwrap()
                .supports_lan_discovery_only()
        );

        for id in [
            "ase-rise-of-nations",
            "ase-age-of-empires-ii",
            "ase-battlefield-2-demo",
        ] {
            assert!(game(id).is_some(), "{id} should remain available by ID");
            assert!(active_game(id).is_none(), "{id} should not be active");
        }

        assert_eq!(
            games().len(),
            all_profiles()
                .iter()
                .filter(|game| game.is_active())
                .count()
        );
        assert_eq!(games_by_name().count(), games().len());
    }
}
