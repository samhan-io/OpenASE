//! Freelancer DirectPlay enumeration. Wire format and host slot accounting:
//! <https://github.com/TheStarport/Freelancer-Open-Server/blob/b92a62657e3c4ff5990ef45f564edfca7abca8fe/FOS-ng/DirectplayServer/DPServer.cs>
//! Query type and GUID filter:
//! <https://github.com/utrack/dplay-go/blob/873104aa70fb69378e21e80a7f12205a1f7fcfba/parse.go>
use crate::{catalog::Game, model::Server};
use std::{
    io,
    net::{ToSocketAddrs, UdpSocket},
    time::{Duration, Instant},
};

/// Enum query with echoed payload 0x1230 and the Freelancer application GUID.
pub const STATUS_REQUEST: &[u8] = &[
    0, 2, 0x30, 0x12, 1, 0x26, 0xf0, 0x90, 0xa6, 0xf0, 0x26, 0x57, 0x4e, 0xac, 0xa0, 0xec, 0xf8,
    0x68, 0xe4, 0x8d, 0x21,
];

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Decode the fixed application description and its variable UTF-16 session name.
pub fn parse_status(game: &str, host: &str, port: u16, packet: &[u8]) -> io::Result<Server> {
    parse_session(game, host, port, packet, &STATUS_REQUEST[5..], true)
}

fn parse_session(
    game: &str,
    host: &str,
    port: u16,
    packet: &[u8],
    guid: &[u8],
    dedicated: bool,
) -> io::Result<Server> {
    if packet.len() < 92 || packet[..4] != [0, 3, 0x30, 0x12] || packet[76..92] != *guid {
        return Err(invalid("unexpected DirectPlay enum response"));
    }
    let field = |i: usize| u32::from_le_bytes(packet[i..i + 4].try_into().unwrap()) as usize;
    // DirectPlay offsets exclude the four-byte enumeration header.
    let body = &packet[4..];
    let section = |offset: usize, size: usize| {
        if offset < 88 || offset > body.len() || size > body.len() - offset {
            return Err(invalid("invalid enumeration data range"));
        }
        Ok(&body[offset..offset + size])
    };
    if field(12) != 80
        || !field(32).is_multiple_of(2)
        || field(24) == 0
        || ((dedicated || field(20) != 0) && field(20) < field(24))
    {
        return Err(invalid("invalid DirectPlay session description"));
    }
    let raw = section(field(28), field(32))?;
    if field(8) > 0 {
        section(field(4), field(8))?;
    }
    let mut words: Vec<_> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect();
    if words.last() == Some(&0) {
        words.pop();
    }
    let name = String::from_utf16(&words).map_err(|_| invalid("invalid UTF-16"))?;
    if name.trim().is_empty() || name.contains('\0') {
        return Err(invalid("invalid session name"));
    }
    // Peer sessions count the host as a player. Freelancer reserves a server slot.
    let reserved = usize::from(dedicated || field(16) & 1 != 0);
    Ok(Server {
        game: game.into(),
        host: host.into(),
        port,
        join_port: port,
        online: true,
        name,
        password: field(16) & 128 != 0,
        num_players: field(24) - reserved,
        max_players: (field(20) != 0).then(|| field(20) - reserved),
        ..Default::default()
    })
}

/// Query the game's UDP port directly.
pub fn status(
    game: &Game,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    let target = (host, port)
        .to_socket_addrs()?
        .find(|a| a.is_ipv4())
        .ok_or_else(|| invalid("no IPv4 address"))?;
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    socket.connect(target)?;
    let started = Instant::now();
    let mut request = STATUS_REQUEST.to_vec();
    let freelancer = game.protocol == crate::catalog::Protocol::Freelancer;
    if !freelancer {
        request[5..].copy_from_slice(&crate::directplay::application_guid(&game.directplay_guid)?);
    }
    socket.send(&request)?;
    let mut buf = [0; 65535];
    let len = socket.recv(&mut buf)?;
    let elapsed = started.elapsed();
    Ok((
        parse_session(&game.id, host, port, &buf[..len], &request[5..], freelancer)?,
        elapsed,
    ))
}

/// Extract the join links published by w0dk4 at
/// <https://flserver.de/topservers.php?timeframe=day> (2026-12-16).
/// The ranking reflects past activity. Only a UDP reply confirms availability.
pub fn parse_directory(html: &str) -> io::Result<Vec<String>> {
    let mut seen = std::collections::HashSet::new();
    let mut servers = Vec::new();
    for link in html.split("href=\"freelancer://").skip(1) {
        let Some((value, _)) = link.split_once('"') else {
            continue;
        };
        let Ok(addr) = value.parse::<std::net::SocketAddrV4>() else {
            continue;
        };
        let ip = addr.ip();
        // Never allow the external directory to redirect probes to local,
        // shared, reserved, documentation or benchmarking networks.
        if addr.port() == 0
            || ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || ip.is_documentation()
            || matches!(
                ip.octets(),
                [0 | 224..=255, ..]
                    | [100, 64..=127, ..]
                    | [192, 0, 0, _]
                    | [192, 88, 99, _]
                    | [198, 18..=19, ..]
            )
            || !seen.insert(addr)
        {
            continue;
        }
        servers.push(addr.to_string());
    }
    if servers.is_empty() {
        return Err(invalid("no public Freelancer links"));
    }
    Ok(servers)
}

/// Fetch a bounded snapshot of the public Freelancer activity ranking.
pub fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<String>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into();
    let html = agent
        .get(url)
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    parse_directory(&html)
}
