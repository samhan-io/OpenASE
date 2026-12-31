//! LAN server discovery by UDP broadcast, like ASE's "LAN servers".

use std::collections::{BTreeMap, HashMap, HashSet, hash_map::Entry};
use std::io;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

use crate::quake3::{OUT_OF_BAND_PREFIX, latin1, parse_info_response};

/// Ports probed for each protocol family.
const QUAKE3_PORTS: [u16; 9] = [
    20100, 27960, 27961, 27962, 27963, 28960, 28961, 28962, 28963,
];
const UT_PORTS: [u16; 3] = [7778, 7788, 7798];
const SOF_PORTS: [u16; 2] = [28910, 28911];
// Quake Live answers Steam queries on its game port.
const A2S_PORTS: [u16; 5] = [27015, 27016, 27017, 27018, 27960];
const QFUSION_PORTS: [u16; 2] = [27910, 27911];
const KINGPIN_PORTS: [u16; 2] = [31510, 31511];
const QUAKEWORLD_PORTS: [u16; 2] = [27500, 27501];
/// Default NWN game port. The classic client and EE share the search protocol.
const NWN_PORT: u16 = 5121;
/// Unreal Engine 2 query ports (game port + 1).
const UNREAL2_PORTS: [u16; 3] = [7778, 7788, 7798];
/// id Tech 4 default ports (Doom 3, Quake 4).
const DOOM3_PORTS: [u16; 2] = [27666, 28004];
/// Game port + 123 for Multi Theft Auto, Far Cry and Devastation.
const ASE_PORTS: [u16; 4] = [22126, 22127, 49124, 7900];
// SDK test uses UDP 623 by default. Keep its status queries explicit.
const SDK_TEST: &str = "ase-sdk-test";
const DEVASTATION_BEACON: u16 = 8777;
/// Starsiege: Tribes and Tribes 2 game ports.
const TRIBES_PORTS: [u16; 3] = [28001, 28002, 28003];
const TRIBES2_PORTS: [u16; 3] = [28000, 28001, 28002];
/// Key sent in LAN Tribes queries.
const TRIBES_LAN_KEY: u16 = 0x4c41;

/// Savage and Savage DRX servers.
const SAVAGE_PORTS: [u16; 2] = [11235, 11236];
/// Raven Shield beacon ports (game port + 1000).
const RAVENSHIELD_PORTS: [u16; 3] = [8777, 8778, 8779];
/// Ghost Recon and Sum of All Fears status ports (game port + 2).
const GHOSTRECON_PORTS: [u16; 2] = [2348, 2349];
/// The Descent 3 LAN client broadcasts MP_GET_GAME_INFO to DEFAULT_GAME_PORT.
/// <https://github.com/DescentDevelopers/Descent3/blob/f5ba8c2379dbf955a4d1578a4988e2253221af5e/netcon/lanclient/lanclient.cpp#L470>
const DESCENT3_PORT: u16 = 2092;

/// A server that answered on the local network, with the catalog game it
/// most likely runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanServer {
    pub game: String,
    pub address: String,
}

/// Guess the catalog game of a Quake 3 family `infoResponse`.
pub fn guess_quake3_game(info: &BTreeMap<String, String>, port: u16) -> &'static str {
    let get = |key: &str| {
        info.get(key)
            .map(|value| value.to_lowercase())
            .unwrap_or_default()
    };
    if let Some(game) = crate::quake3::additional_game(info) {
        return game;
    }
    if crate::quake3::is_et_map_test(info) {
        return crate::quake3::ET_MAP_TEST;
    }
    if crate::quake3::is_sof2_test(info) {
        return "ase-soldier-of-fortune-2-mp-test";
    }
    let gamename = get("gamename");
    let protocol = get("protocol");
    if gamename.starts_with("q3urt") {
        return "urt";
    }
    match protocol.as_str() {
        "2002" | "2004" if gamename == "sof2mp" || port == 20100 => "sof2",
        "71" => "oa",
        "84" | "83" | "82" | "81" => "et",
        "118" | "117" | "116" | "115" => "cod2",
        "5" | "6" if port >= 28960 || gamename.contains("call of duty") => {
            if get("shortversion").starts_with("1.7") || gamename.contains("4") {
                "cod4"
            } else {
                "cod"
            }
        }
        _ => "q3",
    }
}

/// Guess the catalog game of an id Tech 4 `infoResponse`: protocol major 2
/// is Quake 4, major 1 is Doom 3.
pub fn guess_doom3_game(packet: &[u8]) -> Option<&'static str> {
    let response = crate::doom3::parse_info_response(packet).ok()?;
    Some(if response.version >> 16 == 2 {
        "quake4"
    } else {
        "doom3"
    })
}

fn gamespy_lan_server(packet: &[u8], query_port: u16) -> Option<(&'static str, u16)> {
    let pairs = crate::gamespy::parse_kv(&latin1(packet));
    let rule = |key: &str| {
        pairs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    };
    let tag = crate::gamespy::identity(rule)
        .unwrap_or_default()
        .to_ascii_lowercase();
    if tag == "sofretail" {
        return Some(("sof", query_port));
    }
    if let Some(game) = crate::catalog::games().iter().find(|g| {
        g.protocol == crate::catalog::Protocol::Gamespy
            && (g.matches_gamespy_name(&tag)
                || crate::gamespy::classic_gamespy_tag(&g.id) == Some(tag.as_str()))
            && crate::gamespy::matches_mode(&g.id, |key| rule(key).unwrap_or_default())
    }) {
        // Flashpoint rows store the game port, unlike UT99.
        let port = query_port
            .checked_sub(game.query_port_offset)
            .filter(|&p| p != 0)?;
        // Blood II can reply on the game socket or on its dedicated
        // status port. Merge only when hostport confirms that offset.
        let port = rule("hostport")
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|&p| p != 0 && crate::lithtech::alternate_port(&game.id, p) == Some(port))
            .unwrap_or(port);
        return Some((game.id.as_str(), port));
    }
    // The port-based UT99 fallback applies only to replies without a game tag.
    (tag == "ut" || (tag.is_empty() && UT_PORTS.contains(&query_port)))
        .then_some(("ut99", query_port))
}

