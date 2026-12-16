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
    if packet.len() < 92
        || packet[..4] != [0, 3, 0x30, 0x12]
        || packet[76..92] != STATUS_REQUEST[5..]
    {
        return Err(invalid("unexpected Freelancer enum response"));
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
    if field(12) != 80 || !field(32).is_multiple_of(2) || field(24) == 0 || field(20) < field(24) {
        return Err(invalid("invalid Freelancer session description"));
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
    Ok(Server {
        game: game.into(),
        host: host.into(),
        port,
        join_port: port,
        online: true,
        name,
        password: field(16) & 128 != 0,
        // Both counts include the dedicated server itself.
        num_players: field(24) - 1,
        max_players: Some(field(20) - 1),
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
    socket.send(STATUS_REQUEST)?;
    let mut buf = [0; 65535];
    let len = socket.recv(&mut buf)?;
    let elapsed = started.elapsed();
    Ok((parse_status(&game.id, host, port, &buf[..len])?, elapsed))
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
