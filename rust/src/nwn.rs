//! Neverwinter Nights UDP status, following [Skywing's master server](https://github.com/SkywingvL/nwn2dev-public/blob/b3bd8afd9a9f6c5e29b62654ff72257701240d14/NWNMasterServer/NWMasterServer.cs).
//! The 0xfd info marker distinguishes NWN1 from NWN2 (0xfc). Some servers
//! supporting Enhanced Edition also answer this protocol. Exclude only
//! explicit edition mismatches. Missing build data is common on old servers.

use std::io;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

use crate::{
    catalog::Game,
    model::{Listed, Server},
    text::decode,
};

/// Beamdog's public Enhanced Edition feed (2026-12-14).
/// A directory preview does not imply a successful direct UDP query.
#[derive(serde::Deserialize)]
struct Session {
    host: std::net::Ipv4Addr,
    port: u16,
    session_name: String,
    module_name: String,
    current_players: usize,
    max_players: usize,
    passworded: bool,
    build: String,
    game_type: u16,
}

fn directory(body: &str) -> io::Result<Vec<Listed>> {
    let rows: Vec<serde_json::Value> = serde_json::from_str(body)?;
    let mut seen = std::collections::HashSet::new();
    let mut servers = Vec::new();
    for row in rows {
        let Ok(session) = serde_json::from_value::<Session>(row) else {
            continue;
        };
        let ip = session.host;
        if session.port == 0
            || ip.octets()[0] == 0
            || ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || ip.is_multicast()
            || ip.octets()[0] >= 240
            || matches!(ip.octets(), [100, 64..=127, _, _])
            || !seen.insert((ip, session.port))
        {
            continue;
        }
        let mut server = Server::new("nwnee", &ip.to_string(), session.port);
        server.listed = true;
        server.name = session.session_name;
        server.map = session.module_name;
        server.password = session.passworded;
        server.num_players = session.current_players;
        server.max_players = Some(session.max_players);
        server.game_type = session.game_type.to_string();
        server.rules.insert("build".into(), session.build);
        servers.push(Listed {
            address: server.address(),
            preview: Some(server),
        });
    }
    Ok(servers)
}

pub(crate) fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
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
        .limit(4 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    directory(&body)
}

fn short_string(bytes: &[u8]) -> Option<String> {
    let (&len, data) = bytes.split_first()?;
    Some(decode(data.get(..usize::from(len))?))
}

