//! DirectPlay 4 session enumeration for an explicitly specified IPv4 host.
//! The request travels over UDP; the host connects back over TCP.
//! <https://learn.microsoft.com/en-us/openspecs/windows_protocols/mc-dpl4cs/24b0e20f-57b1-4566-bc29-fa563d6c209b>

use crate::{catalog::Game, model::Server};
use std::{
    io::{self, Read},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    thread,
    time::{Duration, Instant},
};

/// Standard DirectPlay 4 enumeration port.
pub const PORT: u16 = 47624;

const SESSION_PORTS: std::ops::RangeInclusive<u16> = 2300..=2400;
const REMOTE_TOKEN: u32 = 0xfab0_0000;
const SIZE_MASK: u32 = 0x000f_ffff;
const SERVICE_HEADER_SIZE: usize = 20;
const REPLY_FIXED_SIZE: usize = 112;
const MAX_REPLY_SIZE: usize = 64 * 1024;
const POLL_INTERVAL: Duration = Duration::from_millis(5);

/// GUID structs encode the first three fields in little endian on the wire.
pub(crate) fn application_guid(input: &str) -> io::Result<[u8; 16]> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid DirectPlay application GUID",
        )
    };
    let bytes = input.as_bytes();
    if bytes.len() != 36 || ![8, 13, 18, 23].into_iter().all(|i| bytes[i] == b'-') {
        return Err(invalid());
    }
    let digits: Vec<_> = bytes.iter().copied().filter(|&b| b != b'-').collect();
    if digits.len() != 32 || !digits.iter().all(u8::is_ascii_hexdigit) {
        return Err(invalid());
    }
    let mut guid = [0; 16];
    for (out, pair) in guid.iter_mut().zip(digits.as_chunks::<2>().0) {
        let hex = std::str::from_utf8(pair).map_err(|_| invalid())?;
        *out = u8::from_str_radix(hex, 16).map_err(|_| invalid())?;
    }
    guid[..4].reverse();
    guid[4..6].reverse();
    guid[6..8].reverse();
    Ok(guid)
}

fn request(guid: [u8; 16], callback_port: u16) -> [u8; 52] {
    let mut packet = [0; 52];
    packet[..4].copy_from_slice(&(REMOTE_TOKEN | 52).to_le_bytes());
    packet[4..6].copy_from_slice(&2u16.to_le_bytes()); // AF_INET
    packet[6..8].copy_from_slice(&callback_port.to_be_bytes());
    packet[20..24].copy_from_slice(b"play");
    packet[24..26].copy_from_slice(&2u16.to_le_bytes()); // EnumSessions
    packet[26..28].copy_from_slice(&14u16.to_le_bytes());
    packet[28..44].copy_from_slice(&guid);
    packet[48..52].copy_from_slice(&2u32.to_le_bytes()); // DPENUMSESSIONS_ALL
    packet
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn read_u32(packet: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(packet[offset..offset + 4].try_into().unwrap())
}

fn frame_size(prefix: &[u8]) -> io::Result<usize> {
    let header = read_u32(prefix, 0);
    let size = (header & SIZE_MASK) as usize;
    if header & !SIZE_MASK != REMOTE_TOKEN || !(REPLY_FIXED_SIZE..=MAX_REPLY_SIZE).contains(&size) {
        return Err(invalid("invalid DirectPlay message header"));
    }
    Ok(size)
}

fn parse_reply(guid: [u8; 16], packet: &[u8], mut server: Server) -> io::Result<Server> {
    if packet.len() < REPLY_FIXED_SIZE
        || packet.len() != frame_size(packet)?
        || packet[4..6] != 2u16.to_le_bytes()
        || packet[20..26] != *b"play\x01\x00"
        || read_u32(packet, 28) != 80
        || packet[52..68] != guid
    {
        return Err(invalid("unexpected DirectPlay session response"));
    }

    let join_port = u16::from_be_bytes([packet[6], packet[7]]);
    if !SESSION_PORTS.contains(&join_port) {
        return Err(invalid("invalid DirectPlay session port"));
    }

    // The sample in MS-MC-DPL4CS §4.2 reports 92 here. It measures from
    // the 'play' envelope and excludes the 20-byte service-provider header.
    let offset = read_u32(packet, 108) as usize;
    if offset != 0 {
        let name_bytes = SERVICE_HEADER_SIZE
            .checked_add(offset)
            .filter(|&start| start >= REPLY_FIXED_SIZE && start < packet.len())
            .and_then(|start| packet.get(start..))
            .ok_or_else(|| invalid("invalid DirectPlay session name offset"))?;
        let mut words = name_bytes
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes);
        let mut name = Vec::new();
        loop {
            match words.next() {
                Some(0) => break,
                Some(word) => name.push(word),
                None => return Err(invalid("unterminated DirectPlay session name")),
            }
        }
        server.name = String::from_utf16_lossy(&name);
    }

    let max_players = read_u32(packet, 68) as usize;
    server.num_players = read_u32(packet, 72) as usize;
    server.max_players = (max_players != 0).then_some(max_players);
    server.password = read_u32(packet, 32) & 0x400 != 0; // DPSESSION_PASSWORDREQUIRED
    server.join_port = join_port;
    server.online = true;
    Ok(server)
}