/// The Devastation beacon announces the GameSpy port (game port + 10).
/// <https://lancommander.app/GameServers/Devastation/>
fn devastation_port(packet: &[u8]) -> Option<u16> {
    let text = std::str::from_utf8(packet).ok()?.trim_end_matches('\0');
    let mut fields = text.split_ascii_whitespace();
    if !fields.next()?.eq_ignore_ascii_case("devastation") {
        return None;
    }
    let port = fields.next()?.parse::<u16>().ok()?.checked_sub(10)?;
    (fields.next().is_none() && port != 0 && port.checked_add(123).is_some()).then_some(port)
}

/// These profiles have known broadcast probes even when their public
/// directories are empty. Do not infer LAN support from a direct-IP query.
pub fn supports_game_search(game: &crate::catalog::Game) -> bool {
    matches!(
        game.id.as_str(),
        "ase-battlezone-ii"
            | "ase-blood-2"
            | "ase-il-2-sturmovik"
            | "ase-kiss-psycho-circus"
            | "ase-operation-flashpoint"
            | "ase-qfusion"
    )
}

fn gamespy_query_ports(game: &crate::catalog::Game) -> impl Iterator<Item = u16> {
    let primary = game
        .fixed_query_port
        .or_else(|| game.default_port.checked_add(game.query_port_offset));
    primary
        .into_iter()
        .chain(primary.and_then(|port| crate::lithtech::alternate_port(&game.id, port)))
}

const QFUSION_INFO: &[u8] = b"\xff\xff\xff\xffgetinfo openase\n";
const QUAKE_STATUS: &[u8] = b"\xff\xff\xff\xffstatus\n";

fn game_probes(game: &crate::catalog::Game) -> Vec<(u16, &'static [u8])> {
    if !supports_game_search(game) {
        return Vec::new();
    }
    if game.id == "ase-qfusion" {
        return QFUSION_PORTS
            .into_iter()
            .flat_map(|port| {
                [
                    (port, QUAKE_STATUS),
                    (port, QFUSION_INFO),
                    (port, crate::quake2::QF_LOCAL),
                ]
            })
            .collect();
    }
    gamespy_query_ports(game)
        .map(|port| (port, &b"\\status\\"[..]))
        .collect()
}

/// Search the selected edition only. Related editions may answer on the
/// same socket, so filter by the detected catalog id before refreshing.
pub fn discover_game(game: &crate::catalog::Game, wait: Duration) -> io::Result<Vec<LanServer>> {
    let probes = game_probes(game);
    if probes.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "no LAN probe for this game",
        ));
    }
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_broadcast(true)?;
    let mut sent = false;
    let mut failure = None;
    for (port, request) in probes {
        match socket.send_to(request, SocketAddrV4::new(Ipv4Addr::BROADCAST, port)) {
            Ok(_) => sent = true,
            Err(error) => failure = Some(error),
        }
    }
    if !sent && let Some(error) = failure {
        return Err(error);
    }
    collect_game_replies(&socket, wait, &game.id)
}

fn collect_game_replies(
    socket: &UdpSocket,
    wait: Duration,
    id: &str,
) -> io::Result<Vec<LanServer>> {
    let mut rows = collect_replies(socket, wait)?;
    rows.retain(|row| row.game == id);
    Ok(rows)
}