pub(crate) fn info(packet: &[u8], server: &mut Server) -> Option<()> {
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

pub(crate) fn description(packet: &[u8], server: &mut Server) -> Option<()> {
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

pub(crate) fn name(packet: &[u8]) -> Option<String> {
    let data = packet.strip_prefix(b"BNERU")?;
    if *data.get(2)? != 0 {
        return None;
    }
    short_string(data.get(3..)?)
}

pub(crate) fn request(command: &[u8; 4], port: u16) -> [u8; 6] {
    let [lo, hi] = port.to_le_bytes();
    let [a, b, c, d] = *command;
    [a, b, c, d, lo, hi]
}

pub(crate) fn search_request(port: u16) -> [u8; 7] {
    let [a, b, c, d, lo, hi] = request(b"BNES", port);
    // Enum type 0 is echoed in the BNER response.
    [a, b, c, d, lo, hi, 0]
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
    let local_port = socket.local_addr()?.port();
    let start = Instant::now();
    socket.send(&request(b"BNXI", local_port))?;
    if details {
        socket.send(&search_request(local_port))?;
        socket.send(&request(b"BNDS", local_port))?;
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
        } else if let Some(name) = name(packet) {
            server.name = name;
        } else if !described {
            described = description(packet, &mut server).is_some();
        }
        if ping.is_some() && (!details || (described && !server.name.is_empty())) {
            break;
        }
    }
    let ping =
        ping.ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "no NWN1 server info"))?;
    // Beamdog's Enhanced Edition directory listed builds 8186 and 8193 on
    // 2026-12-27. Classic 1.69 reports 8109 (see the LAN discovery check).
    // Wait for the complete exchange: BNDR can arrive before BNXR.
    if matches!(
        (server.game.as_str(), server.rule("build")),
        ("ase-neverwinter-nights", Some("8186" | "8193")) | ("nwnee", Some("8109"))
    ) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "server reports a different Neverwinter Nights edition",
        ));
    }
    if server.name.is_empty() {
        server.name.clone_from(&server.map);
    }
    Ok((server, ping))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beamdog_lists_unique_public_sessions_for_enhanced_edition_only() {
        let session = serde_json::json!({
            "host":"192.0.2.1", "port":5121, "session_name":"World",
            "module_name":"Test", "current_players":3, "max_players":64,
            "passworded":true, "build":"8193", "game_type":9
        });
        let mut rows = vec![session.clone(), session.clone(), serde_json::Value::Null];
        for (host, port) in [
            ("192.0.2.1", 5122),
            ("10.0.0.1", 5121),
            ("localhost", 5121),
            ("127.0.0.1", 5121),
            ("192.0.2.2", 0),
            ("192.0.2.2", 65536),
        ] {
            let mut row = session.clone();
            row["host"] = host.into();
            row["port"] = port.into();
            rows.push(row);
        }
        let list = directory(&serde_json::to_string(&rows).unwrap()).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].address, "192.0.2.1:5122");
        let s = list[0].preview.as_ref().unwrap();
        assert_eq!(s.game, "nwnee");
        assert!(s.listed && !s.online && s.password && s.ping.is_none());
        assert_eq!(s.name, "World");
        assert_eq!(s.map, "Test");
        assert_eq!(s.rules["build"], "8193");
        assert_eq!((s.num_players, s.max_players), (3, Some(64)));
        assert_eq!(s.join_address(), "192.0.2.1:5121");
        assert!(directory("{}").is_err());
        assert!(matches!(
            crate::catalog::game("ase-neverwinter-nights").unwrap().masters.as_slice(),
            [crate::catalog::Master::Networks333 { gamename, .. }, crate::catalog::Master::HttpList { url }] if gamename == "nwn" && url == "https://openase.org/servers/nwn.txt"
        ));
    }

    #[test]
    fn nordock_example_uses_the_classic_game_port_only() {
        // https://victoriannordock.com/2022/02/06/victorian-nordock-enhanced-edition/
        // Live BNDR on 2026-12-28: 5121 reports 8109, 5122 reports 8193.
        let classic = crate::catalog::game("ase-neverwinter-nights").unwrap();
        let address = classic.example_server.as_deref().unwrap();
        let (host, port) = crate::quake3::parse_address(address, classic.default_port).unwrap();
        assert_eq!((host.as_str(), port), ("victoriannordock.com", 5121));
        assert!(
            crate::catalog::game("nwnee")
                .unwrap()
                .example_server
                .is_none()
        );
        assert!(
            include_str!("../../docs/servers/nwn.txt")
                .lines()
                .any(|entry| entry == address)
        );
    }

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
        for (id, build, compatible) in [
            ("nwnee", Some("8186"), true),
            ("nwnee", Some("8109"), false),
            ("ase-neverwinter-nights", Some("8109"), true),
            ("ase-neverwinter-nights", Some("8186"), false),
            ("ase-neverwinter-nights", Some("8193"), false),
            ("ase-neverwinter-nights", None, true),
            ("nwnee", None, true),
        ] {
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
                        if let Some(build) = build {
                            let mut desc = DESC.to_vec();
                            desc[18..22].copy_from_slice(build.as_bytes());
                            socket.send_to(&desc, peer).unwrap();
                            socket.send_to(b"BNERU\x01\x14\0\x04Caf\xe9", peer).unwrap();
                        }
                        socket.send_to(INFO, peer).unwrap();
                    }
                }
            });
            let result = query(
                Server::new(id, "127.0.0.1", port),
                Duration::from_millis(500),
                true,
            );
            worker.join().unwrap();
            if !compatible {
                assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);
                continue;
            }
            let (s, _) = result.unwrap();
            assert!(s.online && s.password);
            assert_eq!(s.join_port, port);
            assert_eq!((s.num_players, s.max_players), (5, Some(96)));
            assert_eq!(s.map, "Test");
            if let Some(build) = build {
                assert_eq!(s.name, "Café");
                assert_eq!(s.rules["build"], build);
                assert_eq!(s.game_type, "7");
            } else {
                assert_eq!(s.name, "Test");
                assert!(!s.rules.contains_key("build"));
            }
        }
    }
}
