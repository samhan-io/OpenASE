//! Descent 3 direct-IP status and the list used by the official online client.
//!
//! The list endpoint and packet format are documented in the Descent 3 source:
//! <https://github.com/DescentDevelopers/Descent3/blob/f5ba8c2379dbf955a4d1578a4988e2253221af5e/netcon/descent3onlineclient/dip_gametrack.h>
//! <https://github.com/DescentDevelopers/Descent3/blob/f5ba8c2379dbf955a4d1578a4988e2253221af5e/Descent3/multi.cpp>

use std::io;
use std::net::{ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use crate::catalog::Game;
use crate::model::Server;

/// Unreliable datagram, MP_GET_GAME_INFO, size, timestamp and multiplayer version 10.
pub const STATUS_REQUEST: &[u8] = &[1, 30, 11, 0, 0, 0, 0, 0, 10, 0, 0, 0];

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn take<'a>(data: &'a [u8], at: &mut usize, n: usize) -> io::Result<&'a [u8]> {
    let end = at
        .checked_add(n)
        .ok_or_else(|| invalid("status offset overflow"))?;
    let value = data
        .get(*at..end)
        .ok_or_else(|| invalid("truncated status"))?;
    *at = end;
    Ok(value)
}

fn read_string(data: &[u8], at: &mut usize) -> io::Result<String> {
    let len = take(data, at, 1)?[0] as usize;
    let raw = take(data, at, len)?;
    if len == 0 || raw.last() != Some(&0) || raw[..len - 1].contains(&0) {
        return Err(invalid("invalid status string"));
    }
    Ok(crate::text::decode(&raw[..len - 1]))
}

fn read_u16(data: &[u8], at: &mut usize) -> io::Result<u16> {
    let b = take(data, at, 2)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

/// Decode one MP_GAME_INFO response, using the queried address as join address.
pub fn parse_status(game: &str, host: &str, port: u16, packet: &[u8]) -> io::Result<Server> {
    if packet.len() < 4 || packet[0] != 1 || packet[1] != 31 {
        return Err(invalid("unexpected status header"));
    }
    let declared = u16::from_le_bytes([packet[2], packet[3]]) as usize;
    if declared != packet.len() - 1 {
        return Err(invalid("invalid status length"));
    }
    let mut at = 4;
    take(packet, &mut at, 16)?; // network_address is sent as a 16-byte C structure.
    let name = read_string(packet, &mut at)?;
    let filename = read_string(packet, &mut at)?;
    let map = read_string(packet, &mut at)?;
    let game_type = read_string(packet, &mut at)?;
    let level = read_u16(packet, &mut at)?;
    let players = read_u16(packet, &mut at)?;
    let max = read_u16(packet, &mut at)?;
    let timestamp = take(packet, &mut at, 4)?;
    if timestamp != [0, 0, 0, 0] {
        return Err(invalid("status timestamp mismatch"));
    }
    let flags = take(packet, &mut at, 4)?;
    let flags = u32::from_le_bytes(flags.try_into().unwrap());
    let dedicated = take(packet, &mut at, 1)?[0];
    let difficulty = take(packet, &mut at, 1)?[0];
    if at != packet.len() {
        return Err(invalid("unexpected status trailing data"));
    }
    let mut server = Server::new(game, host, port);
    server.online = true;
    server.name = name;
    server.map = map;
    server.game_type = game_type;
    server.num_players = players as usize;
    server.max_players = Some(max as usize);
    server.rules.insert("mission".into(), filename);
    server.rules.insert("level".into(), level.to_string());
    server.rules.insert("flags".into(), flags.to_string());
    server
        .rules
        .insert("dedicated".into(), dedicated.to_string());
    server
        .rules
        .insert("difficulty".into(), difficulty.to_string());
    Ok(server)
}

/// Query a direct-IP game port. Connected UDP accepts only the target's reply.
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
