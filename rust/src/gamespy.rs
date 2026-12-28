//! GameSpy (version 0/1) support, used by Unreal Tournament 99.
//!
//! Masters speak a text protocol over TCP: the master sends
//! `\basic\\secure\XXXXXX`, the client answers with a `\validate\` key derived
//! from the game's secret key, then requests `\list\\gamename\ut\final\`.
//! Servers answer `\status\` over UDP with backslash-delimited key/values,
//! possibly split across packets and ended by `\final\`.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use crate::model::{Player, Server, parse_count};

/// Compute the `\validate\` answer to a master's `\secure\` challenge.
pub fn gsseckey(secure: &[u8], key: &[u8]) -> String {
    let mut table: [u8; 256] = std::array::from_fn(|i| i as u8);
    let mut a: u8 = 0;
    for i in 0..256 {
        a = a.wrapping_add(table[i]).wrapping_add(key[i % key.len()]);
        table.swap(a as usize, i);
    }

    let (mut a, mut b): (u8, u8) = (0, 0);
    let mut tmp: Vec<u8> = Vec::with_capacity(secure.len() + 2);
    for &c in secure {
        a = a.wrapping_add(c).wrapping_add(1);
        let x = table[a as usize];
        b = b.wrapping_add(x);
        let y = table[b as usize];
        table[b as usize] = x;
        table[a as usize] = y;
        tmp.push(c ^ table[x.wrapping_add(y) as usize]);
    }
    while !tmp.len().is_multiple_of(3) {
        tmp.push(0);
    }

    let encode = |value: u8| -> char {
        (match value {
            0..=25 => value + b'A',
            26..=51 => value + b'G',
            52..=61 => value - 4,
            62 => b'+',
            _ => b'/',
        }) as char
    };
    let mut out = String::with_capacity(tmp.len() / 3 * 4);
    for chunk in tmp.chunks(3) {
        let (x, y, z) = (chunk[0], chunk[1], chunk[2]);
        out.push(encode(x >> 2));
        out.push(encode(((x & 3) << 4) | (y >> 4)));
        out.push(encode(((y & 15) << 2) | (z >> 6)));
        out.push(encode(z & 63));
    }
    out
}

/// Split `\key\value\key\value` text into ordered pairs.
pub fn parse_kv(text: &str) -> Vec<(String, String)> {
    let mut parts = text.split('\\');
    if text.starts_with('\\') {
        parts.next();
    }
    let parts: Vec<&str> = parts.collect();
    parts
        .chunks(2)
        .filter(|pair| pair.len() == 2 && !pair[0].is_empty())
        .map(|pair| (crate::text::repair(pair[0]), crate::text::repair(pair[1])))
        .collect()
}

/// Extract `ip:port` entries from a master `\list\` answer.
pub fn parse_master_list(data: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(data);
    text.split("\\ip\\")
        .skip(1)
        .filter_map(|entry| entry.split('\\').next())
        .filter(|address| address.contains(':'))
        .map(str::to_string)
        .collect()
}

/// Download the server list for `gamename` from a GameSpy master.
pub fn master_list(
    address: &str,
    gamename: &str,
    key: &str,
    timeout: Duration,
) -> io::Result<Vec<String>> {
    let data = master_request(
        address,
        gamename,
        key,
        &format!("\\list\\\\gamename\\{gamename}\\final\\"),
        timeout,
    )?;
    Ok(parse_master_list(&data))
}

/// Decode six-byte IPv4/query-port entries returned by compact GameSpy masters.
/// Require the final marker so truncated replies are not accepted as lists.
pub fn parse_compact_master_list(data: &[u8]) -> io::Result<Vec<String>> {
    let body = data.strip_suffix(b"\\final\\").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "incomplete compact GameSpy list",
        )
    })?;
    let (entries, remainder) = body.as_chunks::<6>();
    if !remainder.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid compact GameSpy list length",
        ));
    }
    let mut seen = std::collections::HashSet::new();
    let mut addresses = Vec::new();
    for &[a, b, c, d, port_hi, port_lo] in entries {
        let ip = std::net::Ipv4Addr::new(a, b, c, d);
        let port = u16::from_be_bytes([port_hi, port_lo]);
        if !ip.is_unspecified() && port != 0 {
            let address = format!("{ip}:{port}");
            if seen.insert(address.clone()) {
                addresses.push(address);
            }
        }
    }
    Ok(addresses)
}

