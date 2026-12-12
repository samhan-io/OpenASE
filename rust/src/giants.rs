//! Giants: Citizen Kabuto 1.5 community directory and DirectPlay 8 status.
//!
//! The directory route is defined by the patch's
//! [ServersController](https://github.com/ncblakely/GiantsTools/blob/534adc8db6dc72dc6110f7ce27fcc703824479b5/Giants.WebApi/Controllers/ServersController.cs).
//! The direct query follows Microsoft's [EnumQuery](https://learn.microsoft.com/en-us/openspecs/windows_protocols/mc-dplhp/f6e87f5c-716b-46a5-8061-8a22d391997f)
//! and [EnumResponse](https://learn.microsoft.com/en-us/openspecs/windows_protocols/mc-dplhp/ef5b29b4-cc5b-4aea-82a4-c0f55296f1a2).

use std::collections::BTreeMap;
use std::io;
use std::net::{Ipv4Addr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::catalog::Game;
use crate::model::{Listed, Player, Server};

const GAME_ID: &str = "ase-giants-citizen-kabuto";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DirectoryEntry {
    host_ip_address: Ipv4Addr,
    port: u16,
    session_name: String,
    map_name: String,
    game_type: String,
    num_players: i32,
    max_players: usize,
    game_state: String,
    #[serde(default)]
    player_info: Vec<DirectoryPlayer>,
}

#[derive(Deserialize)]
struct DirectoryPlayer {
    name: String,
    frags: i32,
}

fn parse_directory(body: &str) -> io::Result<Vec<Listed>> {
    let rows: Vec<serde_json::Value> = serde_json::from_str(body)?;
    let mut servers = BTreeMap::new();
    for row in rows {
        let Ok(entry) = serde_json::from_value::<DirectoryEntry>(row) else {
            continue;
        };
        if entry.port == 0
            || entry.host_ip_address.is_unspecified()
            || entry.host_ip_address.is_loopback()
            || entry.host_ip_address.is_private()
            || entry.host_ip_address.is_link_local()
            || entry.host_ip_address.is_multicast()
            || entry.host_ip_address.is_broadcast()
        {
            continue;
        }
        let mut server = Server::new(GAME_ID, &entry.host_ip_address.to_string(), entry.port);
        let address = server.address();
        let listed = servers
            .entry(address.clone())
            .or_insert_with(|| Listed::address(address));
        // The registry can return an unknown row with -1 players alongside a
        // populated row for the same endpoint. Keep a direct-query fallback.
        if entry.num_players < 0 || listed.preview.is_some() {
            continue;
        }
        server.listed = true;
        server.name = entry.session_name;
        server.map = entry.map_name;
        server.game_type = entry.game_type;
        server.num_players = entry.num_players as usize;
        server.max_players = Some(entry.max_players);
        server.rules.insert("gamestate".into(), entry.game_state);
        server.players = entry
            .player_info
            .into_iter()
            .map(|player| Player {
                name: player.name,
                score: player.frags,
                ..Player::default()
            })
            .collect();
        listed.preview = Some(server);
    }
    Ok(servers.into_values().collect())
}

/// Read the community directory. Preview rows hold native game ports.
pub fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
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
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    parse_directory(&body)
}

// DirectPlay wire bytes for Giants' application GUID A7625E10-1A96-11D2-9AFC-00600845E571.
const GIANTS_GUID: [u8; 16] = [
    0x10, 0x5e, 0x62, 0xa7, 0x96, 0x1a, 0xd2, 0x11, 0x9a, 0xfc, 0x00, 0x60, 0x08, 0x45, 0xe5, 0x71,
];
const ENUM_PAYLOAD: [u8; 2] = [0x56, 0x78];
const ENUM_HEADER_LEN: usize = 92;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

// DirectPlay's offsets are relative to the field immediately after EnumPayload.
fn response_field(packet: &[u8], offset: usize, len: usize) -> io::Result<Option<&[u8]>> {
    if offset == 0 && len == 0 {
        return Ok(None);
    }
    let field = offset
        .checked_add(4)
        .filter(|&start| start >= ENUM_HEADER_LEN)
        .and_then(|start| {
            start
                .checked_add(len)
                .and_then(|end| packet.get(start..end))
        })
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("invalid DirectPlay response field"))?;
    Ok(Some(field))
}