/// Broadcast queries and collect the servers that answer within `wait`.
pub fn discover(wait: Duration) -> io::Result<Vec<LanServer>> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_broadcast(true)?;
    let broadcast = Ipv4Addr::BROADCAST;

    let _ = socket.send_to(
        crate::freelancer::STATUS_REQUEST,
        SocketAddrV4::new(broadcast, 2302),
    );
    let _ = socket.send_to(
        &crate::nwn::search_request(socket.local_addr()?.port()),
        SocketAddrV4::new(broadcast, NWN_PORT),
    );
    for request in [crate::quake3::AA_REQUEST, crate::quake3::BT_REQUEST] {
        let moh = [OUT_OF_BAND_PREFIX, request.as_bytes()].concat();
        let _ = socket.send_to(&moh, SocketAddrV4::new(broadcast, 12203));
    }
    let mut getinfo = OUT_OF_BAND_PREFIX.to_vec();
    getinfo.extend_from_slice(b"getinfo openase-lan");
    let _ = socket.send_to(&getinfo, SocketAddrV4::new(broadcast, 26000));
    for port in [44400, 30722] {
        let _ = socket.send_to(&getinfo, SocketAddrV4::new(broadcast, port));
    }
    for port in QUAKE3_PORTS {
        let _ = socket.send_to(&getinfo, SocketAddrV4::new(broadcast, port));
    }
    // Editions often share the same socket. Probe it once and let the
    // gamename in the reply select the client.
    let mut gamespy_ports = HashSet::from(UT_PORTS);
    gamespy_ports.extend(SOF_PORTS);
    for game in crate::catalog::games().iter().filter(|g| {
        g.protocol == crate::catalog::Protocol::Gamespy
            && (!g.gamespy_name.is_empty() || crate::gamespy::classic_gamespy_tag(&g.id).is_some())
    }) {
        gamespy_ports.extend(gamespy_query_ports(game));
    }
    for port in gamespy_ports {
        let _ = socket.send_to(b"\\status\\", SocketAddrV4::new(broadcast, port));
    }
    // Binary GameSpy v2 has a different request and response framing.
    let binary = crate::gamespy2::v2_request();
    for game in crate::catalog::games()
        .iter()
        .filter(|g| g.protocol == crate::catalog::Protocol::Gamespy2 && !g.gamespy_name.is_empty())
    {
        let _ = socket.send_to(&binary, SocketAddrV4::new(broadcast, game.default_port));
    }
    let mut a2s = vec![0xff; 4];
    a2s.extend_from_slice(b"TSource Engine Query\0");
    for port in A2S_PORTS {
        let _ = socket.send_to(&a2s, SocketAddrV4::new(broadcast, port));
    }

    for port in QFUSION_PORTS
        .into_iter()
        .chain(KINGPIN_PORTS)
        .chain(QUAKEWORLD_PORTS)
    {
        let _ = socket.send_to(QUAKE_STATUS, SocketAddrV4::new(broadcast, port));
    }
    // The status probes above cover QFusion R1–4 too. R5 and later use getinfo.
    for port in QFUSION_PORTS {
        let _ = socket.send_to(QFUSION_INFO, SocketAddrV4::new(broadcast, port));
        let _ = socket.send_to(crate::quake2::QF_LOCAL, SocketAddrV4::new(broadcast, port));
    }
    for port in UNREAL2_PORTS {
        let _ = socket.send_to(
            &crate::unreal2::request(0),
            SocketAddrV4::new(broadcast, port),
        );
    }
    for port in DOOM3_PORTS {
        let _ = socket.send_to(
            &crate::doom3::info_request(crate::doom3::CHALLENGE),
            SocketAddrV4::new(broadcast, port),
        );
    }
    // Shared editions need just one probe per query socket.
    let mut ports = HashSet::from(ASE_PORTS);
    for game in crate::catalog::games()
        .iter()
        .filter(|g| g.id != SDK_TEST && !g.ase_name.is_empty())
    {
        if let Some(port) = game.default_port.checked_add(game.query_port_offset) {
            ports.insert(port);
        }
    }
    for port in ports {
        let _ = socket.send_to(b"s", SocketAddrV4::new(broadcast, port));
    }
    let _ = socket.send_to(
        b"REPORTQUERY",
        SocketAddrV4::new(broadcast, DEVASTATION_BEACON),
    );
    let tribes = crate::tribes::t1_status_request(TRIBES_LAN_KEY);
    for port in TRIBES_PORTS {
        let _ = socket.send_to(&tribes, SocketAddrV4::new(broadcast, port));
    }
    let tribes2 = crate::tribes::t2_request(crate::tribes::T2_PING, u32::from(TRIBES_LAN_KEY));
    for port in TRIBES2_PORTS {
        let _ = socket.send_to(&tribes2, SocketAddrV4::new(broadcast, port));
    }

    for port in SAVAGE_PORTS {
        let _ = socket.send_to(
            &crate::savage::REQUEST_INFO,
            SocketAddrV4::new(broadcast, port),
        );
    }
    for port in RAVENSHIELD_PORTS {
        let _ = socket.send_to(
            crate::ravenshield::REQUEST,
            SocketAddrV4::new(broadcast, port),
        );
    }
    for port in GHOSTRECON_PORTS {
        let _ = socket.send_to(
            &crate::ghostrecon::REQUEST,
            SocketAddrV4::new(broadcast, port),
        );
    }
    let _ = socket.send_to(
        crate::descent3::STATUS_REQUEST,
        SocketAddrV4::new(broadcast, DESCENT3_PORT),
    );
    collect_replies(&socket, wait)
}

/// Only QFusion getinfo was sent on these ports. A bad challenge
/// must not fall through to Quake III's generic info parser.
fn classify_info(packet: &[u8], port: u16) -> Option<&'static str> {
    if QFUSION_PORTS.contains(&port) {
        return crate::quake2::parse_qfusion(packet)
            .ok()
            .map(|_| "ase-qfusion");
    }
    parse_info_response(packet)
        .ok()
        .map(|info| guess_quake3_game(&info, port))
}

