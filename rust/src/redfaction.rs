//! Red Faction (2001) tracker and game queries.
//! Packet layouts by Rafał Harabień and the rfgt2txt reference client:
//! <https://github.com/rafalh/dashfaction/blob/b2d61d9f66623b188907aae749c4c47c9e40ca25/common/include/common/rfproto.h>
//! <https://github.com/matmas/rfgt/blob/fecdd31dfd43c24e301be9991633053db0fd346b/rfgt2txt/Program.cs>

use crate::{catalog::Game, model::Server};
use std::io;
use std::net::{Ipv4Addr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

pub const STATUS_REQUEST: &[u8] = &[0; 4];
// Legacy clients append a pad byte outside the ten-byte tracker header.
const LIST_REQUEST: &[u8] = &[2, 6, 5, 0, 0, 0, 0, 0, 10, 0, 0];

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Red Faction packet")
}

fn connect(address: impl ToSocketAddrs, timeout: Duration) -> io::Result<UdpSocket> {
    let target = address
        .to_socket_addrs()?
        .find(|a| a.is_ipv4())
        .ok_or_else(|| io::Error::new(io::ErrorKind::AddrNotAvailable, "no IPv4 address"))?;
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect(target)?;
    socket.set_write_timeout(Some(timeout))?;
    socket.set_read_timeout(Some(timeout))?;
    Ok(socket)
}

/// Acknowledge every valid batch, including retransmissions and the terminator.
pub fn master_list(address: &str, timeout: Duration) -> io::Result<Vec<String>> {
    let socket = connect(address, timeout)?;
    let start = Instant::now();
    socket.send(LIST_REQUEST)?;
    let mut servers = std::collections::BTreeSet::new();
    let mut buf = [0; 2048];
    loop {
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        socket.set_read_timeout(Some(remaining))?;
        let n = socket.recv(&mut buf)?;
        let p = &buf[..n];
        if n < 10
            || !p.starts_with(&[2, 6])
            || p[3] != 0
            || usize::from(u16::from_le_bytes([p[8], p[9]])) != n
        {
            return Err(invalid());
        }
        match p[2] {
            6 if n >= 15 && n == 15 + 6 * usize::from(p[10]) => {
                // Addresses are in network byte order, unlike the header.
                for entry in p[15..].as_chunks::<6>().0 {
                    let ip = Ipv4Addr::new(entry[0], entry[1], entry[2], entry[3]);
                    let port = u16::from_be_bytes([entry[4], entry[5]]);
                    if port != 0 && !ip.is_unspecified() && !ip.is_multicast() && !ip.is_broadcast()
                    {
                        servers.insert(format!("{ip}:{port}"));
                    }
                }
            }
            7 if n == 10 => (),
            _ => return Err(invalid()),
        }
        let mut ack = [2, 6, 1, 0, 0, 0, 0, 0, 10, 0, 0];
        ack[4..8].copy_from_slice(&p[4..8]);
        socket.send(&ack)?;
        if p[2] == 7 {
            return Ok(servers.into_iter().collect());
        }
    }
}

fn string(data: &mut &[u8]) -> io::Result<String> {
    let end = data.iter().position(|&b| b == 0).ok_or_else(invalid)?;
    let value = crate::text::decode(&data[..end]);
    *data = &data[end + 1..];
    Ok(value)
}

/// Decode the base game fields. Community patches may append metadata after flags.
pub fn parse_status(game: &str, host: &str, port: u16, packet: &[u8]) -> io::Result<Server> {
    let [0, 1, lo, hi, version, payload @ ..] = packet else {
        return Err(invalid());
    };
    if usize::from(u16::from_le_bytes([*lo, *hi])) != packet.len() - 4 {
        return Err(invalid());
    }
    let mut server = Server::new(game, host, port);
    let mut data = payload;
    server.name = string(&mut data)?;
    let [mode, players, max, rest @ ..] = data else {
        return Err(invalid());
    };
    data = rest;
    server.game_type = match mode {
        0 => "Deathmatch".into(),
        1 => "Capture the Flag".into(),
        2 => "Team Deathmatch".into(),
        other => other.to_string(),
    };
    server.num_players = usize::from(*players);
    server.max_players = Some(usize::from(*max));
    server.map = string(&mut data)?;
    let modification = string(&mut data)?;
    let flags = *data.first().ok_or_else(invalid)?;
    server.password = flags & 4 != 0;
    server
        .rules
        .insert("dedicated".into(), (flags & 1).to_string());
    server.rules.insert("version".into(), version.to_string());
    if !modification.is_empty() {
        server.rules.insert("mod".into(), modification);
    }
    server.online = true;
    Ok(server)
}

pub fn status(
    game: &Game,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    let socket = connect((host, port), timeout)?;
    let start = Instant::now();
    socket.send(STATUS_REQUEST)?;
    let mut buf = [0; 65535];
    let n = socket.recv(&mut buf)?;
    let elapsed = start.elapsed();
    Ok((parse_status(&game.id, host, port, &buf[..n])?, elapsed))
}
