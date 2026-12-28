//! Protocol dispatch: master lists and server queries for any catalog game,
//! with ASE-style ping, flux and packet loss measurement.

use std::collections::HashSet;
use std::io;
use std::time::Duration;

use crate::catalog::{Game, Master, Protocol};
use crate::model::{Listed, Player, Server, parse_count};
use crate::quake3::{Quake3Client, Quake3Server, millis, parse_address};
use crate::{
    a2s, ase, avp2, descent3, doom3, gamespy, gamespy_sb, gamespy2, ghostrecon, location,
    networks333, quake2, ravenshield, savage, steam, tribes, unreal2,
};

/// Network settings for queries (ASE's Options > Network).
#[derive(Debug, Clone)]
pub struct QueryOptions {
    pub timeout: Duration,
    /// Number of ping samples per server (including the status query).
    pub pings: u32,
    /// Extra attempts when the status query gets no answer.
    pub retries: u32,
}

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_millis(1000),
            pings: 3,
            retries: 1,
        }
    }
}

/// One master's answer.
#[derive(Debug, Clone, Default)]
pub struct MasterList {
    pub servers: Vec<Listed>,
    /// Servers the master lists in all, when it sends its list in pages
    /// (333networks); `servers` then holds the first page only.
    pub total: Option<usize>,
}

impl MasterList {
    fn addresses(addresses: Vec<String>) -> Self {
        Self {
            servers: addresses.into_iter().map(Listed::address).collect(),
            total: None,
        }
    }
}

/// Fetch a master's server list. A 333networks master gives its first page,
/// with the details of each server.
pub fn fetch_master(
    master: &Master,
    timeout: Duration,
    steam_key: &str,
    limit: usize,
) -> io::Result<MasterList> {
    let addresses = match master {
        Master::Won { address, folder } => {
            crate::won::master_list(address, folder, timeout * 3, limit)
        }
        Master::Quake3 { address, query } => {
            let (host, port) = parse_address(address, 27950)?;
            Quake3Client::new(timeout * 3).master_query(&host, port, query)
        }
        Master::Gamespy {
            address,
            gamename,
            key,
        } => gamespy::master_list(address, gamename, key, timeout * 3),
        Master::GamespyCompact {
            address,
            gamename,
            key,
        } => gamespy::master_list_compact(address, gamename, key, timeout * 3),
        Master::Redfaction { address } => crate::redfaction::master_list(address, timeout * 3),
        Master::Community { url, feed } => {
            return Ok(MasterList {
                servers: feed.list(url, timeout * 10)?,
                total: None,
            });
        }
        Master::Avp2 { address } => avp2::master_list(address, timeout * 3),
        Master::FarCry { .. } | Master::Il2 { .. } | Master::CodenameEagle { .. } => {
            crate::directories::master_list(master, timeout * 10)
        }
        Master::Beamdog { url } => {
            return Ok(MasterList {
                servers: crate::nwn::master_list(url, timeout * 10)?,
                total: None,
            });
        }
        Master::Vcmp { url } => crate::vcmp::master_list(url, timeout * 10),
        Master::Samp { url } => {
            return Ok(MasterList {
                servers: crate::samp::master_list(url, timeout * 10)?,
                total: None,
            });
        }
        Master::Soldat { url } => {
            return Ok(MasterList {
                servers: crate::soldat::master_list(url, timeout * 10)?,
                total: None,
            });
        }
        Master::Army { url } => {
            return Ok(MasterList {
                servers: crate::army::master_list(url, timeout * 10)?,
                total: None,
            });
        }
        Master::Freelancer { url } => crate::freelancer::master_list(url, timeout * 10),
        Master::Giants { url } => {
            return Ok(MasterList {
                servers: crate::giants::master_list(url, timeout * 10)?,
                total: None,
            });
        }
        Master::Xmp { url } => unreal2::xmp_master_list(url, timeout * 10),
        Master::Shogo { url } => {
            return Ok(MasterList {
                servers: crate::lithtech::shogo_master_list(url, timeout * 10)?,
                total: None,
            });
        }
        Master::SteamWeb { filter } => steam::server_list(steam_key, filter, limit, timeout * 5),
        Master::Quake2 { address, query } => quake2::master_list(
            address,
            &quake2::quake2_master_request(query),
            Protocol::Quake2,
            timeout * 3,
        ),
        Master::Quakeworld { address } => quake2::master_list(
            address,
            &quake2::quakeworld_master_request(),
            Protocol::QuakeWorld,
            timeout * 3,
        ),
        Master::Unreal2 {
            address,
            client,
            version,
        } => unreal2::master_list(address, client, *version, timeout * 3),
        Master::Mta { url } => ase::mta_master_list(url, timeout * 10),
        Master::TacticalOps { api } => {
            return Ok(MasterList {
                servers: networks333::tactical_ops(api, timeout * 10)?,
                total: None,
            });
        }
        Master::Networks333 { gamename, api } => {
            let page = networks333::fetch_page(api, gamename, 1, timeout * 10)?;
            return Ok(MasterList {
                servers: page.servers,
                total: Some(page.total),
            });
        }
        Master::GamespySb {
            address,
            gamename,
            key,
        } => gamespy_sb::master_list(address, gamename, key, timeout * 3),
        Master::Tesseract { address } => crate::tesseract::master_list(address, timeout * 3),
        Master::Tribes { address } => tribes::t1_master_list(address, timeout * 3),
        Master::HttpList { url } => tribes::http_master_list(url, timeout * 10),
        Master::Doom3 { address, version } => doom3::master_list(address, version, timeout * 3),
        Master::SavageDrx { url } => savage::master_list(url, timeout * 10),
        Master::Csv { url } => ravenshield::csv_master_list(url, timeout * 10),
    }?;
    Ok(MasterList::addresses(addresses))
}

