//! Need for Speed: World listings from the Soapbox Race World launcher API.

use crate::model::{Listed, Server};
use serde::Deserialize;
use std::collections::HashSet;
use std::io;
use std::time::{Duration, Instant};
use url::Url;

#[derive(Deserialize)]
struct DirectoryEntry {
    name: String,
    ip_address: String,
    category: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    online_number: usize,
    max_online_players: Option<usize>,
    country: Option<String>,
}

/// Parse the public listings published by the Soapbox Race World launcher API.
pub fn parse_master_list(body: &str) -> io::Result<Vec<Listed>> {
    let rows: Vec<serde_json::Value> = serde_json::from_str(body)?;
    let mut seen = HashSet::new();
    Ok(rows
        .into_iter()
        .filter_map(|row| serde_json::from_value::<DirectoryEntry>(row).ok())
        .filter_map(|entry| {
            let name = entry.name.trim();
            if entry.category != "SBRW" || name.is_empty() {
                return None;
            }
            let endpoint = Url::parse(&entry.ip_address).ok()?;
            if !matches!(endpoint.scheme(), "https" | "http")
                || !endpoint.username().is_empty()
                || endpoint.password().is_some()
                || endpoint.query().is_some()
                || endpoint.fragment().is_some()
                || !endpoint
                    .path()
                    .trim_end_matches('/')
                    .ends_with("/Engine.svc")
            {
                return None;
            }
            let host = endpoint.host_str()?;
            let port = endpoint.port_or_known_default().filter(|port| *port > 0)?;
            let mut server = Server::new("nfsworld", host, port);
            if !seen.insert(server.address()) {
                return None;
            }
            server.name = name.to_owned();
            server.listed = true;
            server.rules.insert(
                "launcher_url".into(),
                endpoint.as_str().trim_end_matches('/').to_owned(),
            );
            Some(Listed {
                address: server.address(),
                preview: Some(server),
            })
        })
        .collect())
}

/// Fetch an HTTPS directory. Enrich rows with public player counts when a
/// known service answers within the directory refresh's time budget.
pub fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
    let url =
        Url::parse(url).map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    if url.scheme() != "https" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected an HTTPS directory",
        ));
    }
    let started = Instant::now();
    let mut listings = parse_master_list(&get_json(url.as_str(), timeout)?)?;
    std::thread::scope(|scope| {
        for preview in listings
            .iter_mut()
            .filter_map(|entry| entry.preview.as_mut())
        {
            let Some(status_url) = preview.rule("launcher_url").and_then(public_status_url) else {
                continue;
            };
            scope.spawn(move || {
                let remaining = timeout.saturating_sub(started.elapsed());
                if remaining.is_zero() {
                    return;
                }
                if let Ok(status) = get_json(status_url, remaining)
                    .and_then(|body| serde_json::from_str::<Status>(&body).map_err(io::Error::from))
                {
                    preview.num_players = status.online_number;
                    preview.max_players = status.max_online_players.filter(|max| *max > 0);
                    preview.country = status
                        .country
                        .filter(|country| {
                            country.len() == 2
                                && country.bytes().all(|byte| byte.is_ascii_alphabetic())
                        })
                        .map(|country| country.to_ascii_uppercase());
                    preview
                        .rules
                        .insert("onlineNumber".into(), status.online_number.to_string());
                }
            });
        }
    });
    Ok(listings)
}

fn get_json(url: &str, timeout: Duration) -> io::Result<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .build()
        .into();
    agent
        .get(url)
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_to_string()
        .map_err(io::Error::other)
}

fn public_status_url(launcher_url: &str) -> Option<&'static str> {
    // Keep directory URLs available as launcher metadata. Only these explicitly
    // verified public status routes are queried automatically (2026-12-17).
    const ROUTES: [(&str, &str); 6] = [
        (
            "http://game.worldunited.gg:8080/Engine.svc",
            "http://game.worldunited.gg:8080/Engine.svc/GetServerInformation",
        ),
        (
            "https://horizon.nightriderz.world/Engine.svc",
            "https://horizon.nightriderz.world/Engine.svc/GetServerInformation",
        ),
        (
            "http://109.172.116.170:8680/soapbox-race-core/Engine.svc",
            "http://109.172.116.170:8680/soapbox-race-core/Engine.svc/GetServerInformation",
        ),
        (
            "https://core.sparkserver.io/soapbox-race-core/Engine.svc",
            "https://core.sparkserver.io/soapbox-race-core/Engine.svc/GetServerInformation",
        ),
        (
            "https://core.undergroundstage.net/Engine.svc",
            "https://core.undergroundstage.net/Engine.svc/GetServerInformation",
        ),
        (
            "http://40.160.225.21:8080/Engine.svc",
            "http://40.160.225.21:8080/Engine.svc/GetServerInformation",
        ),
    ];
    ROUTES
        .into_iter()
        .find_map(|(launcher, status)| (launcher_url == launcher).then_some(status))
}
