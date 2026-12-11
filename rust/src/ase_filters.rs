//! Parser for the original ASE `filters.txt` navigation tree.

use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

use crate::quake3::latin1;

pub const METADATA_PREFIXES: [&str; 17] = [
    "ServerType:",
    "RegKey:",
    "ExeName:",
    "JoinTemplate:",
    "HostTemplate:",
    "GUID:",
    "VersionKey:",
    "Port:",
    "HostPort:",
    "Mutex:",
    "Flags:",
    "Group:",
    "Icon:",
    "Maps:",
    "Remote:",
    "Launch:",
    "JoinMsg:",
];
pub const NON_GAME_ROOTS: [&str; 5] = [
    "Eye servers",
    "Modifiers",
    "Friends",
    "Special",
    "Favorites",
];

/// One top-level game entry parsed from ASE filters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameDefinition {
    pub name: String,
    pub paths: Vec<String>,
    pub metadata: BTreeMap<String, String>,
}

/// Read a Latin-1 text file.
pub fn read_latin1(path: &Path) -> io::Result<String> {
    Ok(latin1(&std::fs::read(path)?))
}

fn is_metadata(line: &str) -> bool {
    METADATA_PREFIXES
        .iter()
        .any(|prefix| line.starts_with(prefix))
}

fn is_skipped(line: &str) -> bool {
    line.is_empty()
        || line.starts_with("//")
        || line.starts_with('-')
        || line.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// Return display paths from ASE `filters.txt` content, in first-seen order.
pub fn parse_filter_paths_str(content: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut seen = HashSet::new();
    for line in content.lines().map(str::trim) {
        if is_skipped(line) || is_metadata(line) {
            continue;
        }
        if seen.insert(line.to_string()) {
            paths.push(line.to_string());
        }
    }
    paths
}

/// Return display paths from an ASE `filters.txt` file.
pub fn parse_filter_paths(path: &Path) -> io::Result<Vec<String>> {
    Ok(parse_filter_paths_str(&read_latin1(path)?))
}

/// Parse top-level games and their filter subpaths from `filters.txt` content.
pub fn parse_game_definitions_str(content: &str) -> BTreeMap<String, GameDefinition> {
    let mut games: BTreeMap<String, GameDefinition> = BTreeMap::new();
    let mut current: Option<String> = None;

    for line in content.lines().map(str::trim) {
        if is_skipped(line) {
            continue;
        }

        if !is_metadata(line) {
            let root = line.split('\\').next().unwrap_or(line);
            if NON_GAME_ROOTS.contains(&root) {
                current = None;
                continue;
            }
            let game = games
                .entry(root.to_string())
                .or_insert_with(|| GameDefinition {
                    name: root.to_string(),
                    ..GameDefinition::default()
                });
            if !game.paths.iter().any(|path| path == line) {
                game.paths.push(line.to_string());
            }
            current = Some(root.to_string());
            continue;
        }

        if let Some(game) = current.as_ref().and_then(|name| games.get_mut(name))
            && let Some((key, value)) = line.split_once(':')
        {
            game.metadata
                .entry(key.to_string())
                .or_insert_with(|| value.trim().to_string());
        }
    }
    games
}

/// Parse top-level games and their filter subpaths from an ASE `filters.txt` file.
pub fn parse_game_definitions(path: &Path) -> io::Result<BTreeMap<String, GameDefinition>> {
    Ok(parse_game_definitions_str(&read_latin1(path)?))
}

/// Find `name` in `start` or any of its ancestors.
pub fn find_in_ancestors(start: &Path, name: &str) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Find the nearest original `filters.txt` around the OpenASE folder.
pub fn find_filters_file(start: &Path) -> Option<PathBuf> {
    find_in_ancestors(start, "filters.txt")
}

/// One complete ASE filter block. An unsupported instruction invalidates the block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacySection {
    pub path: String,
    pub program: Option<LegacyProgram>,
}

