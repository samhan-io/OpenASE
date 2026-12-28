//! Vice City: Multiplayer server directory and UDP status queries.
//!
//! Protocol details follow the VC:MP project wiki's Query Mechanism page.
//! The master-list `/servers/` JSON shape is documented by its wiki.

use std::{
    io,
    net::{SocketAddr, ToSocketAddrs, UdpSocket},
    time::{Duration, Instant},
};

use crate::model::Server;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Fetch an address-only VC:MP server list. Accepts the official `/servers/`
/// endpoint or compatible master-list URLs.
pub fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<String>> {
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
    let root: serde_json::Value = serde_json::from_str(&body).map_err(io::Error::other)?;
    if root.get("success").and_then(|v| v.as_bool()) != Some(true) {
        return Err(invalid("VC:MP master list did not report success"));
    }
    let rows = root
        .get("servers")
        .and_then(|v| v.as_array())
        .ok_or_else(|| invalid("missing VC:MP servers array"))?;
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for row in rows {
        let Some(ip) = row.get("ip").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(port) = row
            .get("port")
            .and_then(|v| v.as_u64())
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p != 0)
        else {
            continue;
        };
        if let Ok(ip) = ip.parse::<std::net::Ipv4Addr>()
            && !ip.is_private()
            && !ip.is_loopback()
            && !ip.is_link_local()
            && !ip.is_unspecified()
            && !ip.is_multicast()
            && !ip.is_broadcast()
            && seen.insert((ip, port))
        {
            out.push(format!("{ip}:{port}"));
        }
    }
    Ok(out)
}

fn parse_string(packet: &[u8], at: &mut usize) -> io::Result<String> {
    let len = packet
        .get(*at..*at + 4)
        .ok_or_else(|| invalid("truncated VC:MP string length"))?;
    *at += 4;
    let len = u32::from_le_bytes(len.try_into().unwrap()) as usize;
    if len > 500 {
        return Err(invalid("oversized VC:MP status string"));
    }
    let data = packet
        .get(*at..*at + len)
        .ok_or_else(|| invalid("truncated VC:MP string"))?;
    *at += len;
    Ok(crate::text::decode(data))
}

/// Parse a VC:MP `i` (server information) response.
pub fn parse_status(game: &str, host: &str, port: u16, packet: &[u8]) -> io::Result<Server> {
    if packet.len() < 28 || &packet[..4] != b"MP04" || packet[10] != b'i' {
        return Err(invalid("invalid VC:MP status header"));
    }
    let version = crate::text::decode(&packet[11..23])
        .trim_end_matches('\0')
        .to_owned();
    let password = packet[23] != 0;
    let players = u16::from_le_bytes([packet[24], packet[25]]) as usize;
    let max = u16::from_le_bytes([packet[26], packet[27]]) as usize;
    // The documented protocol permits 500 bytes of optional extra data.
    let mut server = Server::new(game, host, port);
    server.online = true;
    server.password = password;
    server.num_players = players;
    server.max_players = Some(max);
    if packet.len() > 28 {
        let extra_end = packet.len().min(528);
        let extra = &packet[..extra_end];
        let mut at = 28;
        server.name = parse_string(extra, &mut at)?;
        server.game_type = parse_string(extra, &mut at)?;
        server.map = parse_string(extra, &mut at)?;
    }
    server.rules.insert("version".into(), version);
    Ok(server)
}

/// Query VC:MP server information over UDP. The query uses the public
/// VC:MP/MP04 compatibility header and the server's advertised game port.
pub fn status(
    game: &str,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    let mut packet = [0; 4096];
    let (len, elapsed) = query(host, port, b'i', timeout, &mut packet)?;
    Ok((parse_status(game, host, port, &packet[..len])?, elapsed))
}

/// Use the same endpoint and query header for information and player lists.
fn query(
    host: &str,
    port: u16,
    opcode: u8,
    timeout: Duration,
    packet: &mut [u8],
) -> io::Result<(usize, Duration)> {
    let target: SocketAddr = (host, port)
        .to_socket_addrs()?
        .find(|a| a.is_ipv4())
        .ok_or_else(|| invalid("no IPv4 address"))?;
    let ip = match target.ip() {
        std::net::IpAddr::V4(ip) => ip.octets(),
        _ => unreachable!(),
    };
    let mut request = Vec::with_capacity(11);
    request.extend_from_slice(b"VCMP");
    request.extend_from_slice(&ip);
    request.extend_from_slice(&port.to_le_bytes());
    request.push(opcode);
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    socket.connect(target)?;
    let start = Instant::now();
    socket.send(&request)?;
    let len = socket.recv(packet)?;
    if len < 11
        || &packet[..4] != b"MP04"
        || packet[10] != opcode
        || (opcode == b'c' && packet[4..10] != request[4..10])
    {
        return Err(invalid("invalid VC:MP response header"));
    }
    Ok((len, start.elapsed()))
}

/// Request the names listed by a VC:MP server. Scores and pings are not
/// included in the documented `c` response.
pub fn players(host: &str, port: u16, timeout: Duration) -> io::Result<Vec<crate::model::Player>> {
    let mut buf = vec![0; 65535];
    let (len, _) = query(host, port, b'c', timeout, &mut buf)?;
    let packet = &buf[..len];
    if len < 13 {
        return Err(invalid("truncated VC:MP player count"));
    }
    let count = u16::from_le_bytes([packet[11], packet[12]]) as usize;
    let mut at = 13;
    let mut players = Vec::new();
    for _ in 0..count {
        let size = *packet
            .get(at)
            .ok_or_else(|| invalid("truncated VC:MP player length"))? as usize;
        at += 1;
        let name = packet
            .get(at..at + size)
            .ok_or_else(|| invalid("truncated VC:MP player name"))?;
        at += size;
        players.push(crate::model::Player {
            name: crate::text::decode(name),
            ..Default::default()
        });
    }
    Ok(players)
}