/// Merged lists of all of a game's masters.
#[derive(Debug, Clone, Default)]
pub struct GameList {
    /// Deduplicated entries: those with details first, then the addresses
    /// that only other masters gave (to be queried).
    pub servers: Vec<Listed>,
    /// One message per master that failed.
    pub errors: Vec<String>,
    /// Largest paginated list. Each "Load more" advances every source by
    /// one page, so adding mirror totals would request pages past the end.
    pub paged_total: Option<usize>,
}

/// The game takes (part of) its list from 333networks, one page at a time.
pub fn has_paged_master(game: &Game) -> bool {
    game.masters
        .iter()
        .any(|master| matches!(master, Master::Networks333 { .. }))
}

/// Fetch and merge the lists of all of a game's masters.
pub fn fetch_all_masters(
    game: &Game,
    timeout: Duration,
    steam_key: &str,
    limit: usize,
) -> GameList {
    let results: Vec<(String, io::Result<MasterList>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = game
            .masters
            .iter()
            .map(|master| {
                scope.spawn(move || {
                    (
                        master.label(),
                        fetch_master(master, timeout, steam_key, limit),
                    )
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .collect()
    });

    let mut lists = Vec::new();
    let mut errors = Vec::new();
    let mut paged_total = None;
    for (label, result) in results {
        match result {
            Ok(list) => {
                if let Some(total) = list.total {
                    paged_total = Some(total.max(paged_total.unwrap_or_default()));
                }
                lists.push(list.servers);
            }
            Err(error) => errors.push(format!("{label}: {error}")),
        }
    }
    GameList {
        servers: merge_listed(game, lists.into_iter().flatten()),
        errors,
        paged_total,
    }
}

/// Fetch page `page` (from 2 on: the first comes with [`fetch_all_masters`])
/// of the game's 333networks lists. Returns the listed servers (with
/// details, for game `game`) and the size of the largest list.
pub fn fetch_more(game: &Game, page: usize, timeout: Duration) -> io::Result<networks333::Page> {
    let mut servers = Vec::new();
    let mut total = 0;
    let mut error = None;
    for master in &game.masters {
        if let Master::Networks333 { gamename, api } = master {
            match networks333::fetch_page(api, gamename, page, timeout * 10) {
                Ok(page) => {
                    servers.extend(page.servers);
                    total = total.max(page.total);
                }
                Err(failure) => error = Some(failure),
            }
        }
    }
    if servers.is_empty()
        && let Some(error) = error
    {
        return Err(error);
    }
    Ok(networks333::Page {
        servers: merge_listed(game, servers),
        total,
    })
}

/// Deduplicate entries by address, preferring those with details, and set
/// the game id of the details.
pub fn merge_listed(game: &Game, entries: impl IntoIterator<Item = Listed>) -> Vec<Listed> {
    let (mut previews, plain): (Vec<Listed>, Vec<Listed>) = entries
        .into_iter()
        .partition(|entry| entry.preview.is_some());
    let mut seen = HashSet::new();
    // The shared UT2004 directory publishes native query sockets (game + 1).
    // Only its legacy GameSpy view uses game + 10. Convert previews before
    // deduplication, leaving plain addresses and cached native pages alone.
    if game.id == "ase-unreal-tournament-2004-old" {
        previews.retain_mut(|entry| {
            let Some(server) = &mut entry.preview else {
                return false;
            };
            let Some(port) = server
                .join_port
                .checked_add(game.game_port_query_offset)
                .filter(|_| server.join_port != 0)
            else {
                return false;
            };
            server.port = port;
            entry.address = server.address();
            true
        });
    }
    // These profiles take game addresses as input. Flashpoint adds one for
    // status and NWN uses the game socket directly. Do this before deduplication
    // so a directory preview and a manual address refer to the same server.
    if matches!(
        game.id.as_str(),
        "ase-operation-flashpoint" | "ase-neverwinter-nights"
    ) {
        previews.retain_mut(|entry| {
            let Some(server) = &mut entry.preview else {
                return false;
            };
            if server.join_port == 0
                || server
                    .join_port
                    .checked_add(game.query_port_offset)
                    .is_none()
            {
                return false;
            }
            server.port = server.join_port;
            entry.address = server.address();
            true
        });
    }
    previews.retain(|entry| seen.insert(entry.address.clone()));
    for entry in &mut previews {
        if let Some(server) = &mut entry.preview {
            server.game = game.id.clone();
        }
    }
    previews.extend(
        plain
            .into_iter()
            .filter(|entry| seen.insert(entry.address.clone())),
    );
    previews
}

/// Query port of a server given by hand (Add server, imported lists).
///
/// Most Unreal engine games answer queries on the game port + 1, but players share
/// the game port. Queries sent to a game port open a dead connection on the
/// server, so this sends one query to `port + game_port_query_offset` and
/// returns that port when the server there reports `port` as its game port.
/// Otherwise `port` is already the query port and is returned unchanged.
pub fn resolve_query_port(game: &Game, host: &str, port: u16, timeout: Duration) -> u16 {
    let offset = game.game_port_query_offset;
    let Some(candidate) = port.checked_add(offset).filter(|_| offset != 0) else {
        return port;
    };
    match status_once(game, host, candidate, timeout) {
        Ok((server, _)) if server.join_port == port => candidate,
        _ => port,
    }
}

/// Wait before retrying a ping that a rate-limiting server may have dropped.
const THROTTLE_PAUSE: Duration = Duration::from_millis(1100);

/// Only request optional player lists for an individual server. Directory
/// scans and repeated ping samples must not fan out into roster requests.
/// Servers can report a population while declining to publish player names.
pub fn query_details(game: &Game, host: &str, port: u16, options: &QueryOptions) -> Server {
    let mut server = query_server(game, host, port, options);
    if server.online && server.num_players > 0 {
        let players = match game.protocol {
            Protocol::Samp => crate::samp::players(host, port, options.timeout),
            Protocol::Vcmp => crate::vcmp::players(host, port, options.timeout),
            _ => return server,
        };
        if let Ok(players) = players {
            server.players = players;
        }
    }
    server
}

/// Query one server: full status, then extra pings for ping/flux/loss.
pub fn query_server(game: &Game, host: &str, port: u16, options: &QueryOptions) -> Server {
    if !game.supports_queries() {
        return Server::offline(&game.id, host, port, "server query protocol not verified");
    }
    // Soldat and AAO285 list native join endpoints. Refresh those rows
    // through the directory without reporting an invented UDP ping.
    let army = port != game.default_port
        && game.id == "ase-america-s-army"
        && crate::army::public_host(host);
    if army || matches!(game.protocol, Protocol::Soldat | Protocol::Community) {
        let mut error = if army {
            "server missing from AAO285"
        } else if game.protocol == Protocol::Community {
            "server missing from community directory"
        } else {
            "server missing from Soldat lobby"
        }
        .to_owned();
        for master in &game.masters {
            let entries = match master {
                Master::Community { url, feed } if game.protocol == Protocol::Community => {
                    feed.list(url, options.timeout * 10)
                }
                Master::Army { url } if army => crate::army::master_list(url, options.timeout * 10),
                Master::Soldat { url } if !army => {
                    crate::soldat::master_list(url, options.timeout * 10)
                }
                _ => continue,
            };
            match entries {
                Ok(rows) => {
                    if let Some(server) = rows
                        .into_iter()
                        .filter_map(|row| row.preview)
                        .find(|s| s.host == host && s.port == port)
                    {
                        return server;
                    }
                }
                Err(failure) => error = failure.to_string(),
            }
        }
        let mut server = Server::offline(&game.id, host, port, error);
        server.packet_loss = None;
        return server;
    }
    // `port` is the address port; some games answer queries on an offset port.
    let Some(mut query_port) = game
        .fixed_query_port
        .or_else(|| port.checked_add(game.query_port_offset))
    else {
        return Server::offline(&game.id, host, port, "query port out of range");
    };
    let mut samples: Vec<Duration> = Vec::new();
    let mut attempts = 0u32;
    let mut status = None;
    let mut last_error = String::from("no answer");

    for _ in 0..=options.retries {
        attempts += 1;
        match status_once(game, host, query_port, options.timeout) {
            Ok((server, rtt)) => {
                samples.push(rtt);
                status = Some(server);
                break;
            }
            Err(error) => last_error = error.to_string(),
        }
    }
    // Alternate LithTech status ports describe the original game endpoint.
    // Only trust the alternate when its advertised host port matches.
    if status.is_none()
        && let Some(alternate) = crate::lithtech::alternate_port(&game.id, port)
        && let Ok((mut server, rtt)) = status_once(game, host, alternate, options.timeout)
        && server.join_port == port
    {
        query_port = alternate;
        server.port = port;
        samples.push(rtt);
        attempts = 1;
        status = Some(server);
    }
    let Some(mut server) = status else {
        return Server::offline(&game.id, host, port, last_error);
    };

    // Every DirectPlay 4 sample would open another TCP listener.
    let samples_requested = if game.protocol == Protocol::Directplay {
        1
    } else {
        options.pings
    };
    for _ in 1..samples_requested {
        attempts += 1;
        // Some servers rate-limit queries per address (MTA) or ignore the
        // short ping request (Elite Force, NOLF 2). Retry once after a pause
        // with the full status query, which they did answer, so neither case
        // is reported as packet loss.
        let rtt = ping_once(game, host, query_port, options.timeout).or_else(|_| {
            std::thread::sleep(THROTTLE_PAUSE);
            status_once(game, host, query_port, options.timeout).map(|(_, rtt)| rtt)
        });
        if let Ok(rtt) = rtt {
            samples.push(rtt);
        }
    }

    if game.fixed_query_port.is_some() {
        // A public game address can use a forwarded port. Preserve it for
        // Join unless the user supplied the fixed query socket itself.
        server.port = port;
        if port != query_port {
            server.join_port = port;
        }
    } else if game.query_port_offset != 0 {
        server.port = port;
        server.join_port = port;
    }
    apply_ping_stats(&mut server, &samples, attempts);
    server
}

/// Fill `ping`, `flux` and `packet_loss` from round-trip samples.
pub fn apply_ping_stats(server: &mut Server, samples: &[Duration], attempts: u32) {
    if samples.is_empty() {
        server.packet_loss = Some(100);
        return;
    }
    let values: Vec<u32> = samples.iter().copied().map(millis).collect();
    let sum: u64 = values.iter().map(|&v| u64::from(v)).sum();
    let (min, max) = (
        values.iter().min().copied().unwrap_or(0),
        values.iter().max().copied().unwrap_or(0),
    );
    server.ping = Some((sum / values.len() as u64) as u32);
    server.flux = Some((max - min) / 2);
    let lost = attempts.saturating_sub(values.len() as u32);
    server.packet_loss = Some((lost * 100 / attempts.max(1)) as u8);
}

fn check_gamespy_identity(game: &Game, server: &Server) -> io::Result<()> {
    // Older retail builds can omit gamename. Reject an explicit demo identity
    // without requiring a new field in otherwise valid retail responses.
    let demo = match game.id.as_str() {
        "bf2" => Some("battlefield2d"),
        "fear" => Some("feard"),
        "tribesv" => Some("tribesvd"),
        "nolf2" => Some("nolf2d"),
        "sstse" => Some("serioussamsed"),
        _ => None,
    };
    let identity = gamespy::identity(|key| server.rule(key));
    if demo
        .zip(identity)
        .is_some_and(|(demo, tag)| tag.eq_ignore_ascii_case(demo))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "demo server in retail list",
        ));
    }
    if !gamespy::matches_mode(&game.id, |key| server.rule(key).unwrap_or_default()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "wrong GameSpy mode or edition",
        ));
    }
    if !game.gamespy_name.is_empty() && !identity.is_some_and(|id| game.matches_gamespy_name(id)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("expected {} status", game.gamespy_name),
        ));
    }
    // A missing game port can produce a fallback based on the query port.
    // Never present that fallback as the address for manual connection.
    // Older text clients keep partial results visible and validate at launch.
    if game.require_hostport
        && (game.protocol != Protocol::Gamespy || game.join.is_empty())
        && !server
            .rule(gamespy::game_port_key(&game.id))
            .is_some_and(|p| {
                p.trim()
                    .parse::<u16>()
                    .is_ok_and(|p| p > 0 && p == server.join_port)
            })
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing or invalid game port",
        ));
    }
    Ok(())
}