/// Numbered ASE instructions in execution order; jumps refer to source labels.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LegacyProgram {
    instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Instruction {
    label: u32,
    condition: Option<Condition>,
    action: Action,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Action {
    Keep,
    Remove,
    Goto(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Condition {
    key: String,
    operator: Operator,
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Operator {
    Equal,
    Unequal,
    EqualIgnoreCase,
    UnequalIgnoreCase,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl LegacyProgram {
    pub fn is_empty(&self) -> bool {
        self.instructions.is_empty()
    }

    /// Keep a server on fall-through. Even deserialized jumps must move forward.
    pub fn matches(&self, server: &crate::model::Server) -> bool {
        let mut pc = 0;
        while let Some(instruction) = self.instructions.get(pc) {
            pc += 1;
            if let Some(condition) = &instruction.condition {
                match condition.matches(server) {
                    Some(true) => {}
                    Some(false) => continue,
                    None => return false,
                }
            }
            match instruction.action {
                Action::Keep => return true,
                Action::Remove => return false,
                Action::Goto(label) => {
                    let Ok(relative) =
                        self.instructions[pc..].binary_search_by_key(&label, |i| i.label)
                    else {
                        return false;
                    };
                    pc += relative;
                }
            }
        }
        true
    }
}

fn field<'a>(server: &'a crate::model::Server, key: &str) -> std::borrow::Cow<'a, str> {
    use std::borrow::Cow;
    if let Some(raw) = server.rules.get(key).or_else(|| {
        server
            .rules
            .iter()
            .find_map(|(name, value)| name.eq_ignore_ascii_case(key).then_some(value))
    }) {
        return Cow::Borrowed(raw);
    }
    match key.to_ascii_lowercase().as_str() {
        "map" | "mapname" => Cow::Borrowed(&server.map),
        "hostname" => Cow::Borrowed(&server.name),
        "game" => Cow::Borrowed(&server.mod_name),
        "gametype" => Cow::Borrowed(&server.game_type),
        "numplayers" | "clients" => Cow::Owned(server.num_players.to_string()),
        "maxplayers" | "maxclients" => Cow::Owned(
            server
                .max_players
                .map(|n| n.to_string())
                .unwrap_or_default(),
        ),
        "ping" => Cow::Owned(server.ping.map(|n| n.to_string()).unwrap_or_default()),
        "bots" => Cow::Owned(server.bots.to_string()),
        "country" => Cow::Borrowed(server.country.as_deref().unwrap_or_default()),
        "password" => Cow::Borrowed(if server.password { "1" } else { "0" }),
        _ => Cow::Borrowed(""),
    }
}

impl Condition {
    fn matches(&self, server: &crate::model::Server) -> Option<bool> {
        use Operator::*;
        let actual = field(server, &self.key);
        Some(match self.operator {
            Equal | Unequal | EqualIgnoreCase | UnequalIgnoreCase => {
                let ignore_case = matches!(self.operator, EqualIgnoreCase | UnequalIgnoreCase);
                let matched = glob_matches(&self.value, &actual, ignore_case);
                matched != matches!(self.operator, Unequal | UnequalIgnoreCase)
            }
            op => {
                let a = actual
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite())?;
                let b = self.value.parse::<f64>().ok().filter(|n| n.is_finite())?;
                match op {
                    Less => a < b,
                    LessEqual => a <= b,
                    Greater => a > b,
                    GreaterEqual => a >= b,
                    _ => unreachable!(),
                }
            }
        })
    }
}

/// ASE patterns match the whole field; '*' matches a run, '?' one character.
fn glob_matches(pattern: &str, value: &str, ignore_case: bool) -> bool {
    let equal = |a: char, b: char| a == b || (ignore_case && a.eq_ignore_ascii_case(&b));
    if !pattern.contains(['*', '?']) {
        return pattern == value || (ignore_case && pattern.eq_ignore_ascii_case(value));
    }
    let mut pattern = pattern.chars();
    let mut value = value.chars();
    let mut retry = None;
    while let Some(c) = value.clone().next() {
        match pattern.next() {
            Some('*') => retry = Some((pattern.clone(), value.clone())),
            Some(p) if p == '?' || equal(p, c) => {
                value.next();
            }
            _ => {
                let Some((after_star, tail)) = retry.as_mut() else {
                    return false;
                };
                if tail.next().is_none() {
                    return false;
                }
                pattern = after_star.clone();
                value = tail.clone();
            }
        }
    }
    pattern.all(|p| p == '*')
}

fn parse_instruction(line: &str) -> Option<Instruction> {
    use std::sync::LazyLock;
    static CONDITION: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r#"^if\s+([^\s"\\]+)\s+(==|!=|~==|~!=|<=|>=|<|>)\s+"([^"\\]*)"\s+(.+)$"#)
            .unwrap()
    });
    let (label, body) = line.split_once(char::is_whitespace)?;
    let label = label.parse().ok()?;
    let body = body.trim();
    let captures = CONDITION.captures(body);
    let (condition, action) = if let Some(parts) = &captures {
        let operator = match &parts[2] {
            "==" => Operator::Equal,
            "!=" => Operator::Unequal,
            "~==" => Operator::EqualIgnoreCase,
            "~!=" => Operator::UnequalIgnoreCase,
            "<" => Operator::Less,
            "<=" => Operator::LessEqual,
            ">" => Operator::Greater,
            ">=" => Operator::GreaterEqual,
            _ => return None,
        };
        let value = parts.get(3)?.as_str();
        if matches!(
            operator,
            Operator::Less | Operator::LessEqual | Operator::Greater | Operator::GreaterEqual
        ) && !value.parse::<f64>().ok().is_some_and(f64::is_finite)
        {
            return None;
        }
        (
            Some(Condition {
                key: parts[1].to_owned(),
                operator,
                value: value.to_owned(),
            }),
            parts.get(4)?.as_str(),
        )
    } else {
        (None, body)
    };
    let mut words = action.split_whitespace();
    let action = match words.next()? {
        "keep" => Action::Keep,
        "remove" => Action::Remove,
        "goto" => Action::Goto(words.next()?.parse().ok()?),
        _ => return None,
    };
    if words.next().is_some() {
        return None;
    }
    Some(Instruction {
        label,
        condition,
        action,
    })
}

