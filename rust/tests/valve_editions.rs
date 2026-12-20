//! A2S_INFO examples based on public replies from 2026-12-17.
//! Names, maps and unrelated optional fields are shortened for clarity.
use openase::a2s::{lan_game, parse_info};

fn info(folder: &str, title: &str, version: &str, short: u16) -> Vec<u8> {
    let mut packet = format!("I\x11Host\0map\0{folder}\0{title}\0").into_bytes();
    packet.extend(short.to_le_bytes());
    packet.extend(b"\0 \0dl\0\x01");
    packet.extend(version.bytes());
    packet.push(0);
    packet
}

#[test]
fn public_editions_and_optional_fields() {
    for (game, app, folder, title, version, short) in [
        ("cs2", 730u32, "csgo", "Counter-Strike 2", "1.42.0.2", 730),
        (
            "csgo",
            4465480,
            "csgo",
            "Counter-Strike: Global Offensive",
            "1.38.8.1",
            0x2348,
        ),
        (
            "svencoop",
            225840,
            "svencoop",
            "Sven Co-op 5.26",
            "5.0.1.8",
            0,
        ),
        ("blackmesa", 362890, "bms", "Black Mesa", "100002", 0),
        ("hldms", 360, "hl1mp", "Half-Life 1", "11345314", 360),
    ] {
        let mut packet = info(folder, title, version, short);
        let start = packet.len();
        packet.extend(b"\xf1\x87i12345678\x88iTV\0secure\0");
        packet.extend((u64::from(app) | 1 << 40).to_le_bytes());
        let reply = parse_info(&packet).unwrap();
        assert_eq!(reply.app_id, app);
        assert_eq!(lan_game(&reply), Some(game));
        for n in start + 1..packet.len() {
            assert!(parse_info(&packet[..n]).is_err());
        }
        let truncated = info(folder, title, version, app as u16);
        assert_eq!(lan_game(&parse_info(&truncated).unwrap()), Some(game));
    }
}

#[test]
fn shared_directory_and_ambiguous_replies() {
    for (folder, app, version, expected) in [
        ("csgo", 730, "1.38.8.1", Some("csgo")),
        ("csgo", 730, "1.39.4.8", Some("cs2")),
        ("csgo", 730, "1.38.6.2", None),
        ("csgo", 730, "2.0", Some("cs2")),
        ("csgo", 10, "1.42.0.2", None),
        ("cstrike", 240, "", Some("css")),
        ("cstrike", 10, "", Some("cs16")),
        ("hl2mp", 320, "", Some("hl2dm")),
        ("custom", 320, "", Some("ase-half-life-2-source-mods")),
        ("unknown", 0, "", None),
    ] {
        let reply = parse_info(&info(folder, "", version, app)).unwrap();
        assert_eq!(lan_game(&reply), expected);
    }
}

#[test]
fn rejects_a_different_edition_before_requesting_players() {
    use std::{net::UdpSocket, time::Duration};
    for game in ["csgo", "tf2", "quakelive"] {
        let timeout = Duration::from_secs(2);
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        server.set_read_timeout(Some(timeout)).unwrap();
        let port = server.local_addr().unwrap().port();
        let responder = std::thread::spawn(move || {
            let mut buf = [0; 128];
            let (_, client) = server.recv_from(&mut buf).unwrap();
            let mut reply = vec![0xff; 4];
            reply.extend(info("csgo", "Counter-Strike 2", "1.42.0.2", 730));
            server.send_to(&reply, client).unwrap();
        });
        let err = openase::a2s::status(game, "127.0.0.1", port, timeout).unwrap_err();
        responder.join().unwrap();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    }
}
