//! Aliens vs. Predator 2 community master discovery (TCP 28900).
//!
//! The [AVPUNKNOWN operator](https://www.avpunknown.com/cgi-bin/YaBB.pl?num=1791281466/1#1)
//! documents the read-only `001` request. The live master sends a `100`
//! greeting and a `101` list with a decimal count and one IPv4 endpoint
//! per line. Fields are separated by 0x01 and frames end with 0x02.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddrV4, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

const END: u8 = 0x02;
const MAX_GREETING: u64 = 1024;
const MAX_LIST: u64 = 256 * 1024;

pub(crate) fn master_list(address: &str, timeout: Duration) -> io::Result<Vec<String>> {
    let target = address.to_socket_addrs()?.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, format!("cannot resolve {address}"))
    })?;
    let stream = TcpStream::connect_timeout(&target, timeout)?;
    let mut stream = BufReader::new(Reply {
        socket: stream,
        start: Instant::now(),
        timeout,
    });

    let greeting = read_frame(&mut stream, MAX_GREETING)?;
    if !greeting.starts_with(b"100\x01Ayl Master Server ") {
        return Err(invalid("unexpected AvP2 master greeting"));
    }
    let reply = stream.get_mut();
    reply.socket.set_write_timeout(Some(reply.remaining()?))?;
    reply.socket.write_all(b"001")?;
    let list = read_frame(&mut stream, MAX_LIST)?;
    parse_list(&list)
}

/// Share one time budget across the greeting, request and all TCP fragments.
struct Reply {
    socket: TcpStream,
    start: Instant,
    timeout: Duration,
}

impl Reply {
    fn remaining(&self) -> io::Result<Duration> {
        let left = self.timeout.saturating_sub(self.start.elapsed());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }
}

impl Read for Reply {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.socket.set_read_timeout(Some(self.remaining()?))?;
        self.socket.read(buf)
    }
}

fn read_frame(stream: &mut impl BufRead, limit: u64) -> io::Result<Vec<u8>> {
    let mut frame = Vec::new();
    stream.take(limit).read_until(END, &mut frame)?;
    if frame.pop() != Some(END) {
        return Err(invalid("incomplete or oversized AvP2 master frame"));
    }
    Ok(frame)
}

fn parse_list(frame: &[u8]) -> io::Result<Vec<String>> {
    let payload = std::str::from_utf8(frame)
        .ok()
        .and_then(|frame| frame.strip_prefix("101\x01"))
        .ok_or_else(|| invalid("unexpected AvP2 master list"))?;
    let (count, body) = payload
        .split_once('\x01')
        .ok_or_else(|| invalid("missing AvP2 master list count"))?;
    let count: usize = count
        .parse()
        .map_err(|_| invalid("invalid AvP2 master list count"))?;
    let addresses: Vec<_> = body
        .lines()
        .map(|line| {
            line.parse::<SocketAddrV4>()
                .ok()
                .filter(|address| address.port() != 0 && !address.ip().is_unspecified())
                .map(|address| address.to_string())
                .ok_or_else(|| invalid("invalid AvP2 master endpoint"))
        })
        .collect::<Result<_, _>>()?;
    if addresses.len() != count {
        return Err(invalid(
            "AvP2 master list count does not match the endpoints",
        ));
    }
    Ok(addresses)
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_avp2_master_list_is_valid() {
        assert!(parse_list(b"101\x010\x01").unwrap().is_empty());
    }

    #[test]
    fn incomplete_or_invalid_avp2_master_lists_fail() {
        assert!(read_frame(&mut &b"101\x010\x01"[..], MAX_LIST).is_err());
        assert!(read_frame(&mut &b"101\x010\x01\x02"[..], 4).is_err());
        assert!(parse_list(b"101\x012\x01192.0.2.1:27888\n").is_err());
        assert!(parse_list(b"101\x011\x01192.0.2.1:0\n").is_err());
        assert!(parse_list(b"101\x011\x01example.com:27888\n").is_err());
    }
}
