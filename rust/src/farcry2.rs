//! Longweep PC directory (https://longweep.net/live, checked 2026-12-27).
//! Both empty lobbies and running matches are listed. No direct probe is implied.
use crate::model::{Listed, Server};
use serde_json::Value;
use std::{collections::HashSet, io, net::Ipv4Addr};

/// Firebase keys identify sessions, but OpenASE indexes by host and port.
/// Firebase returns null when the directory is empty.
pub(crate) fn parse(body: &str) -> io::Result<Vec<Listed>> {
    let rows: Option<serde_json::Map<String, Value>> = serde_json::from_str(body)?;
    let mut seen = HashSet::new();
    Ok(rows
        .unwrap_or_default()
        .values()
        .filter_map(server)
        .filter_map(|s| {
            let address = s.address();
            seen.insert(address.clone()).then_some(Listed {
                address,
                preview: Some(s),
            })
        })
        .collect())
}

fn server(row: &Value) -> Option<Server> {
    let ip: Ipv4Addr = row["address"].as_str()?.parse().ok()?;
    let port = u16::try_from(row["port"].as_u64()?).ok()?;
    let name = row["server_name"].as_str()?.trim();
    if port == 0
        || name.is_empty()
        || ip.octets()[0] == 0
        || ip.octets()[0] >= 224
        || ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
    {
        return None;
    }
    let mut s = Server::new("farcry2", &ip.to_string(), port);
    s.listed = true;
    s.name = name.into();
    s.map = row["map_name"].as_str().unwrap_or_default().into();
    s.num_players = row["current_players"].as_u64()?.try_into().ok()?;
    s.max_players = Some(row["max_players"].as_u64()?.try_into().ok()?);
    s.password = row["locked"] == true;
    // Use Longweep's PC mode labels, preserving unknown numeric modes.
    s.game_type = match row["gamemode"].as_u64() {
        Some(0) => "Deathmatch".into(),
        Some(1) => "Team Deathmatch".into(),
        Some(2) => "Capture the Diamond".into(),
        Some(3) => "Uprising".into(),
        Some(mode) => mode.to_string(),
        None => String::new(),
    };
    for key in [
        "dedicated",
        "ranked",
        "punkbuster",
        "friendly_fire",
        "join_in_progress",
        "status",
        "version",
        "time_limit",
        "score_limit",
    ] {
        if row[key].is_boolean() || row[key].is_number() {
            s.rules.insert(key.into(), row[key].to_string());
        }
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pc_sessions_are_directory_previews() {
        let row = json!({"address":"192.0.2.1","port":9026,"server_name":"Test","map_name":"Map","gamemode":2,"current_players":0,"max_players":16,"locked":true,"dedicated":true});
        let mut other = row.clone();
        other["port"] = json!(9027);
        let mut local = row.clone();
        local["address"] = json!("127.0.0.1");
        let body = json!({"a":row,"b":row,"c":other,"d":local,"e":null});
        let rows = parse(&body.to_string()).unwrap();
        assert_eq!(rows.len(), 2);
        let s = rows[0].preview.as_ref().unwrap();
        assert!(s.listed && !s.online && s.ping.is_none() && s.password);
        assert_eq!(s.game_type, "Capture the Diamond");
        assert_eq!(s.map, "Map");
        assert_eq!((s.num_players, s.max_players), (0, Some(16)));
        assert_eq!(s.rules["dedicated"], "true");
    }

    #[test]
    fn empty_directory_is_distinct_from_invalid_input() {
        assert!(parse("null").unwrap().is_empty());
        assert!(parse("{}").unwrap().is_empty());
        assert!(parse("[]").is_err());
        assert!(parse("broken").is_err());
    }
}