fn parse_status(game: &str, host: &str, port: u16, packet: &[u8]) -> io::Result<Server> {
    if packet.len() < ENUM_HEADER_LEN
        || packet[..4] != [0, 3, ENUM_PAYLOAD[0], ENUM_PAYLOAD[1]]
        || packet[76..92] != GIANTS_GUID
    {
        return Err(invalid("unexpected Giants DirectPlay response"));
    }
    let read =
        |offset: usize| u32::from_le_bytes(packet[offset..offset + 4].try_into().unwrap()) as usize;
    if read(12) != 0x50 {
        return Err(invalid(
            "unexpected DirectPlay application description size",
        ));
    }

    let mut server = Server::new(game, host, port);
    server.online = true;
    server.password = read(16) & 0x80 != 0;
    let max_players = read(20);
    server.max_players = (max_players != 0).then_some(max_players);
    // The Giants DirectPlay count includes the server instance.
    server.num_players = read(24).saturating_sub(1);
    if let Some(name) = response_field(packet, read(28), read(32))? {
        if name.len() % 2 != 0 || !name.ends_with(&[0, 0]) {
            return Err(invalid("invalid DirectPlay session name"));
        }
        let name: Vec<_> = name[..name.len() - 2]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect();
        server.name = String::from_utf16_lossy(&name);
    }

    // The Giants application-reserved data layout below was observed in the
    // 1.5 public server. Leave the map and mode empty for other layouts.
    // https://lancommander.app/GameServers/GiantsCitizenKabuto/#ports
    if let Some(data) = response_field(packet, read(52), read(56))?
        && data.len() == 56
        && data[0] == 0xff
    {
        let map = &data[20..52];
        let end = map.iter().position(|&byte| byte == 0).unwrap_or(map.len());
        server.map = crate::text::decode(&map[..end]);
        server.game_type = match data[1] {
            1 => "DMFullBase".into(), // Confirmed by the directory for the captured session.
            value => value.to_string(),
        };
    }
    Ok(server)
}

/// Query the game port using DirectPlay host enumeration.
pub fn status(
    game: &Game,
    host: &str,
    port: u16,
    timeout: Duration,
) -> io::Result<(Server, Duration)> {
    let target = (host, port)
        .to_socket_addrs()?
        .find(|address| address.is_ipv4())
        .ok_or_else(|| invalid("no IPv4 address"))?;
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    socket.connect(target)?;
    let mut request = [0; 21];
    request[..5].copy_from_slice(&[0, 2, ENUM_PAYLOAD[0], ENUM_PAYLOAD[1], 1]);
    request[5..].copy_from_slice(&GIANTS_GUID);
    let started = Instant::now();
    socket.send(&request)?;
    let mut packet = [0; 65535];
    let len = socket.recv(&mut packet)?;
    let elapsed = started.elapsed();
    Ok((parse_status(&game.id, host, port, &packet[..len])?, elapsed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_prefers_populated_row_and_keeps_native_port() {
        let entries = parse_directory(
            r#"[
                null,
                {"hostIpAddress":"127.0.0.1","port":19711,"sessionName":"Local","mapName":"",
                 "gameType":"","numPlayers":-1,"maxPlayers":20,"gameState":"unknown"},
                {"hostIpAddress":"192.0.2.1","port":19801,"sessionName":"Unknown","mapName":"",
                 "gameType":"","numPlayers":-1,"maxPlayers":20,"gameState":"unknown"},
                {"hostIpAddress":"192.0.2.1","port":19801,"sessionName":"Giants","mapName":"Grass",
                 "gameType":"DMFullBase","numPlayers":1,"maxPlayers":20,"gameState":"openplaying",
                 "playerInfo":[{"name":"Player","frags":4}]},
                {"hostIpAddress":"192.0.2.1","port":19802,"sessionName":"Unknown","mapName":"",
                 "gameType":"","numPlayers":-1,"maxPlayers":20,"gameState":"unknown"}
            ]"#,
        )
        .unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].address, "192.0.2.1:19801");
        let server = entries[0].preview.as_ref().unwrap();
        assert!(server.listed && !server.online && server.ping.is_none());
        assert_eq!(server.join_port, 19801);
        assert_eq!(server.players[0].score, 4);
        assert_eq!((server.num_players, server.max_players), (1, Some(20)));
        assert!(entries[1].preview.is_none());
        assert!(parse_directory("{}").is_err());
    }

    #[test]
    fn directplay_response_reports_the_session_and_rejects_bad_offsets() {
        // EnumResponse field layout captured from the public 1.5 server.
        let hex = concat!(
            "000356780000000000000000500000004100000014000000010000009000000034000000",
            "000000000000000000000000000000005800000038000000000000000000000000000000",
            "00000000105E62A7961AD2119AFC00600845E571FF010000E60530900500010000000000",
            "395AEB414D65636320762E204D656363202D204772617373000000000000000000000000",
            "8A00000052006500760065006E0074006F006E0020004400650064006900630061007400",
            "6500640020005300650072007600650072000000"
        );
        let mut packet: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|start| u8::from_str_radix(&hex[start..start + 2], 16).unwrap())
            .collect();
        let server = parse_status(GAME_ID, "192.0.2.1", 19711, &packet).unwrap();
        assert!(server.online && !server.password);
        assert_eq!(server.name, "Reventon Dedicated Server");
        assert_eq!(server.map, "Mecc v. Mecc - Grass");
        assert_eq!(server.game_type, "DMFullBase");
        assert_eq!((server.num_players, server.max_players), (0, Some(20)));
        assert!(parse_status(GAME_ID, "192.0.2.1", 19711, &packet[..90]).is_err());
        packet[2] ^= 1;
        assert!(parse_status(GAME_ID, "192.0.2.1", 19711, &packet).is_err());
        packet[2] ^= 1;
        packet[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_status(GAME_ID, "192.0.2.1", 19711, &packet).is_err());
    }
}