/// Manual queries and LAN discovery must agree about edition and game port.
pub(crate) fn checked_binary_status(
    game: &Game,
    host: &str,
    port: u16,
    response: gamespy2::Response,
) -> io::Result<Server> {
    let server = gamespy2::server_from_response(&game.id, host, port, response);
    check_gamespy_identity(game, &server)?;
    Ok(server)
}

fn status_once(
    game: &Game,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    match game.protocol {
        Protocol::Unverified | Protocol::Soldat | Protocol::Community => {
            Err(io::ErrorKind::Unsupported.into())
        }
        Protocol::Redfaction => crate::redfaction::status(game, host, port, timeout),
        Protocol::Quake3 => {
            let raw = Quake3Client::new(timeout).status(host, port);
            if !raw.online {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    raw.error.unwrap_or_default(),
                ));
            }
            let detected = crate::quake3::additional_game(&raw.info);
            if (detected.is_some() || !game.directory_ids.is_empty())
                && detected != Some(game.id.as_str())
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unexpected game in status response",
                ));
            }
            // The Map Test overlaps OpenArena and shares retail ET's port.
            let wrong_edition = match game.id.as_str() {
                crate::quake3::ET_MAP_TEST => !crate::quake3::is_et_map_test(&raw.info),
                "et" => raw
                    .info
                    .get("protocol")
                    .is_some_and(|v| v.parse::<u16>().is_ok_and(|protocol| protocol < 81)),
                "oa" => crate::quake3::is_et_map_test(&raw.info),
                _ => false,
            };
            if wrong_edition {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "server identity or protocol does not match the selected edition",
                ));
            }
            // The MP Test and retail clients share a port, but not a wire protocol.
            if game.id == "sof2" && crate::quake3::is_sof2_test(&raw.info) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "SOF2 MP Test server in retail list",
                ));
            }
            if game.id == "ase-soldier-of-fortune-2-mp-test"
                && !crate::quake3::is_sof2_test(&raw.info)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "expected SOF2 MP Test protocol 2001",
                ));
            }
            let rtt = Duration::from_millis(u64::from(raw.ping_ms.unwrap_or(0)));
            Ok((from_quake3(game, raw), rtt))
        }
        Protocol::Gamespy => {
            let (pairs, rtt) = gamespy::query(host, port, "\\status\\", timeout)?;
            if pairs.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "empty GameSpy answer",
                ));
            }
            let mut server = gamespy::server_from_status(&game.id, host, port, pairs);
            check_gamespy_identity(game, &server)?;
            // Some games, including Bridge Commander, report the mode in a different rule.
            if let Some(value) = server.rules.get(&game.game_type_key) {
                server.game_type.clone_from(value);
            }
            if let Some(value) = server.rules.get(&game.mod_key) {
                server.mod_name.clone_from(value);
            }
            Ok((server, rtt))
        }
        Protocol::Won => a2s::won_status(&game.id, host, port, timeout),
        Protocol::Darkplaces => crate::darkplaces::status(game, host, port, timeout),
        Protocol::Directplay => crate::directplay::status(game, host, port, timeout),
        Protocol::Freelancer | Protocol::Directplay8 => {
            crate::freelancer::status(game, host, port, timeout)
        }
        Protocol::MohDemo => {
            let (raw, rtt) = Quake3Client::new(timeout).moh_status(&game.id, host, port)?;
            Ok((from_quake3(game, raw), rtt))
        }
        Protocol::Samp => crate::samp::status(&game.id, host, port, timeout),
        Protocol::Vcmp => crate::vcmp::status(&game.id, host, port, timeout),
        Protocol::A2s => a2s::status(&game.id, host, port, timeout),
        Protocol::Quake2 | Protocol::QuakeWorld => quake2::status(game, host, port, timeout),
        Protocol::Doom3 => doom3::status(game, host, port, timeout),
        Protocol::Unreal2 => unreal2::status(&game.id, host, port, timeout),
        Protocol::Ase => ase::status_checked(&game.id, Some(game), host, port, timeout),
        Protocol::Savage => savage::status(&game.id, host, port, timeout),
        Protocol::Ravenshield => ravenshield::status(&game.id, host, port, timeout),
        Protocol::Ghostrecon => ghostrecon::status(&game.id, host, port, timeout),
        Protocol::Descent3 => descent3::status(game, host, port, timeout),
        Protocol::Giants => crate::giants::status(game, host, port, timeout),
        Protocol::Tesseract => crate::tesseract::status(host, port, timeout),
        Protocol::Nwn => crate::nwn::status(game, host, port, timeout),
        Protocol::Gamespy2 | Protocol::Gamespy3 => {
            let (response, rtt) = if game.protocol == Protocol::Gamespy2 {
                gamespy2::query_v2(host, port, timeout)?
            } else {
                gamespy2::query_v3(host, port, timeout)?
            };
            let mut server = checked_binary_status(game, host, port, response)?;
            server.mod_name = if game.mod_key.is_empty() {
                String::new()
            } else {
                server.rules.get(&game.mod_key).cloned().unwrap_or_default()
            };
            Ok((server, rtt))
        }
        Protocol::Tribes => tribes::t1_status(&game.id, host, port, timeout),
        Protocol::Tribes2 => tribes::t2_status(&game.id, host, port, timeout),
    }
}

