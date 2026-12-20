//! Tesseract protocol 2. See the [client ping](https://github.com/metasolders-lab/Tesseract/blob/aa942cee76ce333838b990ed2ecdea1a6ed97c15/src/engine/serverbrowser.cpp#L417)
//! and [server reply](https://github.com/metasolders-lab/Tesseract/blob/aa942cee76ce333838b990ed2ecdea1a6ed97c15/src/game/server.cpp#L3707).
//! The master returns console commands. Only read literal IPv4 endpoints.

use crate::model::Server;
use std::collections::BTreeSet;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Tesseract reply")
}

fn addresses(data: &[u8]) -> io::Result<Vec<String>> {
    let mut servers = BTreeSet::new();
    for line in std::str::from_utf8(data).map_err(|_| invalid())?.lines() {
        let mut words = line.split_ascii_whitespace();
        if words.next() != Some("addserver") {
            continue;
        }
        let Some(ip) = words.next().and_then(|s| s.parse::<Ipv4Addr>().ok()) else {
            continue;
        };
        let Some(port) = words.next().and_then(|s| s.parse::<u16>().ok()) else {
            continue;
        };
        if port == 0
            || words.next().is_some()
            || ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || ip.is_multicast()
            || ip.is_broadcast()
            || ip.is_unspecified()
        {
            continue;
        }
        servers.insert(format!("{ip}:{port}"));
    }
    if servers.is_empty() && !data.is_empty() {
        return Err(invalid());
    }
    Ok(servers.into_iter().collect())
}

pub(crate) fn master_list(address: &str, timeout: Duration) -> io::Result<Vec<String>> {
    let addr = address
        .to_socket_addrs()?
        .find(|a| a.is_ipv4())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no IPv4 master address"))?;
    let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_write_timeout(Some(timeout))?;
    stream.write_all(b"list\n")?;
    let start = Instant::now();
    let mut data = Vec::new();
    let mut buf = [0; 4096];
    loop {
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        stream.set_read_timeout(Some(remaining))?;
        let n = stream.read(&mut buf)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let chunk = &buf[..n];
        let end = chunk.iter().position(|&b| b == 0);
        data.extend_from_slice(&chunk[..end.unwrap_or(n)]);
        if data.len() > 256 * 1024 {
            return Err(invalid());
        }
        if end.is_some() {
            return addresses(&data);
        }
    }
}

// Cube integers use signed bytes, with two escape values for longer numbers.
fn take<const N: usize>(data: &mut &[u8]) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    data.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn number(data: &mut &[u8]) -> io::Result<i32> {
    let b = take::<1>(data)?[0];
    Ok(match b {
        0x80 => i16::from_le_bytes(take(data)?) as i32,
        0x81 => i32::from_le_bytes(take(data)?),
        _ => i32::from(b as i8),
    })
}

// Cube's single-byte character set differs from Latin-1. Code points from
// https://github.com/metasolders-lab/Tesseract/blob/aa942cee76ce333838b990ed2ecdea1a6ed97c15/src/shared/stream.cpp#L59
fn character(byte: u8) -> char {
    match byte {
        32..=126 => char::from(byte),
        0..=31 => " ÀÁÂÃÄÅÆÇ     ÈÉÊËÌÍÎÏÑÒÓÔÕÖØÙÚÛ".chars().nth(byte as usize).unwrap_or(' '),
        _ => "ÜÝßàáâãäåæçèéêëìíîïñòóôõöøùúûüýÿĄąĆćČčĎďĘęĚěĞğİıŁłŃńŇňŐőŒœŘřŚśŞşŠšŤťŮůŰűŸŹźŻżŽžЄБГДЖЗИЙЛПУФЦЧШЩЪЫЬЭЮЯбвгджзийклмнптфцчшщъыьэюяєҐґ".chars().nth((byte-127) as usize).unwrap_or(char::REPLACEMENT_CHARACTER),
    }
}

fn string(data: &mut &[u8]) -> io::Result<String> {
    let mut out = String::new();
    loop {
        match number(data)? {
            0 => return Ok(out),
            12 => {
                number(data)?;
            } // in-band color selector
            n @ -128..=255 => out.push(character(n as u8)),
            _ => return Err(invalid()),
        }
    }
}

fn parse(mut s: Server, mut data: &[u8]) -> io::Result<Server> {
    // The response echoes the nonzero request integer without the FF prefix.
    if number(&mut data)? != 42 || number(&mut data)? != 2 {
        return Err(invalid());
    }
    let players = number(&mut data)?;
    let capacity = number(&mut data)?;
    let attrs = number(&mut data)?;
    if !(0..=capacity).contains(&players)
        || !(1..=65535).contains(&capacity)
        || !matches!(attrs, 3 | 5)
    {
        return Err(invalid());
    }
    s.num_players = players as usize;
    s.max_players = Some(capacity as usize);
    s.game_type = number(&mut data)?.to_string();
    s.rules
        .insert("seconds_left".into(), number(&mut data)?.to_string());
    let access = number(&mut data)?;
    if !(-1..=4).contains(&access) {
        return Err(invalid());
    }
    s.password = access == 4;
    s.rules.insert("mastermode".into(), access.to_string());
    if attrs == 5 {
        s.rules
            .insert("paused".into(), number(&mut data)?.to_string());
        s.rules
            .insert("gamespeed".into(), number(&mut data)?.to_string());
    }
    s.map = string(&mut data)?;
    s.name = string(&mut data)?;
    if !data.is_empty() {
        return Err(invalid());
    }
    s.online = true;
    Ok(s)
}

pub(crate) fn status(host: &str, port: u16, timeout: Duration) -> io::Result<(Server, Duration)> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect((host, port))?;
    socket.set_read_timeout(Some(timeout))?;
    let mut buf = [0; 4096];
    let start = Instant::now();
    socket.send(b"\xff\xff\x2a")?;
    let n = socket.recv(&mut buf)?;
    let rtt = start.elapsed();
    let server = parse(Server::new("tesseract", host, port), &buf[..n])?;
    Ok((server, rtt))
}
