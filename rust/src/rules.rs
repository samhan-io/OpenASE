//! User-defined filter rules, in the spirit of ASE's `if KEY OP "VALUE"` lines.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::ase_filters::{LegacyProgram, parse_legacy_sections};
use crate::catalog;
use crate::countries::country_name;
use crate::model::Server;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    #[serde(rename = "==")]
    Equals,
    #[serde(rename = "!=")]
    NotEquals,
    #[serde(rename = "<")]
    Less,
    #[serde(rename = ">")]
    Greater,
    #[serde(rename = "contains")]
    Contains,
    #[serde(rename = "!contains")]
    NotContains,
}

impl Op {
    pub const ALL: [Op; 6] = [
        Op::Equals,
        Op::NotEquals,
        Op::Less,
        Op::Greater,
        Op::Contains,
        Op::NotContains,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Op::Equals => "is",
            Op::NotEquals => "is not",
            Op::Less => "less than",
            Op::Greater => "greater than",
            Op::Contains => "contains",
            Op::NotContains => "does not contain",
        }
    }
}

/// One condition a server must meet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// A server rule key (`g_gametype`, `sv_pure`...) or a built-in field:
    /// `name`, `map`, `players`, `maxplayers`, `ping`, `gametype`, `mod`,
    /// `country`, `password`, `address`.
    pub key: String,
    pub op: Op,
    pub value: String,
}

/// Built-in keys offered first in the filter editor.
pub const BUILTIN_KEYS: [&str; 10] = [
    "name",
    "map",
    "players",
    "maxplayers",
    "ping",
    "gametype",
    "mod",
    "country",
    "password",
    "address",
];

/// A named filter: all rules must match. With a color it also highlights rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomFilter {
    pub name: String,
    /// Catalog game id, or empty for every game.
    #[serde(default)]
    pub game: String,
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// Row highlight color (`#rrggbb`) when used as a color filter.
    #[serde(default)]
    pub color: Option<String>,
    /// Ordered filter rules for this path and its parent filters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy: Option<LegacyFilter>,
}