/// Download a compact master list. Returned ports are GameSpy query ports.
pub fn master_list_compact(
    address: &str,
    gamename: &str,
    key: &str,
    timeout: Duration,
) -> io::Result<Vec<String>> {
    let data = master_request(
        address,
        gamename,
        key,
        &format!("\\list\\cmp\\gamename\\{gamename}\\final\\"),
        timeout,
    )?;
    parse_compact_master_list(&data)
}

/// Connect, answer the `\secure\` challenge for `gamename`, send `request`
/// and read the answer until `\final\` or until the master closes.
fn master_request(
    address: &str,
    gamename: &str,
    key: &str,
    request: &str,
    timeout: Duration,
) -> io::Result<Vec<u8>> {
    let target = address.to_socket_addrs()?.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, format!("cannot resolve {address}"))
    })?;
    let mut stream = TcpStream::connect_timeout(&target, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;

    let mut buffer = [0u8; 1024];
    let size = stream.read(&mut buffer)?;
    let hello = String::from_utf8_lossy(&buffer[..size]).to_string();
    let secure = parse_kv(&hello)
        .into_iter()
        .find(|(name, _)| name == "secure")
        .map(|(_, value)| value)
        .unwrap_or_default();
    let validate = gsseckey(secure.as_bytes(), key.as_bytes());
    let request =
        format!("\\gamename\\{gamename}\\location\\0\\validate\\{validate}\\final\\{request}");
    stream.write_all(request.as_bytes())?;

    let mut data = Vec::new();
    let deadline = Instant::now() + timeout * 4;
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(size) => {
                data.extend_from_slice(&buffer[..size]);
                if data.ends_with(b"\\final\\") {
                    break;
                }
            }
            Err(error) if data.is_empty() => return Err(error),
            Err(_) => break,
        }
        if Instant::now() > deadline {
            break;
        }
    }
    Ok(data)
}

/// Send a UDP query and collect the answer up to `\final\`.
///
/// Returns the merged key/values and the round-trip time of the first packet.
pub fn query(
    host: &str,
    port: u16,
    request: &str,
    timeout: Duration,
) -> io::Result<(Vec<(String, String)>, Duration)> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(timeout))?;
    socket.connect((host, port))?;
    let started = Instant::now();
    socket.send(request.as_bytes())?;

    let mut buffer = [0u8; 4096];
    let mut pairs = Vec::new();
    let mut rtt = None;
    loop {
        match socket.recv(&mut buffer) {
            Ok(size) => {
                rtt.get_or_insert_with(|| started.elapsed());
                let text = crate::quake3::latin1(&buffer[..size]);
                let finished = text.contains("\\final\\");
                pairs.extend(parse_kv(&text));
                if finished {
                    break;
                }
                socket.set_read_timeout(Some(Duration::from_millis(400)))?;
            }
            Err(error) if rtt.is_none() => return Err(error),
            Err(_) => break,
        }
    }
    Ok((pairs, rtt.unwrap_or_default()))
}

/// A standalone W3D game can advertise on the same master as Renegade.
pub fn is_other_w3d_game(server: &Server) -> bool {
    server.game == "renegade"
        && server.rules.get("w3dhubgame").is_some_and(|game| {
            let game = game.trim();
            !game.is_empty() && !game.eq_ignore_ascii_case("ren")
        })
}

