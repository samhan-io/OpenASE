//! Shogo community server directory maintained by NetworkDLS.
//!
//! The public [ShogoServers list](https://www.shogoservers.com/) shows game
//! endpoints and server-reported details. Some servers register here without
//! exposing a GameSpy responder, so retain the directory's details as previews.

use std::collections::HashSet;
use std::io;
use std::net::SocketAddrV4;
use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;

use crate::model::{Listed, Server};
use crate::networks333::decode_entities;

const GAME_ID: &str = "ase-shogo";
const PAGE_MARKER: &str = "Current # of Shogo Servers:";

/// Stock dedicated servers also bind a GameSpy socket. Try it only when the
/// game socket does not forward status requests. The directory uses game ports.
/// See Monolith's ShogoServ and Blood2Serv GameServDlg.cpp, GameSpyMgr.Init.
pub(crate) fn alternate_port(game: &str, port: u16) -> Option<u16> {
    port.checked_add(match game {
        GAME_ID => 149,
        "ase-blood-2" => 166,
        _ => return None,
    })
}

/// Each server row has detail and player links, with the IPv4 endpoint
/// between them and the map in the first text cell that follows.
static SERVER_ROW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)href="/Home/ServerDetail\?Id=[^"]+">(?<name>[^<]*)</a>.*?size="2">\s*(?<endpoint>[\d.]+:\d+)\s*</font>.*?href="/Home/ActivePlayers\?Id=[^"]+">\s*(?<players>\d+)\s+of\s+(?<max>\d+)\s*</a>.*?size="2">(?<map>[^<]*)</font>"#,
    )
    .expect("valid Shogo server row pattern")
});

pub(crate) fn shogo_master_list(url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into();
    let page = agent
        .get(url)
        .header("User-Agent", concat!("OpenASE/", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    parse_shogo_list(&page)
}

fn parse_shogo_list(page: &str) -> io::Result<Vec<Listed>> {
    if !page.contains(PAGE_MARKER) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected ShogoServers directory page",
        ));
    }

    let mut seen = HashSet::new();
    let servers: Vec<_> = page
        .split("</tr>")
        .filter_map(|row| SERVER_ROW.captures(row))
        .filter_map(|row| {
            let endpoint = row["endpoint"].parse::<SocketAddrV4>().ok()?;
            let ip = endpoint.ip();
            if endpoint.port() == 0
                || ip.is_unspecified()
                || ip.is_loopback()
                || ip.is_private()
                || ip.is_link_local()
                || ip.is_multicast()
                || ip.is_broadcast()
                || !seen.insert(endpoint)
            {
                return None;
            }

            let mut server = Server::new(GAME_ID, &ip.to_string(), endpoint.port());
            server.listed = true;
            server.name = decode_entities(row["name"].trim());
            server.map = decode_entities(row["map"].trim());
            server.num_players = row["players"].parse().ok()?;
            server.max_players = Some(row["max"].parse().ok()?);
            Some(Listed {
                address: endpoint.to_string(),
                preview: Some(server),
            })
        })
        .collect();
    if servers.is_empty() && page.contains("/Home/ServerDetail?Id=") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "no usable ShogoServers directory rows",
        ));
    }
    Ok(servers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shogo_directory_has_server_details_at_the_game_endpoint() {
        let row = r#"<tr>
            <td><font size="2"><a href="/Home/ServerDetail?Id=1">Pilot&#39;s Server</a></font></td>
            <td><font size="2">192.0.2.1:27888</font></td>
            <td><font size="2"><a href="/Home/ActivePlayers?Id=1">2 of 16</a></font></td>
            <td><font size="2">Hangar &amp; Yard</font></td>
            <td><font size="2">1 minute</font></td>
        </tr>"#;
        let rows = parse_shogo_list(&format!("{PAGE_MARKER}{row}{row}")).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].address, "192.0.2.1:27888");
        let server = rows[0].preview.as_ref().unwrap();
        assert!(server.listed && !server.online);
        assert_eq!(server.join_port, 27888);
        assert_eq!(server.name, "Pilot's Server");
        assert_eq!(server.map, "Hangar & Yard");
        assert_eq!(server.num_players, 2);
        assert_eq!(server.max_players, Some(16));
    }

    #[test]
    fn shogo_rejects_an_unrelated_page_but_accepts_an_empty_directory() {
        assert!(parse_shogo_list("<html>Unavailable</html>").is_err());
        assert!(parse_shogo_list(PAGE_MARKER).unwrap().is_empty());
    }
}