/// Parse blank-line-separated ASE sections; metadata is never executed.
/// Source labels define execution order. Unsupported syntax skips the entire section.
pub fn parse_legacy_sections(content: &str) -> Vec<LegacySection> {
    let mut sections = Vec::new();
    let mut block = Vec::new();
    for line in content.lines().map(str::trim).chain(std::iter::once("")) {
        if line.starts_with("//") {
            continue;
        }
        if !line.is_empty() {
            block.push(line);
            continue;
        }
        if let Some((&path, lines)) = block.split_first() {
            let program = (|| {
                let mut instructions = Vec::new();
                for &line in lines {
                    if line.split_once(':').is_some_and(|(key, _)| {
                        !key.is_empty() && key.bytes().all(|c| c.is_ascii_alphabetic())
                    }) {
                        continue;
                    }
                    instructions.push(parse_instruction(line)?);
                }
                instructions.sort_by_key(|i| i.label);
                if instructions.windows(2).any(|p| p[0].label == p[1].label)
                    || instructions.iter().any(|i| matches!(i.action, Action::Goto(target) if target <= i.label || instructions.binary_search_by_key(&target, |j| j.label).is_err()))
                { return None; }
                Some(LegacyProgram { instructions })
            })();
            sections.push(LegacySection {
                path: path.to_owned(),
                program,
            });
            block.clear();
        }
    }
    sections
}

#[cfg(test)]
mod legacy_tests {
    use super::*;
    use crate::model::Server;

    #[test]
    fn follows_numbered_branches_and_reads_raw_fields_before_aliases() {
        let sections = parse_legacy_sections(
            "// comment\nST: Bridge Commander\\Modes\nSpecTemplate: ignored\n2 if map ~== \"dm?*\" goto 6\n3 remove\n6 if clients >= \"2\" keep\n9 remove\n",
        );
        assert_eq!(sections[0].path, "ST: Bridge Commander\\Modes");
        let p = sections[0].program.as_ref().unwrap();
        let mut server = Server {
            map: "DM1".into(),
            num_players: 3,
            ..Default::default()
        };
        assert!(p.matches(&server));
        server.rules.insert("clients".into(), "1".into());
        assert!(!p.matches(&server));
        server.rules.insert("map".into(), "dm".into());
        server.num_players = 20;
        server.rules.remove("clients");
        assert!(!p.matches(&server));
    }

    #[test]
    fn glob_and_literal_comparisons_match_whole_fields() {
        assert!(glob_matches("*one*one?", "one on one!", false));
        assert!(!glob_matches("one", "someone", false));
        assert!(!glob_matches("ABC*", "abc123", false));
        assert!(glob_matches("?_MAP**", "é_map", true));
        let p = parse_legacy_sections("Filter\n1 if flag != \"\" remove");
        assert!(p[0].program.as_ref().unwrap().matches(&Server::default()));
    }

    #[test]
    fn unsupported_sections_stay_distinct_from_structural_nodes() {
        let sections = parse_legacy_sections(
            "Group\nGroup: NUL\n\nBad action\n1 if map == \"ok\" keep\n2 launch stuff\n\nBad target\n1 goto 5\n\nCycle\n1 goto 1\n\nDuplicate\n1 keep\n1 remove\n\nUnknown\n1 if flags & \"1\" remove\n",
        );
        assert!(sections[0].program.as_ref().unwrap().is_empty());
        assert_eq!(sections.len(), 6);
        assert!(
            sections[1..]
                .iter()
                .all(|section| section.program.is_none())
        );
    }

    #[test]
    fn malformed_jumps_from_imported_profiles_fail_closed() {
        for target in [1, 200] {
            let json = format!(
                r#"{{"instructions":[{{"label":1,"condition":null,"action":{{"Goto":{target}}}}}]}}"#
            );
            let p: LegacyProgram = serde_json::from_str(&json).unwrap();
            assert!(!p.matches(&Server::default()));
        }
    }
}
