//! America's Army 2.8.5 public listings, as used by <https://aao285.gg/site.js>
//! (observed 2026-12-12). The feed exposes native join addresses and internal
//! container addresses. Only the former identify public servers.

use crate::model::{Listed, Server};
use serde::Deserialize;
use std::{
    io,
    sync::Mutex,
    time::{Duration, Instant},
};

pub(crate) fn public_host(host: &str) -> bool {
    matches!(host, "play.aao285.gg" | "game-us.aao285.gg")
}

#[derive(Deserialize)]
struct Feed {
    servers: Vec<serde_json::Value>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Entry {
    native_address: String,
    public_port: u16,
    status: String,
    demo: bool,
    test: bool,
    name: String,
    map: String,
    mode: String,
    country: String,
    players: usize,
    max_players: Option<usize>,
    password: bool,
}

impl Entry {
    fn listed(self) -> Option<Listed> {
        if self.status != "online" || self.demo || self.test || self.name.is_empty() {
            return None;
        }
        let (host, port) = self.native_address.split_once(':')?;
        let port = port.parse::<u16>().ok()?;
        if !public_host(host) || port == 0 || port != self.public_port {
            return None;
        }
        // The API publishes no GameSpy port. Identify each preview by its
        // native endpoint, including when several servers share one host.
        let server = Server {
            listed: true,
            name: self.name,
            map: self.map,
            game_type: self.mode,
            country: (self.country.len() == 2
                && self.country.bytes().all(|b| b.is_ascii_alphabetic()))
            .then(|| self.country.to_ascii_uppercase()),
            num_players: self.players,
            max_players: self.max_players,
            password: self.password,
            ..Server::new("ase-america-s-army", host, port)
        };
        Some(Listed {
            address: server.address(),
            preview: Some(server),
        })
    }
}

fn parse(body: &str) -> io::Result<Vec<Listed>> {
    let feed: Feed = serde_json::from_str(body)?;
    Ok(feed
        .servers
        .into_iter()
        .filter_map(|row| serde_json::from_value::<Entry>(row).ok()?.listed())
        .collect())
}

struct Snapshot {
    url: String,
    fetched: Instant,
    servers: Vec<Listed>,
}

/// A selection or a group of favorites can refresh several rows at once.
/// Share one short-lived snapshot rather than fetching the feed per row.
pub(crate) fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
    static CACHE: Mutex<Vec<Snapshot>> = Mutex::new(Vec::new());
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|snapshot| snapshot.fetched.elapsed() < Duration::from_secs(10));
    if let Some(snapshot) = cache.iter().find(|snapshot| snapshot.url == url) {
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
    cache.push(Snapshot {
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

    #[test]
    fn native_endpoint_is_a_preview_without_ping() {
        let entries = parse(
            r#"{"servers":[null,{"nativeAddress":"play.aao285.gg:1728",
            "address":"10.88.0.19","publicPort":1728,"status":"online","name":"Coop",
            "map":"Bridge","country":"pl","players":4,"maxPlayers":24,"password":true}]}"#,
        )
        .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].address, "play.aao285.gg:1728");
        let s = entries[0].preview.as_ref().unwrap();
        assert_eq!(s.join_port, 1728);
        assert!(s.listed && !s.online && s.ping.is_none() && s.password);
        assert_eq!(s.country.as_deref(), Some("PL"));
        assert_eq!((s.num_players, s.max_players), (4, Some(24)));
    }

    #[test]
    fn skip_nonpublic_or_inconsistent_rows() {
        let base = json!({"nativeAddress":"game-us.aao285.gg:1716","publicPort":1716,
            "status":"online","name":"US"});
        assert_eq!(
            parse(&json!({"servers":[base]}).to_string()).unwrap().len(),
            1
        );
        for (key, value) in [
            ("nativeAddress", json!("10.88.0.19:1716")),
            ("nativeAddress", json!("play.aao285.gg.example.org:1716")),
            ("publicPort", json!(1717)),
            ("demo", json!(true)),
            ("test", json!(true)),
            ("status", json!("offline")),
        ] {
            let mut row = base.clone();
            row[key] = value;
            assert!(
                parse(&json!({"servers":[row]}).to_string())
                    .unwrap()
                    .is_empty()
            );
        }
        assert!(parse("{}").is_err());
    }
}
