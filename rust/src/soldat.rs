//! Soldat Community Wiki, <https://wiki.soldat.pl/index.php/Lobby_HTTP_API>.
//! The lobby lists join ports and game details, without a direct ping.
//! Schema checked against <https://api.soldat.pl/v0/servers> on 2026-12-14.

use crate::model::{Listed, Server};
use serde::Deserialize;
use std::{
    collections::HashSet,
    io,
    net::Ipv4Addr,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
struct Feed {
    #[serde(rename = "Servers")]
    servers: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Entry {
    #[serde(rename = "IP")]
    ip: Ipv4Addr,
    port: u16,
    name: String,
    current_map: String,
    game_style: String,
    num_players: u16,
    max_players: u16,
    num_bots: u16,
    private: bool,
    #[serde(default)]
    country: String,
    #[serde(default)]
    version: String,
}

fn parse(body: &str) -> io::Result<Vec<Listed>> {
    let feed: Feed = serde_json::from_str(body)?;
    let mut seen = HashSet::new();
    let mut servers = Vec::new();
    for row in feed.servers {
        // A malformed entry must not hide the rest of the lobby.
        let Ok(entry) = serde_json::from_value::<Entry>(row) else {
            continue;
        };
        let ip = entry.ip;
        if entry.port == 0
            || entry.name.trim().is_empty()
            || ip.octets()[0] == 0
            || ip.octets()[0] >= 224
            || ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || (ip.octets()[0] == 100 && (64..=127).contains(&ip.octets()[1]))
            || !seen.insert((ip, entry.port))
        {
            continue;
        }
        let mut server = Server {
            listed: true,
            name: entry.name,
            map: entry.current_map,
            game_type: entry.game_style,
            num_players: entry.num_players.into(),
            max_players: Some(entry.max_players.into()),
            bots: entry.num_bots.into(),
            password: entry.private,
            country: (entry.country.len() == 2
                && entry.country.bytes().all(|c| c.is_ascii_alphabetic()))
            .then(|| entry.country.to_ascii_uppercase()),
            ..Server::new("ase-soldat", &ip.to_string(), entry.port)
        };
        if !entry.version.is_empty() {
            server.rules.insert("version".into(), entry.version);
        }
        servers.push(Listed {
            address: server.address(),
            preview: Some(server),
        });
    }
    Ok(servers)
}

struct Snapshot {
    url: String,
    fetched: Instant,
    servers: Vec<Listed>,
}

/// Share the latest lobby snapshot across simultaneous favorites refreshes.
/// Key it by URL so a custom feed cannot supply results for the public lobby.
pub(crate) fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
    static CACHE: Mutex<Option<Snapshot>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(snapshot) = cache.as_ref()
        && snapshot.url == url
        && snapshot.fetched.elapsed() < Duration::from_secs(10)
    {
        return Ok(snapshot.servers.clone());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into();
    let body = agent
        .get(url)
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    let servers = parse(&body)?;
    *cache = Some(Snapshot {
        url: url.into(),
        fetched: Instant::now(),
        servers: servers.clone(),
    });
    Ok(servers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row() -> serde_json::Value {
        json!({"IP":"192.0.2.1","Port":23073,"Name":"Example","CurrentMap":"Island",
            "GameStyle":"DM","NumPlayers":0,"NumBots":1,"MaxPlayers":16,"Private":true,
            "Country":"br","Version":"1.7.1"})
    }

    #[test]
    fn lobby_preview_preserves_join_port_and_separate_bot_count() {
        let mut second = row();
        second["Port"] = json!(12226);
        let entries = parse(&json!({"Servers":[null,row(),row(),second]}).to_string()).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].address, "192.0.2.1:23073");
        let s = entries[1].preview.as_ref().unwrap();
        assert_eq!(s.join_address(), "192.0.2.1:12226");
        assert!(s.listed && !s.online && s.password && s.ping.is_none());
        assert_eq!(s.country.as_deref(), Some("BR"));
        assert_eq!((s.num_players, s.bots, s.max_players), (0, 1, Some(16)));
        assert_eq!(s.rule("version"), Some("1.7.1"));
        assert_eq!(
            (&*s.name, &*s.map, &*s.game_type),
            ("Example", "Island", "DM")
        );
    }

    #[test]
    fn ignores_invalid_targets_and_rejects_wrong_envelope() {
        for (key, value) in [
            ("IP", json!("localhost")),
            ("IP", json!("10.1.2.3")),
            ("IP", json!("127.0.0.1")),
            ("IP", json!("224.0.0.1")),
            ("Port", json!(0)),
            ("Port", json!(65536)),
            ("NumPlayers", json!(-1)),
        ] {
            let mut bad = row();
            bad[key] = value;
            assert!(
                parse(&json!({"Servers":[bad]}).to_string())
                    .unwrap()
                    .is_empty()
            );
        }
        assert!(parse("{}").is_err());
    }
}