fn ping_once(game: &Game, host: &str, port: u16, timeout: Duration) -> io::Result<Duration> {
    match game.protocol {
        Protocol::Unverified | Protocol::Soldat | Protocol::Community => {
            Err(io::ErrorKind::Unsupported.into())
        }
        Protocol::Redfaction => {
            crate::redfaction::status(game, host, port, timeout).map(|(_, rtt)| rtt)
        }
        Protocol::Quake3 => {
            let raw = Quake3Client::new(timeout).info(host, port);
            match (raw.online, raw.ping_ms) {
                (true, Some(ms)) => Ok(Duration::from_millis(u64::from(ms))),
                _ => Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    raw.error.unwrap_or_default(),
                )),
            }
        }
        Protocol::Gamespy => {
            let request = match game.ping_request.as_str() {
                "" => "\\info\\",
                request => request,
            };
            gamespy::query(host, port, request, timeout).map(|(_, rtt)| rtt)
        }
        Protocol::Won => a2s::won_ping(host, port, timeout),
        Protocol::Darkplaces => {
            crate::darkplaces::status(game, host, port, timeout).map(|(_, rtt)| rtt)
        }
        Protocol::Directplay => {
            crate::directplay::status(game, host, port, timeout).map(|(_, rtt)| rtt)
        }
        Protocol::Freelancer | Protocol::Directplay8 => {
            crate::freelancer::status(game, host, port, timeout).map(|(_, rtt)| rtt)
        }
        Protocol::MohDemo => Quake3Client::new(timeout)
            .moh_status(&game.id, host, port)
            .map(|(_, rtt)| rtt),
        Protocol::Samp => crate::samp::status(&game.id, host, port, timeout).map(|(_, rtt)| rtt),
        Protocol::Vcmp => crate::vcmp::status(&game.id, host, port, timeout).map(|(_, rtt)| rtt),
        Protocol::A2s => a2s::ping(host, port, timeout),
        Protocol::Quake2 | Protocol::QuakeWorld => quake2::ping(game, host, port, timeout),
        Protocol::Doom3 => doom3::ping(game, host, port, timeout),
        Protocol::Unreal2 => unreal2::ping(host, port, timeout),
        Protocol::Ase => ase::ping(host, port, timeout),
        Protocol::Savage => savage::ping(host, port, timeout),
        Protocol::Gamespy2 => gamespy2::ping_v2(host, port, timeout),
        Protocol::Gamespy3 => gamespy2::ping_v3(host, port, timeout),
        Protocol::Tribes => tribes::t1_ping(host, port, timeout),
        Protocol::Tribes2 => tribes::t2_ping(host, port, timeout),
        Protocol::Ravenshield => ravenshield::ping(host, port, timeout),
        Protocol::Ghostrecon => ghostrecon::ping(host, port, timeout),
        Protocol::Descent3 => descent3::status(game, host, port, timeout).map(|(_, rtt)| rtt),
        Protocol::Giants => crate::giants::status(game, host, port, timeout).map(|(_, rtt)| rtt),
        Protocol::Tesseract => crate::tesseract::status(host, port, timeout).map(|(_, rtt)| rtt),
        Protocol::Nwn => crate::nwn::ping(game, host, port, timeout),
    }
}