fn collect_replies(socket: &UdpSocket, wait: Duration) -> io::Result<Vec<LanServer>> {
    let deadline = Instant::now() + wait;
    let local_port = socket.local_addr()?.port();
    let mut nwn_candidates = HashMap::new();
    let mut challenged = HashSet::new();
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        socket.set_read_timeout(Some(remaining))?;
        let Ok((size, from)) = socket.recv_from(&mut buffer) else {
            break;
        };
        let packet = &buffer[..size];
        let mut address = from.to_string();
        let game = if packet.starts_with(&[0, 3]) {
            crate::freelancer::parse_status(
                "ase-freelancer",
                &from.ip().to_string(),
                from.port(),
                packet,
            )
            .ok()
            .map(|_| "ase-freelancer")
        } else if packet.starts_with(b"BNER") {
            if crate::nwn::name(packet).is_some()
                && let Entry::Vacant(entry) = nwn_candidates.entry(from)
            {
                entry.insert(crate::model::Server::default());
                for command in [b"BNXI", b"BNDS"] {
                    let _ = socket.send_to(&crate::nwn::request(command, local_port), from);
                }
            }
            None
        } else if packet.starts_with(b"BNXR") || packet.starts_with(b"BNDR") {
            let Some(candidate) = nwn_candidates.get_mut(&from) else {
                continue;
            };
            if packet.starts_with(b"BNXR") {
                crate::nwn::info(packet, candidate);
            } else {
                crate::nwn::description(packet, candidate);
            }
            // BNXR identifies NWN1; the 1.69 build identifies the classic client.
            // <https://www.nwnlexicon.com/User:Squatting_Monk#Hosting_Your_First_Game>
            (candidate.online && candidate.rule("build") == Some("8109"))
                .then_some("ase-neverwinter-nights")
        } else if packet.starts_with(b"\xff\xff\xff\xff\x01statusResponse") {
            crate::quake3::parse_moh_demo(packet)
                .ok()
                .map(|reply| reply.edition)
        } else if packet.starts_with(&[1, 31]) {
            crate::descent3::parse_status("descent3", &from.ip().to_string(), from.port(), packet)
                .ok()
                .map(|_| "descent3")
        } else if let Ok(reply) = crate::gamespy2::parse_v2(packet) {
            let tag = reply
                .rules
                .iter()
                .find(|(k, _)| k == "gamename" || k == "gsgamename")
                .map_or("", |(_, v)| v.as_str());
            crate::catalog::games()
                .iter()
                .find(|g| {
                    g.protocol == crate::catalog::Protocol::Gamespy2 && g.matches_gamespy_name(tag)
                })
                .and_then(|g| {
                    crate::query::checked_binary_status(
                        g,
                        &from.ip().to_string(),
                        from.port(),
                        reply,
                    )
                    .ok()
                    .map(|_| g.id.as_str())
                })
        } else if let Some(port) = devastation_port(packet) {
            address = format!("{}:{}", from.ip(), port);
            Some("ase-devastation")
        } else if let Some(game) = guess_doom3_game(packet) {
            Some(game)
        } else if crate::savage::is_answer(packet) {
            let fields = crate::savage::parse_fields(packet).ok();
            let demo = fields
                .as_ref()
                .and_then(|fields| fields.get("name"))
                .is_some_and(|name| crate::savage::is_demo_name(&crate::savage::strip_codes(name)));
            Some(if demo {
                crate::savage::DEMO_GAME_ID
            } else {
                "savage"
            })
        // Raven Shield and Red Storm addresses hold the game port.
        } else if crate::ravenshield::is_answer(packet) {
            crate::ravenshield::parse_report(packet).ok().map(|report| {
                address = format!("{}:{}", from.ip(), report.port);
                "ravenshield"
            })
        } else if crate::ghostrecon::is_answer(packet) {
            crate::ghostrecon::parse_status(packet)
                .ok()
                .and_then(|status| crate::ghostrecon::game_for_byte(status.game_byte))
                .inspect(|_| {
                    address = format!("{}:{}", from.ip(), from.port().saturating_sub(2));
                })
        } else if crate::unreal2::is_answer(packet) {
            // The XMP demo and full game share a wire version but use
            // different game classes. Only the info reply identifies them.
            match packet[0] {
                crate::unreal2::UT2004_VERSION => Some("ut2004"),
                crate::unreal2::XMP_VERSION => {
                    crate::unreal2::parse_info(packet).ok().map(|info| {
                        if info.game_type.eq_ignore_ascii_case("XMPGameDemo") {
                            "ase-unreal-2-xmp-demo"
                        } else {
                            "ase-unreal-2-xmp"
                        }
                    })
                }
                _ => Some("ut2003"),
            }
        } else if let Ok(reply) = crate::ase::parse_reply(packet) {
            if reply.port == 0 {
                continue;
            }
            // CRC 2005 hosts accept both editions. Keep one row per compatible
            // client. Some games need the query socket for refreshes.
            let tag = reply.game.to_ascii_lowercase();
            let legacy_id = match tag.as_str() {
                "farcry" => "ase-far-cry",
                "devastation" => "ase-devastation",
                _ => &reply.game,
            };
            for game in crate::catalog::games().iter().filter(|g| {
                g.id != SDK_TEST
                    && g.protocol == crate::catalog::Protocol::Ase
                    && if g.ase_name.is_empty() {
                        g.id == legacy_id
                    } else {
                        crate::ase::matches_edition(g, &reply)
                    }
            }) {
                let port = if crate::ase::uses_query_address(&game.id) {
                    from.port()
                } else {
                    reply.port
                };
                let address = format!("{}:{}", from.ip(), port);
                if seen.insert((game.id.as_str(), address.clone())) {
                    found.push(LanServer {
                        game: game.id.clone(),
                        address,
                    });
                }
            }
            continue;
        } else if crate::tribes::is_t1_status(packet, Some(TRIBES_LAN_KEY)) {
            Some("tribes")
        } else if crate::tribes::is_t2_answer(
            packet,
            crate::tribes::T2_PING_ANSWER,
            Some(u32::from(TRIBES_LAN_KEY)),
        ) {
            Some("tribes2")
        } else if crate::quake2::parse_alien_arena(packet).is_ok() {
            Some("alienarena")
        } else if QFUSION_PORTS.contains(&from.port())
            && (crate::quake2::compact_qfusion(packet).is_some()
                || (packet.starts_with(b"\xff\xff\xff\xffprint\n")
                    && crate::quake2::parse_qfusion(packet).is_ok()))
        {
            Some("ase-qfusion")
        } else if let Some(game) = crate::darkplaces::lan_game(packet) {
            Some(game)
        } else if packet.starts_with(b"\xff\xff\xff\xffinfoResponse") {
            classify_info(packet, from.port())
        } else if packet.starts_with(b"\\") || latin1(packet).contains("\\final\\") {
            gamespy_lan_server(packet, from.port()).map(|(game, port)| {
                address = format!("{}:{}", from.ip(), port);
                game
            })
        } else if packet.starts_with(b"\xff\xff\xff\xffprint\n") {
            Some(if (31500..32000).contains(&from.port()) {
                "kingpin"
            } else {
                "q2"
            })
        } else if packet.starts_with(b"\xff\xff\xff\xffn\\") {
            Some("qw")
        } else if packet.starts_with(&[0xff; 4])
            && matches!(packet.get(4), Some(b'I' | b'm' | b'A'))
        {
            // Only answer a single challenge from each queried game socket.
            if packet.len() == 9
                && packet[4] == b'A'
                && A2S_PORTS.contains(&from.port())
                && challenged.insert(from)
            {
                let mut request = b"\xff\xff\xff\xffTSource Engine Query\0".to_vec();
                request.extend_from_slice(&packet[5..]);
                let _ = socket.send_to(&request, from);
            }
            crate::a2s::parse_info(&packet[4..])
                .ok()
                .and_then(|info| crate::a2s::lan_game(&info))
        } else {
            None
        };
        if let Some(game) = game
            // A beacon and a status reply may describe the same game port.
            && seen.insert((game, address.clone()))
        {
            found.push(LanServer {
                game: game.to_string(),
                address,
            });
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_lan_search_only_probes_the_selected_game() {
        let probes = |id| game_probes(crate::catalog::game(id).unwrap());
        for (id, ports) in [
            ("ase-battlezone-ii", vec![17771]),
            ("ase-blood-2", vec![27888, 28054]),
            ("ase-il-2-sturmovik", vec![21000]),
            ("ase-kiss-psycho-circus", vec![42973]),
            ("ase-operation-flashpoint", vec![2235]),
        ] {
            let expected: Vec<_> = ports.into_iter().map(|p| (p, &b"\\status\\"[..])).collect();
            assert_eq!(probes(id), expected, "{id}");
        }
        assert_eq!(
            probes("ase-qfusion"),
            vec![
                (27910, QUAKE_STATUS),
                (27910, QFUSION_INFO),
                (27910, crate::quake2::QF_LOCAL),
                (27911, QUAKE_STATUS),
                (27911, QFUSION_INFO),
                (27911, crate::quake2::QF_LOCAL)
            ]
        );
        assert!(probes("q3").is_empty());
    }

    #[test]
    fn invalid_qfusion_info_does_not_become_quake_three() {
        let valid = b"\xff\xff\xff\xffinfoResponse\n\\protocol\\43\\gamename\\qfusion\n\\challenge\\openase";
        let wrong =
            b"\xff\xff\xff\xffinfoResponse\n\\protocol\\40\\gamename\\qfusion\n\\challenge\\wrong";
        assert_eq!(classify_info(valid, 27910), Some("ase-qfusion"));
        assert_eq!(classify_info(wrong, 27911), None);
        assert_eq!(
            classify_info(
                b"\xff\xff\xff\xffinfoResponse\n\\protocol\\68\\hostname\\Arena",
                27960
            ),
            Some("q3")
        );
    }

    #[test]
    fn selected_search_filters_shared_port_replies_and_duplicates() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        for tag in ["il2sturmovikfb", "il2sturmovik", "il2sturmovik"] {
            server
                .send_to(
                    format!(r"\gamename\{tag}\final\").as_bytes(),
                    client.local_addr().unwrap(),
                )
                .unwrap();
        }
        let rows = collect_game_replies(&client, Duration::from_millis(150), "ase-il-2-sturmovik")
            .unwrap();
        assert_eq!(
            rows,
            vec![LanServer {
                game: "ase-il-2-sturmovik".into(),
                address: server.local_addr().unwrap().to_string()
            }]
        );
    }

    #[test]
    fn nwn_lan_confirms_the_classic_build_and_protocol() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = client.local_addr().unwrap();
        let classic_info = b"BNXR\x01\x14\xfd\x01\x01\x28\x05\x60\0\x01\0\0\0\0\x03\x04Test";
        let classic_description = b"BNDR\x01\x14\0\0\0\0\0\0\0\0\x04\0\0\x008109\x07\0";
        let mut enhanced_description = *classic_description;
        enhanced_description[18..22].copy_from_slice(b"8193");
        let mut nwn2_info = *classic_info;
        nwn2_info[6] = 0xfc;

        let collector =
            std::thread::spawn(move || collect_replies(&client, Duration::from_secs(1)));
        let mut expected = Vec::new();
        let mut servers = Vec::new();
        for (info, description, reverse, recognized) in [
            (classic_info, classic_description, false, true),
            (classic_info, classic_description, true, true),
            (classic_info, &enhanced_description, false, false),
            (&nwn2_info, classic_description, true, false),
        ] {
            let server = UdpSocket::bind("127.0.0.1:0").unwrap();
            server
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            server.send_to(b"BNERU\x01\x14\0\x04Test", target).unwrap();
            let [lo, hi] = target.port().to_le_bytes();
            for command in [b"BNXI", b"BNDS"] {
                let mut request = [0; 7];
                assert_eq!(server.recv_from(&mut request).unwrap(), (6, target));
                assert_eq!(&request[..4], command);
                assert_eq!(&request[4..6], &[lo, hi]);
            }
            let (first, second): (&[u8], &[u8]) = if reverse {
                (description, info)
            } else {
                (info, description)
            };
            for reply in [first, second, second] {
                server.send_to(reply, target).unwrap();
            }
            if recognized {
                expected.push(LanServer {
                    game: "ase-neverwinter-nights".into(),
                    address: server.local_addr().unwrap().to_string(),
                });
            }
            servers.push(server);
        }
        let unsolicited = UdpSocket::bind("127.0.0.1:0").unwrap();
        unsolicited.send_to(classic_info, target).unwrap();
        unsolicited.send_to(classic_description, target).unwrap();
        let rows = collector.join().unwrap().unwrap();
        assert_eq!(rows.len(), expected.len());
        assert!(expected.iter().all(|row| rows.contains(row)));
    }

    #[test]
    fn savage_lan_uses_the_visible_server_name() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        for (name, expected) in [("De^123MO", "ase-savage-demo"), ("Arena", "savage")] {
            let mut reply = crate::savage::MAGIC.to_vec();
            reply.extend_from_slice(b"\xc9\xffname\xfe");
            reply.extend_from_slice(name.as_bytes());
            server
                .send_to(&reply, client.local_addr().unwrap())
                .unwrap();
            let found = collect_replies(&client, Duration::from_millis(100)).unwrap();
            assert_eq!(found[0].game, expected);
        }
    }

    #[test]
    fn shared_gamespy_tags_use_mode_and_version() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        for packet in [
            r"\gamename\ut\gametype\TO340\final\",
            r"\gamename\ut\gametype\DeathMatchPlus\final\",
            r"\gamename\mohpa\gamever\d1.00\gametype_i\6\final\",
            r"\gamename\mohpa\gamever\1.1\gametype_i\6\final\",
        ] {
            sender
                .send_to(packet.as_bytes(), socket.local_addr().unwrap())
                .unwrap();
        }
        let rows = collect_replies(&socket, Duration::from_millis(150)).unwrap();
        for expected in [
            "ut99",
            "ase-tactical-ops",
            "ase-medal-of-honor-pacific-assault",
            "ase-medal-of-honor-pacific-assault-demo",
        ] {
            assert!(rows.iter().any(|row| row.game == expected), "{rows:?}");
        }
    }

    #[test]
    fn lan_separates_binary_gamespy_demos_and_sof2_protocols() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = socket.local_addr().unwrap();
        for (tag, port) in [("tribesvd", "0"), ("feard", "27888"), ("tribesv", "7777")] {
            let mut reply = vec![0];
            reply.extend(crate::gamespy2::REQUEST_ID);
            reply.extend_from_slice(format!("gamename\0{tag}\0hostport\0{port}\0\0").as_bytes());
            sender.send_to(&reply, target).unwrap();
        }
        for protocol in [2001, 2002, 2004] {
            let mut packet = b"\xff\xff\xff\xffinfoResponse\n".to_vec();
            packet.extend_from_slice(format!(r"\gamename\sof2mp\protocol\{protocol}").as_bytes());
            sender.send_to(&packet, target).unwrap();
        }
        let rows = collect_replies(&socket, Duration::from_millis(100)).unwrap();
        assert_eq!(rows.len(), 3, "{rows:?}");
        for id in ["ase-fear-demo", "ase-soldier-of-fortune-2-mp-test", "sof2"] {
            assert!(rows.iter().any(|row| row.game == id));
        }
    }

    #[test]
    fn classic_gamespy_discovery_recognizes_tags_and_blood2_status_socket() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = socket.local_addr().unwrap();
        let source = sender.local_addr().unwrap();
        let game_port = source.port() - 166;
        for reply in [
            format!(r"\gamename\Blood2\hostport\{game_port}\final\"),
            format!(r"\gsgamename\blood2\hostport\{game_port}\final\"),
            r"\gamename\bz2\final\".into(),
            r"\gamename\bzcc\final\".into(),
        ] {
            sender.send_to(reply.as_bytes(), target).unwrap();
        }
        let rows = collect_replies(&socket, Duration::from_millis(150)).unwrap();
        assert_eq!(rows.len(), 2, "{rows:?}");
        for (game, port) in [
            ("ase-blood-2", game_port),
            ("ase-battlezone-ii", source.port()),
        ] {
            assert!(rows.contains(&LanServer {
                game: game.into(),
                address: format!("127.0.0.1:{port}"),
            }));
        }
    }

    #[test]
    fn gamespy_lan_distinguishes_classic_editions_and_checks_shared_ports() {
        for (packet, query_port, expected) in [
            (
                r"\gsgamename\il2sturmovikfb\gamename\IL2Sturmovik\final\",
                21000,
                Some(("ase-il-2-sturmovik", 21000)),
            ),
            (
                r"\gsgamename\il2sturmovikfb\final\",
                21000,
                Some(("ase-il-2-sturmovik-forgotten-battles", 21000)),
            ),
            (
                r"\gamename\kiss\hostport\42972\final\",
                42973,
                Some(("ase-kiss-psycho-circus", 42973)),
            ),
            (
                r"\gamename\opflash\hostport\2234\final\",
                2235,
                Some(("ase-operation-flashpoint", 2234)),
            ),
            (
                r"\gamename\\gsgamename\BZ2\final\",
                17771,
                Some(("ase-battlezone-ii", 17771)),
            ),
            (
                r"\gamename\\gsgamename\Blood2\hostport\27888\final\",
                28054,
                Some(("ase-blood-2", 27888)),
            ),
            (
                r"\gamename\\gsgamename\IL2Sturmovik\final\",
                21000,
                Some(("ase-il-2-sturmovik", 21000)),
            ),
            (
                r"\gamename\  \gsgamename\il2sturmovikfb\final\",
                21000,
                Some(("ase-il-2-sturmovik-forgotten-battles", 21000)),
            ),
            (
                r"\gamename\\gsgamename\kiss\hostport\42972\final\",
                42973,
                Some(("ase-kiss-psycho-circus", 42973)),
            ),
            (
                r"\gamename\\gsgamename\opflashr\hostport\2234\final\",
                2235,
                Some(("ase-operation-flashpoint-resistance", 2234)),
            ),
            (r"\gamename\bz2\gsgamename\bzcc\final\", 17771, None),
            (r"\gamename\blood2\gsgamename\shogo\final\", 27888, None),
            (r"\gamename\bzcc\final\", 7778, None),
            (
                r"\hostname\Legacy UT Server\final\",
                7778,
                Some(("ut99", 7778)),
            ),
        ] {
            assert_eq!(gamespy_lan_server(packet.as_bytes(), query_port), expected);
        }
    }

    #[test]
    fn discovery_only_games_are_identified_by_lan_replies() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = socket.local_addr().unwrap();
        let games: Vec<_> = crate::catalog::games()
            .iter()
            .filter(|game| game.supports_lan_discovery_only())
            .collect();
        assert_eq!(games.len(), 10);
        for game in &games {
            let tag = &game.gamespy_name;
            let key = match tag.as_str() {
                "contractjack" | "fearxp2" => "gsgamename",
                _ => "gamename",
            };
            let packet = match game.protocol {
                crate::catalog::Protocol::Gamespy => format!(r"\{key}\{tag}\final\").into_bytes(),
                crate::catalog::Protocol::Gamespy2 => {
                    let mut data = vec![0];
                    data.extend(crate::gamespy2::REQUEST_ID);
                    data.extend(format!("{key}\0{tag}\0hostport\0{}\0\0", 27888).bytes());
                    data
                }
                _ if game.id == "ase-devastation" => b"devastation 7787".to_vec(),
                _ => panic!("missing LAN fixture for {}", game.id),
            };
            sender.send_to(&packet, target).unwrap();
        }
        let rows = collect_replies(&socket, Duration::from_millis(200)).unwrap();
        for game in games {
            assert!(rows.iter().any(|row| row.game == game.id), "{}", game.id);
        }
    }

    #[test]
    fn gamespy_lan_uses_the_same_edition_checks_as_manual_queries() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = socket.local_addr().unwrap();
        for tag in [
            "bgate",
            "bgate2",
            "bg2bhaal",
            "RalliSportChallenge",
            "rallisportchallenge",
            "dh4",
            "dh5",
            "bogus",
            "",
        ] {
            sender
                .send_to(format!(r"\gamename\{tag}\final\").as_bytes(), target)
                .unwrap();
        }
        let rows = collect_replies(&socket, Duration::from_millis(100)).unwrap();
        assert_eq!(rows.len(), 6, "{rows:?}");
        for id in [
            "ase-baldur-s-gate",
            "ase-baldur-s-gate-2",
            "ase-baldur-s-gate-2-throne-of-bhaal",
            "ase-rallisport-challenge",
            "ase-deer-hunter-4",
            "ase-deer-hunter-5",
        ] {
            assert!(rows.contains(&LanServer {
                game: id.into(),
                address: sender.local_addr().unwrap().to_string()
            }));
        }
    }

    #[test]
    fn lan_separates_flashpoint_editions_and_xmp_from_ut() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = client.local_addr().unwrap();
        let source = UdpSocket::bind("127.0.0.1:0").unwrap();
        let query = source.local_addr().unwrap();
        for tag in ["opflash", "opflashr"] {
            source
                .send_to(format!(r"\gamename\{tag}\final\").as_bytes(), target)
                .unwrap();
        }
        // A rules packet alone must not create a spurious UT2003 row.
        source.send_to(&[0x7e, 0, 0, 0, 1], target).unwrap();
        for class in ["XMPGameDemo", "XMPGame"] {
            let mut packet = vec![0x7e, 0, 0, 0, 0];
            packet.extend([0; 15]); // id, IP, ports, empty name and map
            packet.push((class.len() + 1) as u8);
            packet.extend(class.as_bytes());
            packet.extend([0; 9]); // terminator and player counts
            source.send_to(&packet, target).unwrap();
        }
        let found = collect_replies(&client, Duration::from_millis(100)).unwrap();
        assert_eq!(found.len(), 4, "{found:?}");
        for (game, port) in [
            ("ase-operation-flashpoint", query.port() - 1),
            ("ase-operation-flashpoint-resistance", query.port() - 1),
            ("ase-unreal-2-xmp-demo", query.port()),
            ("ase-unreal-2-xmp", query.port()),
        ] {
            assert!(found.contains(&LanServer {
                game: game.into(),
                address: format!("127.0.0.1:{port}")
            }));
        }
    }

    #[test]
    fn lan_rejects_retail_battlefield_and_separates_chaos_theory_modes() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        for (tag, port, mod_id) in [
            ("bf1942", "14567", "bf1942"),
            ("bf1942", "14568", "XPack2"),
            ("scct", "8888", ""),
            ("scctc", "8890", ""),
        ] {
            let mut packet = b"EYE1".to_vec();
            for v in [
                tag,
                port,
                "Test",
                "conquest",
                "Hellendoorn",
                "v1.45",
                "0",
                "0",
                "16",
                "gameId",
                mod_id,
                "",
            ] {
                packet.push((v.len() + 1) as u8);
                packet.extend_from_slice(v.as_bytes());
            }
            sender
                .send_to(&packet, client.local_addr().unwrap())
                .unwrap();
        }
        let rows = collect_replies(&client, Duration::from_millis(100)).unwrap();
        assert_eq!(rows.len(), 3, "{rows:?}");
        for (id, port) in [
            ("ase-battlefield-1942-secret-weapons-demo", 14568),
            ("ase-splinter-cell-chaos-theory-versus", 8888),
            ("ase-splinter-cell-chaos-theory-coop", 8890),
        ] {
            assert!(rows.contains(&LanServer {
                game: id.into(),
                address: format!("127.0.0.1:{port}")
            }));
        }
    }

    #[test]
    fn lan_distinguishes_versions_and_keeps_compatible_clients() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        for (tag, version) in [
            ("igi2", "0.9"),
            ("xpandrally", "0.9.0.0en"),
            ("purge", "1.2d"),
            ("crc2005", "1"),
            ("crc2005", "1"),
            ("igi2", ""),
        ] {
            let mut packet = b"EYE1".to_vec();
            for v in [
                tag, "23000", "Host", "mode", "map", version, "0", "0", "16", "",
            ] {
                packet.push((v.len() + 1) as u8);
                packet.extend_from_slice(v.as_bytes());
            }
            sender
                .send_to(&packet, client.local_addr().unwrap())
                .unwrap();
        }
        let rows = collect_replies(&client, Duration::from_millis(100)).unwrap();
        assert_eq!(rows.len(), 5, "{rows:?}");
        for id in [
            "ase-igi2-demo",
            "ase-xpand-rally-demo",
            "ase-purge-demo",
            "ase-cross-racing-championship-2005",
            "ase-cross-racing-championship-2005-demo",
        ] {
            let port = if id == "ase-purge-demo" {
                sender.local_addr().unwrap().port()
            } else {
                23000
            };
            assert!(rows.contains(&LanServer {
                game: id.into(),
                address: format!("127.0.0.1:{port}")
            }));
        }
    }

    #[test]
    fn lan_distinguishes_medal_of_honor_demos_from_retail() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let host = UdpSocket::bind("127.0.0.1:0").unwrap();
        for (version, protocol, id) in [
            (
                "Medal of Honor Allied Assault 1.00 win-x86 Dec 12 2001",
                6,
                Some("ase-medal-of-honor-demo"),
            ),
            ("Medal of Honor Allied Assault 1.11", 6, None),
            (
                "Medal of Honor: Breakthrough Demo 0.30",
                16,
                Some("ase-medal-of-honor-breakthrough-demo"),
            ),
        ] {
            let reply = [
                b"\xff\xff\xff\xff\x01statusResponse\n".as_slice(),
                format!("\\challenge\\openase\\version\\{version}\\protocol\\{protocol}\n")
                    .as_bytes(),
            ]
            .concat();
            host.send_to(&reply, client.local_addr().unwrap()).unwrap();
            let found = collect_replies(&client, Duration::from_millis(100)).unwrap();
            assert_eq!(found.len(), usize::from(id.is_some()));
            if let Some(id) = id {
                assert_eq!(found[0].game, id);
                assert_eq!(found[0].address, host.local_addr().unwrap().to_string());
            }
        }
    }

    #[test]
    fn lan_matches_game_tags_and_merges_devastation_beacons() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = client.local_addr().unwrap();
        let beacon = UdpSocket::bind("127.0.0.1:0").unwrap();
        let status = UdpSocket::bind("127.0.0.1:0").unwrap();
        for invalid in [
            "devastation 10",
            "devastation 9",
            "devastation 7787 extra",
            "other 7787",
        ] {
            assert_eq!(devastation_port(invalid.as_bytes()), None);
        }
        beacon.send_to(b"devastation 7787\0", target).unwrap();
        beacon.send_to(b"devastation 7797", target).unwrap();
        for (tag, port) in [
            ("devastation", "7777"),
            ("farcry", "49001"),
            ("chaserd", "3000"),
            ("test", "500"),
        ] {
            let mut reply = b"EYE1".to_vec();
            for value in [tag, port, "Server", "DM", "map", "1", "0", "0", "16", ""] {
                reply.push((value.len() + 1) as u8);
                reply.extend_from_slice(value.as_bytes());
            }
            status.send_to(&reply, target).unwrap();
        }
        let found = collect_replies(&client, Duration::from_millis(100)).unwrap();
        assert_eq!(found.len(), 4);
        for (id, port) in [
            ("ase-chaser-demo", 3000),
            ("ase-devastation", 7777),
            ("ase-devastation", 7787),
            ("ase-far-cry", 49001),
        ] {
            assert!(found.contains(&LanServer {
                game: id.into(),
                address: format!("127.0.0.1:{port}"),
            }));
        }
    }

    #[test]
    fn descent3_replies_use_the_sender_address_and_ignore_invalid_or_duplicate_packets() {
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let destination = client.local_addr().unwrap();
        // A complete MP_GAME_INFO with four empty strings and zeroed numeric fields.
        let mut reply = vec![1, 31, 0, 0];
        reply.extend_from_slice(&[0; 16]);
        reply.extend_from_slice(&[1, 0, 1, 0, 1, 0, 1, 0]);
        reply.extend_from_slice(&[0; 16]);
        reply[2] = (reply.len() - 1) as u8;
        server.send_to(&reply[..20], destination).unwrap();
        server.send_to(&reply, destination).unwrap();
        server.send_to(&reply, destination).unwrap();
        let found = collect_replies(&client, Duration::from_millis(100)).unwrap();
        assert_eq!(
            found,
            [LanServer {
                game: String::from("descent3"),
                address: server.local_addr().unwrap().to_string(),
            }]
        );
    }
}