/// Build a normalized server from a `\status\` answer.
pub fn server_from_status(
    game: &str,
    host: &str,
    port: u16,
    pairs: Vec<(String, String)>,
) -> Server {
    let mut rules: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in pairs {
        if key != "queryid" && key != "final" {
            rules.entry(key).or_insert(value);
        }
    }

    // Some games use sparse player IDs and start at one rather than zero.
    let mut indices: Vec<usize> = rules
        .keys()
        .filter_map(|key| {
            key.strip_prefix("player_")
                .or_else(|| key.strip_prefix("playername_"))
                .and_then(|index| index.parse().ok())
        })
        .collect();
    indices.sort_unstable();
    indices.dedup();
    let mut players = Vec::new();
    for index in indices {
        let Some(name) = rules
            .get(&format!("player_{index}"))
            .or_else(|| rules.get(&format!("playername_{index}")))
        else {
            continue;
        };
        players.push(Player {
            name: name.clone(),
            score: rules
                .get(&format!("frags_{index}"))
                .or_else(|| rules.get(&format!("score_{index}")))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0),
            ping: rules
                .get(&format!("ping_{index}"))
                .and_then(|v| v.trim().parse().ok()),
            time_secs: None,
        });
    }
    rules.retain(|key, _| {
        ![
            "player_",
            "playername_",
            "frags_",
            "score_",
            "kills_",
            "deaths_",
            "ping_",
            "team_",
            "mesh_",
            "skin_",
            "face_",
            "ngsecret_",
        ]
        .iter()
        .any(|prefix| key.starts_with(prefix))
    });

    let mut server = Server::new(game, host, port);
    server.online = true;
    server.name = rules.get("hostname").cloned().unwrap_or_default();
    server.map = rules.get("mapname").cloned().unwrap_or_default();
    server.game_type = rules.get("gametype").cloned().unwrap_or_default();
    server.num_players = parse_count(rules.get("numplayers")).unwrap_or(players.len());
    server.max_players = parse_count(rules.get("maxplayers"));
    server.password = rules
        .get("password")
        .is_some_and(|value| value == "1" || value.eq_ignore_ascii_case("true"));
    server.join_port = parse_count(rules.get(game_port_key(game)))
        .and_then(|port| u16::try_from(port).ok())
        .filter(|&port| port != 0)
        .unwrap_or_else(|| fallback_join_port(game, port));
    server.location = crate::location::server_location(&rules);
    server.players = players;
    server.rules = rules;
    server
}

/// Legends advertises its query socket as hostport. The playable port
/// comes from gameport, including when both fields are present.
pub(crate) fn game_port_key(game: &str) -> &'static str {
    if game == "legendsmm" {
        "gameport"
    } else {
        "hostport"
    }
}

/// These games accept game addresses directly. Do not silently subtract one
/// from the supplied port when a status reply omits the host port.
pub(crate) fn fallback_join_port(game: &str, port: u16) -> u16 {
    match game {
        "ase-unreal-tournament-2004-old" => port.saturating_sub(10),
        "ase-medal-of-honor-pacific-assault" | "ase-medal-of-honor-pacific-assault-demo" => {
            port.saturating_sub(97)
        }
        "ase-aliens-vs-predator-2" | "ase-aliens-vs-predator-2-demo" => port,
        "ase-codename-eagle" | "cneagle" => 24711,
        "ase-il-2-sturmovik"
        | "ase-il-2-sturmovik-forgotten-battles"
        | "il2sturmovikfb"
        | "il2sturmovik"
        | "nwn" => port,
        "contractjack" | "ase-shogo" | "ase-blood-2" | "ase-battlezone-ii" | "shogo" | "blood2"
        | "bz2" => port,
        _ => port.saturating_sub(1),
    }
}

pub(crate) fn tactical_mode(mode: &str) -> bool {
    ["TO340", "TO350", "s_SwatGame"]
        .iter()
        .any(|name| name.eq_ignore_ascii_case(mode.trim()))
}

