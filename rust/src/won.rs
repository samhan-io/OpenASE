//! WON2 retail GoldSrc directories. Unlike Steam's master query, the UDP
//! request uses a four-byte cursor before the game filter. The reply returns
//! the next cursor followed by IPv4 addresses with big-endian ports.
//! Verified against master2 and master3.won2.steamlessproject.nl on 2026-12-14.

use std::collections::HashSet;
use std::io;
use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

fn page(packet: &[u8]) -> io::Result<([u8; 4], &[[u8; 6]])> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid WON2 master page");
    let (cursor, body) = packet
        .strip_prefix(b"\xff\xff\xff\xfff\n")
        .and_then(|bytes| bytes.split_first_chunk::<4>())
        .ok_or_else(invalid)?;
    let (entries, tail) = body.as_chunks::<6>();
    if !tail.is_empty() {
        return Err(invalid());
    }
    Ok((*cursor, entries))
}

pub(crate) fn master_list(
    address: &str,
    folder: &str,
    timeout: Duration,
    limit: usize,
) -> io::Result<Vec<String>> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect(address)?;
    let mut request = b"1\0\0\0\0".to_vec();
    request.extend_from_slice(format!("\\gamedir\\{folder}\0").as_bytes());
    let mut data = [0; 65535];
    let mut cursors = HashSet::new();
    let mut seen = HashSet::new();
    let mut servers = Vec::new();
    let start = Instant::now();
    for _ in 0..32 {
        let left = timeout.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        socket.set_read_timeout(Some(left))?;
        socket.send(&request)?;
        let size = socket.recv(&mut data)?;
        let (next, entries) = page(&data[..size])?;
        for &[a, b, c, d, hi, lo] in entries {
            let ip = Ipv4Addr::new(a, b, c, d);
            let port = u16::from_be_bytes([hi, lo]);
            if port == 0
                || a == 0
                || a >= 224
                || ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || matches!((a, b), (100, 64..=127))
                || !seen.insert((ip, port))
            {
                continue;
            }
            servers.push(format!("{ip}:{port}"));
            if servers.len() >= limit.max(1) {
                return Ok(servers);
            }
        }
        if next == [0; 4] || !cursors.insert(next) {
            break;
        }
        request[1..5].copy_from_slice(&next);
    }
    Ok(servers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn won2_cursor_is_opaque_and_filter_survives_paging() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let timeout = Duration::from_secs(3);
        socket.set_read_timeout(Some(timeout)).unwrap();
        let address = socket.local_addr().unwrap().to_string();
        let worker = std::thread::spawn(move || {
            let mut buf = [0; 128];
            for (cursor, next, port) in [
                ([0; 4], [1, 2, 3, 4], 27015u16),
                ([1, 2, 3, 4], [0; 4], 27016),
            ] {
                let (n, peer) = socket.recv_from(&mut buf).unwrap();
                assert_eq!(
                    &buf[..n],
                    [b"1".as_slice(), &cursor, b"\\gamedir\\valve\0"].concat()
                );
                let mut answer = b"\xff\xff\xff\xfff\n".to_vec();
                answer.extend(next);
                for ip in [
                    [127, 0, 0, 1],
                    [10, 0, 0, 2],
                    [192, 0, 2, 1],
                    [192, 0, 2, 1],
                ] {
                    answer.extend(ip);
                    answer.extend(port.to_be_bytes());
                }
                socket.send_to(&answer, peer).unwrap();
            }
        });
        let list = master_list(&address, "valve", timeout, 100).unwrap();
        worker.join().unwrap();
        assert_eq!(list, ["192.0.2.1:27015", "192.0.2.1:27016"]);
    }

    #[test]
    fn empty_list_is_distinct_from_a_partial_or_wrong_reply() {
        assert!(page(b"\xff\xff\xff\xfff\n\0\0\0\0").unwrap().1.is_empty());
        assert!(page(b"\xff\xff\xff\xfff\n\0\0\0\0\x01").is_err());
        assert!(page(b"\xff\xff\xff\xffm\n\0\0\0\0").is_err());
    }
}