/// Normalize a Quake 3 family status answer.
pub fn from_quake3(game: &Game, raw: Quake3Server) -> Server {
    let info = raw.info;
    let mut server = Server::new(&game.id, &raw.host, raw.port);
    server.online = true;
    server.name = info
        .get("sv_hostname")
        .or_else(|| info.get("hostname"))
        .cloned()
        .unwrap_or_default();
    server.map = info.get("mapname").cloned().unwrap_or_default();
    if !game.game_type_key.is_empty() {
        server.game_type = info.get(&game.game_type_key).cloned().unwrap_or_default();
    }
    server.mod_name = if game.mod_key.is_empty() {
        String::new()
    } else {
        info.get(&game.mod_key).cloned().unwrap_or_default()
    };
    server.max_players = parse_count(
        info.get("sv_maxclients")
            .or_else(|| info.get("sv_maxClients")),
    );
    server.password = ["g_needpass", "pswrd", "g_needPass"]
        .iter()
        .any(|key| info.get(*key).is_some_and(|value| value.trim() == "1"));
    server.players = raw
        .players
        .into_iter()
        .map(|player| Player {
            name: player.name,
            score: player.score,
            ping: u32::try_from(player.ping).ok(),
            time_secs: None,
        })
        .collect();
    server.bots = server
        .players
        .iter()
        .filter(|player| player.ping == Some(0))
        .count();
    server.num_players = server.players.len();
    server.location = location::server_location(&info);
    server.rules = info;
    server
}
