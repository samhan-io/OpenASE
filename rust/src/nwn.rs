//! Neverwinter Nights UDP status, following [Skywing's master server](https://github.com/SkywingvL/nwn2dev-public/blob/b3bd8afd9a9f6c5e29b62654ff72257701240d14/NWNMasterServer/NWMasterServer.cs).
//! The 0xfd info marker distinguishes NWN1 from NWN2 (0xfc). Some servers
//! supporting Enhanced Edition also answer this protocol. Preserve the build
//! reported by BNDR without inferring which clients can join.

use std::io;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

use crate::{catalog::Game, model::Server, text::decode};

fn short_string(bytes: &[u8]) -> Option<String> {
    let (&len, data) = bytes.split_first()?;
    Some(decode(data.get(..usize::from(len))?))
}

fn info(packet: &[u8], server: &mut Server) -> Option<()> {
    let data = packet.strip_prefix(b"BNXR")?;
    if *data.get(2)? != 0xfd {
        return None;
    }
    server.map = short_string(data.get(15..)?)?;
    server.password = data[3] != 0;
    server.num_players = data[6].into();
    server.max_players = Some(data[7].into());
    // Keep the externally reachable address even behind port translation.
    for (key, value) in [
        ("minlevel", data[4]),
        ("maxlevel", data[5]),
        ("localvault", data[8]),
        ("pvp", data[9]),
        ("playerpause", data[10]),
        ("oneparty", data[11]),
        ("elc", data[12]),
        ("ilr", data[13]),
        ("expansions", data[14]),
    ] {
        server.rules.insert(key.into(), value.to_string());
    }
    server.online = true;
    Some(())
}

fn description(packet: &[u8], server: &mut Server) -> Option<()> {
    // BNDR uses 32-bit byte lengths instead of the single byte in BNER/BNXR.
    let mut data = packet.strip_prefix(b"BNDR")?.get(2..)?;
    let mut field = || {
        let len = u32::from_le_bytes(data.split_off(..4)?.try_into().ok()?) as usize;
        Some(decode(data.split_off(..len)?))
    };
    let details = field()?;
    let module = field()?;
    let build = field()?;
    server.game_type = u16::from_le_bytes(*data.first_chunk()?).to_string();
    for (key, value) in [
        ("description", details),
        ("module_description", module),
        ("build", build),
    ] {
        if !value.is_empty() {
            server.rules.insert(key.into(), value);
        }
    }
    Some(())
}

/// Request the three independent replies under one timeout. Only BNXR is
/// required for status and its round trip alone contributes to the ping.
pub fn status(
    game: &Game,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    query(Server::new(&game.id, host, port), timeout, true)
}

/// Additional ping samples need only the short server-info response.
pub(crate) fn ping(game: &Game, host: &str, port: u16, timeout: Duration) -> io::Result<Duration> {
    query(Server::new(&game.id, host, port), timeout, false).map(|(_, rtt)| rtt)
}

