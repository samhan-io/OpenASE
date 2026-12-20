//! Unreal II XMP status tests using packets assembled from the QStat decoder's
//! wire layout (https://sources.debian.org/src/qstat/2.15-6/qstat.c/#L21570).

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::unreal2::{parse_players, ping, server_from_packets, status};

const XMP: &str = "ase-unreal-2-xmp";
const DEMO: &str = "ase-unreal-2-xmp-demo";

#[test]
fn community_directory_only_applies_to_the_full_game() {
    use openase::catalog::{Master, game};
    assert!(
        matches!(game(XMP).unwrap().masters.as_slice(), [Master::Xmp{url}] if url == "https://xmpcommunity.com/ms/serverlist.xml")
    );
    assert!(game(DEMO).unwrap().masters.is_empty());
}

// Datagrams captured from the dedicated XMP demo server on localhost.
const DEMO_INFO: &[u8] = b"\x7e\x00\x00\x00\x00\x00\x00\x00\x00\x00\x71\xc2\x00\x00\x00\x00\x00\x00\x1bAnother U2:XMP Demo Server\x00\x0bXMP-Garden\x00\x0cXMPGameDemo\x00\x00\x00\x00\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00";
const DEMO_RULES: &[u8] = b"\x7e\x00\x00\x00\x01\x0bservermode\x00\x0adedicated\x00\x0aadminname\x00\x00\x0badminemail\x00\x00\x0eServerVersion\x00\x051001\x00\x0agamestats\x00\x06false\x00\x0cautobalance\x00\x05True\x00\x0bteamdamage\x00\x0450%\x00\x0crespawntime\x00\x0b25 seconds\x00\x0dprematchwait\x00\x0b60 seconds\x00\x0cvehiclemode\x00\x0asvehicles\x00";

#[test]
fn xmp_demo_player_capture_includes_team_class_and_artifact() {
    let players = parse_players(b"~\x00\x00\x00\x02\x00\x00\x00\x00\x00\x00\x00\x00\x06OAXmp\x009\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x03\x05team\x00\x87^\x00#\x00r\x01r\x00e\x00d\x00\x00\x00\x06class\x00\x05tech\x00\tartifact\x00\x06false\x00").unwrap();
    assert_eq!(players.len(), 1);
    assert_eq!(players[0].name, "OAXmp");
    assert_eq!(players[0].ping, Some(57));
}

fn write_string(packet: &mut Vec<u8>, value: &str) {
    assert!(value.len() < 63);
    packet.push((value.len() + 1) as u8);
    packet.extend_from_slice(value.as_bytes());
    packet.push(0);
}

fn info(game_type: &str) -> Vec<u8> {
    let mut packet = vec![0x7e, 0, 0, 0, 0];
    packet.extend_from_slice(&[0; 5]); // server ID and empty IP
    packet.extend_from_slice(&7777_u32.to_le_bytes());
    packet.extend_from_slice(&7778_u32.to_le_bytes());
    write_string(&mut packet, "XMP Test Server");
    write_string(&mut packet, "XMP-Garden");
    write_string(&mut packet, game_type);
    packet.extend_from_slice(&2_u32.to_le_bytes());
    packet.extend_from_slice(&12_u32.to_le_bytes());
    packet
}

fn players() -> Vec<u8> {
    let mut packet = vec![0x7e, 0, 0, 0, 2];
    for (name, ping, score) in [("Ranger", 57_u32, 18_i32), ("Gunner", 29, -3)] {
        packet.extend_from_slice(&[0; 8]); // player number and ID
        write_string(&mut packet, name);
        packet.extend_from_slice(&ping.to_le_bytes());
        packet.extend_from_slice(&score.to_le_bytes());
        packet.extend_from_slice(&[0; 4]); // stats ID
        packet.push(1);
        write_string(&mut packet, "class");
        write_string(&mut packet, name);
    }
    packet
}

#[test]
fn xmp_players_include_zero_ids_and_consume_properties() {
    let mut packet = players();
    let decoded = parse_players(&packet).unwrap();
    assert_eq!(decoded.len(), 2);
    assert_eq!(decoded[0].name, "Ranger");
    assert_eq!(decoded[0].ping, Some(57));
    assert_eq!(decoded[1].name, "Gunner");
    assert_eq!(decoded[1].score, -3);

    packet.pop();
    assert_eq!(parse_players(&packet).unwrap().len(), 1);
}

#[test]
fn xmp_status_distinguishes_the_demo_from_retail() {
    for (game, game_type, other) in [(XMP, "XMPGame", DEMO), (DEMO, "XMPGameDemo", XMP)] {
        let packets = [info(game_type), players()];
        let server = server_from_packets(game, "127.0.0.1", 7778, &packets).unwrap();
        assert_eq!(server.game_type, game_type);
        assert_eq!(server.join_port, 7777);
        assert_eq!(server.players.len(), 2);
        assert!(server_from_packets(other, "127.0.0.1", 7778, &packets).is_err());
        assert!(server_from_packets("ut2003", "127.0.0.1", 7778, &packets).is_err());
    }
}

#[test]
fn xmp_demo_status_decodes_the_dedicated_server_capture() {
    let packets = [DEMO_INFO, DEMO_RULES].map(<[u8]>::to_vec);
    let server = server_from_packets(DEMO, "127.0.0.1", 49778, &packets).unwrap();
    assert_eq!(server.name, "Another U2:XMP Demo Server");
    assert_eq!(server.map, "XMP-Garden");
    assert_eq!(server.join_port, 49777);
    assert_eq!(server.num_players, 0);
    assert_eq!(server.max_players, Some(16));
    assert_eq!(server.rules["servermode"], "dedicated");
    assert_eq!(server.rules["ServerVersion"], "1001");
}

#[test]
fn xmp_ping_and_status_send_the_ue2_query() {
    let server = UdpSocket::bind("127.0.0.1:0").unwrap();
    let timeout = Duration::from_secs(2);
    server.set_read_timeout(Some(timeout)).unwrap();
    let port = server.local_addr().unwrap().port();
    let worker = thread::spawn(move || {
        let info = info("XMPGameDemo");
        let rules = [0x7e, 0, 0, 0, 1];
        let players = players();
        let replies: [&[u8]; 3] = [&info, &rules, &players];
        let mut request = [0; 64];
        for expected_kind in [0_u8, 0, 1, 2] {
            let (len, client) = server.recv_from(&mut request).unwrap();
            assert_eq!(&request[..len], &[0x80, 0, 0, 0, expected_kind]);
            server
                .send_to(replies[usize::from(expected_kind)], client)
                .unwrap();
        }
    });

    ping("127.0.0.1", port, timeout).unwrap();
    let (server, _) = status(DEMO, "127.0.0.1", port, timeout).unwrap();
    assert_eq!(server.game_type, "XMPGameDemo");
    assert_eq!(server.players.len(), 2);
    worker.join().unwrap();
}
