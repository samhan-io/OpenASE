//! Public open.mp directory and SA-MP UDP server information queries.
//!
//! The directory is published at <https://api.open.mp/servers>. The SA-MP
//! information query is specified by <https://open.mp/docs/tutorials/QueryMechanism>.

use crate::model::{Listed, Player, Server};
use serde::Deserialize;
use std::collections::HashSet;
use std::io;
use std::net::{SocketAddr, SocketAddrV4, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

#[derive(Deserialize)]
struct DirectoryEntry {
    ip: SocketAddrV4,
    hn: String,
    pc: usize,
    pm: usize,
    gm: String,
    la: String,
    pa: bool,
    vn: String,
    omp: bool,
}

/// Parse published previews without sending any traffic to listed addresses.
pub fn parse_master_list(body: &str) -> io::Result<Vec<Listed>> {
    let rows: Vec<serde_json::Value> = serde_json::from_str(body)?;
    let mut seen = HashSet::new();
    Ok(rows
        .into_iter()
        .filter_map(|row| serde_json::from_value::<DirectoryEntry>(row).ok())
        .filter(|entry| {
            let ip = entry.ip.ip();
            entry.ip.port() > 0
                && !entry.hn.trim().is_empty()
                && !ip.is_private()
                && !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_unspecified()
                && !ip.is_multicast()
                && !ip.is_broadcast()
                && seen.insert(entry.ip)
        })
        .map(|entry| {
            let mut server = Server::new("samp", &entry.ip.ip().to_string(), entry.ip.port());
            server.name = entry.hn;
            server.num_players = entry.pc;
            server.max_players = (entry.pm > 0).then_some(entry.pm);
            server.password = entry.pa;
            server.listed = true;
            server.mod_name = if entry.omp { "open.mp" } else { "SA-MP" }.into();
            server.rules.insert("version".into(), entry.vn);
            set_mode_and_language(&mut server, entry.gm, entry.la);
            Listed {
                address: server.address(),
                preview: Some(server),
            }
        })
        .collect())
}

/// Download the published directory in one HTTPS request.
pub fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
    let url =
        url::Url::parse(url).map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    if url.scheme() != "https" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected an HTTPS directory",
        ));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .build()
        .into();
    let body = agent
        .get(url.as_str())
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(4 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    parse_master_list(&body)
}

/// Read the information response from a single SA-MP-compatible server.
pub fn status(
    game: &str,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    let address = resolve(host, port)?;
    let mut packet = [0; 4096];
    let (payload, elapsed) = query(address, b'i', timeout, &mut packet)?;
    Ok((parse_status(game, host, port, payload)?, elapsed))
}

/// Fetch players on demand. Some servers only answer the basic client query.
/// Reserve half the timeout for that fallback and keep both queries out of pings.
pub fn players(host: &str, port: u16, timeout: Duration) -> io::Result<Vec<Player>> {
    let address = resolve(host, port)?;
    let mut packet = vec![0; 65535];
    let started = Instant::now();
    query(address, b'd', timeout / 2, &mut packet)
        .and_then(|(payload, _)| parse_players(payload, true))
        .or_else(|err| {
            let remaining = timeout.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                return Err(err);
            }
            let (payload, _) = query(address, b'c', remaining, &mut packet)?;
            parse_players(payload, false)
        })
}

fn parse_players(mut payload: &[u8], detailed: bool) -> io::Result<Vec<Player>> {
    let count = u16::from_le_bytes(read_bytes(&mut payload)?);
    let mut players = Vec::new();
    for _ in 0..count {
        if detailed {
            let [_id] = read_bytes(&mut payload)?;
        }
        let [len] = read_bytes(&mut payload)?;
        let (name, rest) = payload
            .split_at_checked(len.into())
            .ok_or_else(|| invalid("truncated SA-MP player name"))?;
        payload = rest;
        let score = i32::from_le_bytes(read_bytes(&mut payload)?);
        let ping = if detailed {
            Some(u32::from_le_bytes(read_bytes(&mut payload)?))
        } else {
            None
        };
        players.push(Player {
            name: crate::text::decode(name),
            score,
            ping,
            time_secs: None,
        });
    }
    if !payload.is_empty() {
        return Err(invalid("unexpected trailing SA-MP player data"));
    }
    Ok(players)
}

fn resolve(host: &str, port: u16) -> io::Result<SocketAddrV4> {
    (host, port)
        .to_socket_addrs()?
        .find_map(|address| match address {
            SocketAddr::V4(address) => Some(address),
            SocketAddr::V6(_) => None,
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::AddrNotAvailable,
                "SA-MP requires an IPv4 address",
            )
        })
}

fn query(
    address: SocketAddrV4,
    opcode: u8,
    timeout: Duration,
    packet: &mut [u8],
) -> io::Result<(&[u8], Duration)> {
    let mut request = *b"SAMP\0\0\0\0\0\0\0";
    request[4..8].copy_from_slice(&address.ip().octets());
    request[8..10].copy_from_slice(&address.port().to_le_bytes());
    request[10] = opcode;
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    socket.connect(address)?;
    let started = Instant::now();
    socket.send(&request)?;

    let size = socket.recv(packet)?;
    let elapsed = started.elapsed();
    let payload = packet[..size]
        .strip_prefix(&request)
        .ok_or_else(|| invalid("invalid SA-MP response header"))?;
    Ok((payload, elapsed))
}

fn parse_status(game: &str, host: &str, port: u16, mut payload: &[u8]) -> io::Result<Server> {
    let [password, count_low, count_high, max_low, max_high] = read_bytes(&mut payload)?;
    if password > 1 {
        return Err(invalid("invalid SA-MP password flag"));
    }
    let mut server = Server::new(game, host, port);
    server.name = read_string(&mut payload)?;
    let mode = read_string(&mut payload)?;
    let language = read_string(&mut payload)?;
    set_mode_and_language(&mut server, mode, language);
    server.num_players = u16::from_le_bytes([count_low, count_high]).into();
    let max = u16::from_le_bytes([max_low, max_high]);
    server.max_players = (max > 0).then_some(max.into());
    server.password = password == 1;
    server.online = true;
    Ok(server)
}

fn read_bytes<const N: usize>(payload: &mut &[u8]) -> io::Result<[u8; N]> {
    let (bytes, rest) = payload
        .split_first_chunk::<N>()
        .ok_or_else(|| invalid("truncated SA-MP response"))?;
    *payload = rest;
    Ok(*bytes)
}

fn read_string(payload: &mut &[u8]) -> io::Result<String> {
    let len = u32::from_le_bytes(read_bytes(payload)?) as usize;
    let (bytes, rest) = payload
        .split_at_checked(len)
        .ok_or_else(|| invalid("invalid SA-MP information string length"))?;
    *payload = rest;
    Ok(crate::text::decode(bytes))
}

fn set_mode_and_language(server: &mut Server, mode: String, language: String) {
    server.game_type = mode.clone();
    server.rules.insert("gametype".into(), mode);
    server.rules.insert("language".into(), language);
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
