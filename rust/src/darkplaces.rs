//! Direct status queries for Xonotic and classic Nexuiz.
//!
//! The DarkPlaces engine sends backslash-delimited rules and optional player
//! rows. When the full roster exceeds the reply buffer, the engine answers
//! `getstatus` with an `infoResponse` and the counts alone.
//! See `NetConn_BuildStatusResponse` in
//! <https://github.com/xonotic/darkplaces/blob/master/netconn.c>.

use std::collections::{BTreeMap, hash_map::RandomState};
use std::hash::BuildHasher;
use std::io;
use std::net::{ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use crate::catalog::Game;
use crate::model::{Player, Server, parse_count};
use crate::quake3::{latin1, parse_info_string};

const STATUS: &[u8] = b"\xff\xff\xff\xffstatusResponse\n";
const INFO: &[u8] = b"\xff\xff\xff\xffinfoResponse\n";

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn split_reply(packet: &[u8]) -> io::Result<(&[u8], &[u8])> {
    if let Some(body) = packet.strip_prefix(STATUS) {
        let newline = body
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| invalid("DarkPlaces status reply has no rules line"))?;
        return Ok((&body[..newline], &body[newline + 1..]));
    }
    if let Some(rules) = packet.strip_prefix(INFO) {
        let rules = rules.strip_suffix(b"\n").unwrap_or(rules);
        if !rules.contains(&b'\n') {
            return Ok((rules, &[]));
        }
    }
    Err(invalid("unexpected DarkPlaces reply header or body"))
}

fn rules(bytes: &[u8]) -> io::Result<BTreeMap<String, String>> {
    let text = latin1(bytes);
    let fields = text
        .strip_prefix('\\')
        .filter(|_| !bytes.contains(&0))
        .ok_or_else(|| invalid("invalid DarkPlaces rules line"))?;
    let rules = parse_info_string(&text)?;
    // The engine emits each key once. Reject ambiguous identity fields.
    if fields.split('\\').count() != 2 * rules.len() {
        return Err(invalid("duplicate or empty DarkPlaces rule key"));
    }
    Ok(rules)
}

fn reply_game(rules: &BTreeMap<String, String>) -> Option<&'static str> {
    if rules.get("protocol")?.as_str() != "3" {
        return None;
    }
    let name = rules.get("gamename")?;
    ["xonotic", "nexuiz"]
        .into_iter()
        .find(|id| name.eq_ignore_ascii_case(id))
}

/// Identify a reply to the LAN broadcast `getinfo openase-lan`.
pub(crate) fn lan_game(packet: &[u8]) -> Option<&'static str> {
    let (line, _) = split_reply(packet).ok()?;
    let rules = rules(line).ok()?;
    if rules.get("challenge")?.as_str() != "openase-lan" {
        return None;
    }
    reply_game(&rules)
}

/// DarkPlaces uses ^xRGB, while the shared renderer expects ^xRRGGBB.
/// Keep the original value untouched in the server rules.
fn display_name(name: &str) -> String {
    let mut result = String::new();
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        result.push(c);
        if c != '^' {
            continue;
        }
        if chars.peek() == Some(&'^') {
            result.push(chars.next().unwrap());
            continue;
        }
        if chars.peek() != Some(&'x') {
            continue;
        }
        let rgb: Vec<_> = chars.clone().skip(1).take(3).collect();
        if rgb.len() == 3 && rgb.iter().all(char::is_ascii_hexdigit) {
            result.push('x');
            chars.next();
            for component in chars.by_ref().take(3) {
                result.push(component);
                result.push(component);
            }
        }
    }
    result
}

fn player_row(line: &[u8]) -> io::Result<Player> {
    let line = latin1(line);
    let error = || invalid("invalid DarkPlaces player row");
    let (fields, name) = line.split_once('"').ok_or_else(error)?;
    let name = name.strip_suffix('"').ok_or_else(error)?;
    let mut fields = fields.split_ascii_whitespace();
    // Xonotic's full QuakeC status starts with the primary score and may
    // append secondary scores and a client type, e.g. "9,2:human".
    let score = fields.next().ok_or_else(error)?;
    let score = score
        .split([',', ':'])
        .next()
        .unwrap_or_default()
        .parse()
        .unwrap_or_default();
    let ping = fields
        .next()
        .ok_or_else(error)?
        .parse()
        .map_err(|_| error())?;
    // Team games insert a numeric team before the name.
    if fields
        .next()
        .is_some_and(|team| team.parse::<u8>().is_err())
        || fields.next().is_some()
    {
        return Err(error());
    }
    Ok(Player {
        name: display_name(&crate::text::repair(name)),
        score,
        ping: Some(ping),
        time_secs: None,
    })
}

fn parse_reply(
    game: &Game,
    host: &str,
    port: u16,
    packet: &[u8],
    challenge: &str,
) -> io::Result<Server> {
    let (line, roster) = split_reply(packet)?;
    let rules = rules(line)?;
    if reply_game(&rules) != Some(game.id.as_str()) {
        return Err(invalid(
            "DarkPlaces reply is for a different game or protocol",
        ));
    }
    if rules.get("challenge").map(String::as_str) != Some(challenge) {
        return Err(invalid("DarkPlaces reply has the wrong challenge"));
    }
    let players = roster
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(player_row)
        .collect::<io::Result<Vec<_>>>()?;
    let get = |key| rules.get(key).cloned().unwrap_or_default();
    let mut server = Server::new(&game.id, host, port);
    server.online = true;
    server.name = display_name(&get("hostname"));
    server.map = get("mapname");
    server.game_type = get("qcstatus")
        .split(':')
        .next()
        .unwrap_or_default()
        .to_string();
    server.mod_name = get("modname");
    server.num_players = parse_count(rules.get("clients")).unwrap_or(players.len());
    server.max_players = parse_count(rules.get("sv_maxclients"));
    server.bots = parse_count(rules.get("bots")).unwrap_or(0);
    server.players = players;
    server.rules = rules;
    Ok(server)
}

/// Query the specified title and return its normalized status and round-trip time.
pub fn status(
    game: &Game,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    let target = (host, port)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "server address not found"))?;
    let socket = UdpSocket::bind(if target.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    })?;
    socket.connect(target)?;
    socket.set_read_timeout(Some(timeout))?;

    let challenge = format!("{:016x}", RandomState::new().hash_one("openase"));
    let mut request = b"\xff\xff\xff\xffgetstatus ".to_vec();
    request.extend_from_slice(challenge.as_bytes());
    let started = Instant::now();
    socket.send(&request)?;
    let mut packet = [0; 65536];
    let size = socket.recv(&mut packet)?;
    let rtt = started.elapsed();
    let server = parse_reply(game, host, port, &packet[..size], &challenge)?;
    Ok((server, rtt))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_rgb_and_escaped_carets() {
        assert_eq!(
            display_name("^x5a7Cat ^^x123 ^x!"),
            "^x55aa77Cat ^^x123 ^x!"
        );
    }
}