impl CustomFilter {
    pub fn matches(&self, server: &Server) -> bool {
        (self.game.is_empty() || self.game == server.game)
            && self.legacy.as_ref().is_none_or(|legacy| {
                server.has_info()
                    && legacy
                        .programs
                        .iter()
                        .all(|program| program.matches(server))
            })
            && self.rules.iter().all(|rule| rule.matches(server))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegacyFilter {
    path: String,
    programs: Vec<LegacyProgram>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct LegacyImport {
    pub added: usize,
    pub duplicates: usize,
    pub skipped: usize,
}

/// Add compatible file filters to the current profile. A catalog game replaces
/// the top-level game selection in the file, and subfilters inherit their parents.
pub fn import_legacy_filters(content: &str, filters: &mut Vec<CustomFilter>) -> LegacyImport {
    let sections = parse_legacy_sections(content);
    let mut programs = HashMap::new();
    for section in &sections {
        programs
            .entry(section.path.as_str())
            .and_modify(|program| *program = None)
            .or_insert(section.program.as_ref());
    }
    let mut existing: HashSet<_> = filters
        .iter()
        .filter_map(|filter| {
            let legacy = filter.legacy.as_ref()?;
            Some((filter.game.clone(), legacy.path.clone()))
        })
        .collect();
    let mut report = LegacyImport::default();
    for section in &sections {
        let Some((root, name)) = section.path.split_once('\\') else {
            continue;
        };
        let Some(Some(program)) = programs.get(section.path.as_str()) else {
            report.skipped += 1;
            continue;
        };
        if program.is_empty() {
            continue;
        }
        let Some(game) = legacy_game_id(root) else {
            report.skipped += 1;
            continue;
        };
        let mut inherited = vec![(*program).clone()];
        let mut path = section.path.as_str();
        let mut compatible = true;
        while let Some((parent, _)) = path.rsplit_once('\\') {
            if parent == root {
                break;
            }
            match programs.get(parent) {
                Some(Some(program)) if !program.is_empty() => inherited.push((*program).clone()),
                Some(None) => {
                    compatible = false;
                    break;
                }
                _ => {}
            }
            path = parent;
        }
        if !compatible {
            report.skipped += 1;
            continue;
        }
        if !existing.insert((game.to_string(), section.path.clone())) {
            report.duplicates += 1;
            continue;
        }
        inherited.reverse();
        filters.push(CustomFilter {
            name: name.replace('\\', " / "),
            game: game.to_string(),
            rules: Vec::new(),
            color: None,
            legacy: Some(LegacyFilter {
                path: section.path.clone(),
                programs: inherited,
            }),
        });
        report.added += 1;
    }
    report
}

fn legacy_game_id(root: &str) -> Option<&'static str> {
    let normalize = |name: &str| {
        name.chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect::<String>()
    };
    let root = normalize(root);
    let id = match root.as_str() {
        "modifiers" => "",
        "halflife" => "ase-half-life", // The original retail edition.
        "halflifesteam" => "hl",
        "counterstrikesteam" => "cs16",
        "conditionzerosteam" => "cz",
        "teamfortressclassicsteam" => "tfc",
        "dayofdefeatsteam" => "dod",
        "opposingforcesteam" => "opfor",
        "deathmatchclassicsteam" => "dmc",
        "ricochetsteam" => "ricochet",
        "jediacademy" => "jka",
        "jediknightii" => "jk2",
        "steliteforce" => "ef",
        "startrekeliteforce2" => "ef2",
        "stbridgecommander" => "bcommander",
        "soldieroffortune2" => "sof2",
        "medalofhonor" => "mohaa",
        "medalofhonorspearhead" => "mohaas",
        "medalofhonorbreakthrough" => "mohaab",
        "serioussam" => "sstfe",
        "heretic2" => "heretic2",
        "drakan" => "drakan",
        "turok2" => "turok2",
        "halo" => "halo",
        "tribes" => "tribes",
        "savage" => "savage",
        "ravenshield" => "ravenshield",
        "sumofallfears" => "soaf",
        "sumofallfearsdemo" => "soafd",
        "renegade" => "renegade",
        _ => {
            return catalog::games()
                .iter()
                .find(|game| normalize(&game.name) == root)
                .map(|game| game.id.as_str());
        }
    };
    Some(id)
}

impl Rule {
    /// Value of the rule's key on a server, if any.
    pub fn value_of(&self, server: &Server) -> Option<String> {
        let plain = |text: &str| crate::colors::strip_quake_colors(text);
        Some(match self.key.to_lowercase().as_str() {
            "name" => plain(&server.name),
            "map" => server.map.clone(),
            "players" => server.num_players.to_string(),
            "maxplayers" => server.max_players?.to_string(),
            "ping" => server.ping?.to_string(),
            "gametype" => {
                let game = crate::catalog::game(&server.game);
                let name = game
                    .map(|game| game.game_type_name(&server.game_type))
                    .unwrap_or_default();
                if name.is_empty() {
                    server.game_type.clone()
                } else {
                    name
                }
            }
            "mod" => server.mod_name.clone(),
            "country" => {
                let code = server.country.clone()?;
                country_name(&code).map_or(code, str::to_string)
            }
            "password" => if server.password { "1" } else { "0" }.to_string(),
            "address" => server.join_address(),
            _ => server.rules.get(&self.key).cloned()?,
        })
    }

    pub fn matches(&self, server: &Server) -> bool {
        let Some(actual) = self.value_of(server) else {
            return matches!(self.op, Op::NotEquals | Op::NotContains);
        };
        let (a, b) = (
            actual.trim().to_lowercase(),
            self.value.trim().to_lowercase(),
        );
        let numbers = a.parse::<f64>().ok().zip(b.parse::<f64>().ok());
        match self.op {
            Op::Equals => numbers.map_or(a == b, |(x, y)| x == y),
            Op::NotEquals => numbers.map_or(a != b, |(x, y)| x != y),
            Op::Less => numbers.is_some_and(|(x, y)| x < y),
            Op::Greater => numbers.is_some_and(|(x, y)| x > y),
            Op::Contains => a.contains(&b),
            Op::NotContains => !a.contains(&b),
        }
    }
}