fn remaining(started: Instant, timeout: Duration) -> io::Result<Duration> {
    timeout
        .checked_sub(started.elapsed())
        .filter(|wait| !wait.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "DirectPlay enumeration timed out"))
}

fn read_frame(stream: &mut TcpStream, started: Instant, timeout: Duration) -> io::Result<Vec<u8>> {
    // Recalculate the deadline per read so partial messages cannot extend it.
    let mut read = |mut buffer: &mut [u8]| -> io::Result<()> {
        while !buffer.is_empty() {
            stream.set_read_timeout(Some(remaining(started, timeout)?))?;
            match stream.read(buffer) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(count) => buffer = &mut buffer[count..],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    };
    let mut prefix = [0; 4];
    read(&mut prefix)?;
    let mut packet = vec![0; frame_size(&prefix)?];
    packet[..4].copy_from_slice(&prefix);
    read(&mut packet[4..])?;
    Ok(packet)
}

/// Retrieve the first matching session advertised by the given IPv4 host.
pub fn status(
    game: &Game,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    let guid = application_guid(&game.directplay_guid)?;
    let target = (host, port)
        .to_socket_addrs()?
        .find_map(|address| match address {
            SocketAddr::V4(address)
                if !address.ip().is_unspecified()
                    && !address.ip().is_multicast()
                    && *address.ip() != Ipv4Addr::BROADCAST =>
            {
                Some(address)
            }
            _ => None,
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no unicast IPv4 address"))?;
    let udp = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    udp.connect(target)?;
    let local_ip = udp.local_addr()?.ip();
    let mut callback_ports = SESSION_PORTS;
    let listener = callback_ports
        .find_map(|port| TcpListener::bind((local_ip, port)).ok())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::AddrInUse,
                "no DirectPlay callback port available",
            )
        })?;
    listener.set_nonblocking(true)?;
    udp.set_write_timeout(Some(timeout))?;

    let started = Instant::now();
    udp.send(&request(guid, listener.local_addr()?.port()))?;
    loop {
        let wait = remaining(started, timeout)?;
        match listener.accept() {
            Ok((mut stream, source)) if source.ip() == *target.ip() => {
                stream.set_nonblocking(false)?;
                if let Ok(packet) = read_frame(&mut stream, started, timeout)
                    && let Ok(server) =
                        parse_reply(guid, &packet, Server::new(&game.id, host, port))
                {
                    return Ok((server, started.elapsed()));
                }
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(wait.min(POLL_INTERVAL));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}