fn query(mut server: Server, timeout: Duration, details: bool) -> io::Result<(Server, Duration)> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect((server.host.as_str(), server.port))?;
    let [lo, hi] = socket.local_addr()?.port().to_le_bytes();
    let start = Instant::now();
    let commands = [b"BNXI", b"BNES", b"BNDS"];
    for &command in &commands[..if details { 3 } else { 1 }] {
        let mut request = [0; 7];
        request[..4].copy_from_slice(command);
        request[4..6].copy_from_slice(&[lo, hi]);
        // BNES includes a one-byte correlation cookie, echoed in BNER.
        socket.send(&request[..if command == b"BNES" { 7 } else { 6 }])?;
    }
    let mut ping = None;
    let mut described = false;
    let mut buf = [0; 65535];
    for _ in 0..12 {
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            break;
        }
        socket.set_read_timeout(Some(remaining))?;
        let len = match socket.recv(&mut buf) {
            Ok(len) => len,
            Err(e)
                if ping.is_some()
                    || matches!(
                        e.kind(),
                        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                    ) =>
            {
                break;
            }
            Err(e) => return Err(e),
        };
        let packet = &buf[..len];
        if ping.is_none() && info(packet, &mut server).is_some() {
            ping = Some(start.elapsed());
        } else if packet.starts_with(b"BNERU") && packet.get(7) == Some(&0) {
            if let Some(name) = short_string(&packet[8..]) {
                server.name = name;
            }
        } else if !described {
            described = description(packet, &mut server).is_some();
        }
        if ping.is_some() && (!details || (described && !server.name.is_empty())) {
            break;
        }
    }
    let ping =
        ping.ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "no NWN1 server info"))?;
    if server.name.is_empty() {
        server.name.clone_from(&server.map);
    }
    Ok((server, ping))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: &[u8] = b"BNXR\x01\x14\xfd\x01\x01\x28\x05\x60\0\x01\0\0\0\0\x03\x04Test";
    const DESC: &[u8] = b"BNDR\x01\x14\0\0\0\0\0\0\0\0\x04\0\0\x008186\x07\0";

    #[test]
    fn ping_needs_only_a_server_info_reply() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let port = socket.local_addr().unwrap().port();
        let worker = std::thread::spawn(move || {
            let mut buf = [0; 16];
            let (n, peer) = socket.recv_from(&mut buf).unwrap();
            assert_eq!(n, 6);
            assert_eq!(&buf[..4], b"BNXI");
            socket.send_to(INFO, peer).unwrap();
        });
        let game = crate::catalog::game("ase-neverwinter-nights").unwrap();
        assert_eq!(game.protocol, crate::catalog::Protocol::Nwn);
        ping(game, "127.0.0.1", port, Duration::from_secs(2)).unwrap();
        worker.join().unwrap();
    }

    #[test]
    fn rejects_truncation_and_nwn2() {
        let mut server = Server::default();
        for i in 0..INFO.len() {
            assert!(info(&INFO[..i], &mut server).is_none());
        }
        for i in 0..DESC.len() {
            assert!(description(&DESC[..i], &mut server).is_none());
        }
        let mut other = INFO.to_vec();
        other[6] = 0xfc;
        assert!(info(&other, &mut server).is_none());
        assert!(!server.online);
    }

    #[test]
    fn reads_reordered_replies_and_tolerates_missing_metadata() {
        for complete in [true, false] {
            let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let port = socket.local_addr().unwrap().port();
            let worker = std::thread::spawn(move || {
                for command in [b"BNXI", b"BNES", b"BNDS"] {
                    let mut buf = [0; 16];
                    let (n, peer) = socket.recv_from(&mut buf).unwrap();
                    assert_eq!(&buf[..4], command);
                    assert_eq!(&buf[4..6], &peer.port().to_le_bytes());
                    assert_eq!(&buf[6..n], if command == b"BNES" { &[0][..] } else { &[] });
                    if command == b"BNDS" {
                        if complete {
                            socket.send_to(DESC, peer).unwrap();
                            socket.send_to(b"BNERU\x01\x14\0\x04Caf\xe9", peer).unwrap();
                        }
                        socket.send_to(INFO, peer).unwrap();
                    }
                }
            });
            let result = query(
                Server::new("nwn", "127.0.0.1", port),
                Duration::from_millis(500),
                true,
            );
            worker.join().unwrap();
            let (s, _) = result.unwrap();
            assert!(s.online && s.password);
            assert_eq!(s.join_port, port);
            assert_eq!((s.num_players, s.max_players), (5, Some(96)));
            assert_eq!(s.map, "Test");
            if complete {
                assert_eq!(s.name, "Café");
                assert_eq!(s.rules["build"], "8186");
                assert_eq!(s.game_type, "7");
            } else {
                assert_eq!(s.name, "Test");
                assert!(!s.rules.contains_key("build"));
            }
        }
    }
}