/// GameSpy clients may send a blank primary tag before the actual game ID.
/// Keep nonempty gamename authoritative for both direct and LAN queries.
pub(crate) fn identity<'a>(rule: impl Fn(&str) -> Option<&'a str>) -> Option<&'a str> {
    ["gamename", "gsgamename"]
        .into_iter()
        .filter_map(rule)
        .map(str::trim)
        .find(|tag| !tag.is_empty())
}

// These classic clients can answer manual queries without a game tag. A LAN
// broadcast has no selected game, so require a matching tag for discovery.
pub(crate) fn classic_gamespy_tag(id: &str) -> Option<&'static str> {
    match id {
        "ase-blood-2" => Some("blood2"),
        "ase-battlezone-ii" => Some("bz2"),
        _ => None,
    }
}

/// Shared GameSpy tags need a second check in both direct and LAN queries.
pub(crate) fn matches_mode<'a>(id: &str, rule: impl Fn(&str) -> &'a str) -> bool {
    if let Some(expected) = classic_gamespy_tag(id) {
        // A known address may be untagged, but neither advertised identity
        // may contradict the requested game, even on a fallback socket.
        return ["gamename", "gsgamename"].iter().all(|key| {
            let tag = rule(key).trim();
            tag.is_empty() || tag.eq_ignore_ascii_case(expected)
        });
    }
    match id {
        // Some editions omit gamename. Use their own wire fields and reject
        // a conflicting explicit tag, including replies on reused query ports.
        "contractjack" | "fearxp2" => rule("gsgamename").eq_ignore_ascii_case(id),
        "fear" => !rule("gsgamename").eq_ignore_ascii_case("fearxp2"),
        // These status packets can omit gamename. Require the observed
        // version or group and its companion fields before showing an address.
        "thugpro" | "terminator3" | "swrcommando" => {
            if ["gamename", "gsgamename"]
                .iter()
                .any(|key| !rule(key).is_empty() && !rule(key).eq_ignore_ascii_case(id))
            {
                return false;
            }
            match id {
                "thugpro" => {
                    rule("groupid") == "2386"
                        && !rule("hostmode").is_empty()
                        && rule("numobservers").parse::<u16>().is_ok()
                        && rule("maxobservers").parse::<u16>().is_ok()
                }
                "terminator3" => {
                    rule("gamever") == "1121"
                        && matches!(rule("isdedicated"), "0" | "1")
                        && rule("gametype").parse::<u8>().is_ok()
                }
                _ => {
                    rule("gamever") == "2226"
                        && matches!(rule("dedicatedserver"), "0" | "1")
                        && rule("numteams").parse::<u16>().is_ok()
                        && rule("friendlyfire").parse::<u16>().is_ok()
                        && rule("fraglimit").parse::<u16>().is_ok()
                }
            }
        }
        "dh2004" => {
            (rule("gamename").is_empty() || rule("gamename").eq_ignore_ascii_case(id))
                && matches!(rule("gamever"), "1.0" | "1.1")
                && !rule("gamevariant").is_empty()
                && rule("timeelapsed").parse::<u32>().is_ok()
        }
        "vietcong2" => {
            (rule("gamename").is_empty() || rule("gamename").eq_ignore_ascii_case(id))
                && rule("extinfo").starts_with("FQ")
                && !rule("uver").is_empty()
                && !rule("usermapid").is_empty()
        }
        "ut3pc" => {
            (rule("gamename").is_empty() || rule("gamename").eq_ignore_ascii_case(id))
                && !rule("p1073741825").is_empty()
                && !rule("p1073741826").is_empty()
        }
        "ase-tactical-ops" => tactical_mode(rule("gametype")),
        "ase-medal-of-honor-pacific-assault" | "ase-medal-of-honor-pacific-assault-demo" => {
            let version = rule("gamever").trim();
            !rule("gametype_i").trim().is_empty()
                && !version.is_empty()
                && (version.eq_ignore_ascii_case("d1.00") == id.ends_with("-demo"))
        }
        _ => true,
    }
}
