//! Shortened A2S_INFO replies from public servers queried on 2026-12-20.
use openase::a2s::{lan_game, parse_info};

#[test]
fn steam_games_require_matching_directory_and_app() {
    for (id, folder, title, short, app) in [
        ("tf2", "tf", "Team Fortress", 440u16, 440u64),
        ("quakelive", "baseq3", "Free For All", 0, 282_440),
    ] {
        let mut packet = format!("I\x11Host\0map\0{folder}\0{title}\0").into_bytes();
        packet.extend(short.to_le_bytes());
        packet.extend(b"\x02\x18\0dl\0\x01version\0");
        if short == 0 {
            assert_eq!(lan_game(&parse_info(&packet).unwrap()), None);
        }
        // EDF includes the port, server SteamID, keywords and game ID.
        packet.extend(b"\xb1\x38\x6d12345678tags\0");
        packet.extend(app.to_le_bytes());
        let mut info = parse_info(&packet).unwrap();
        assert_eq!(lan_game(&info), Some(id));
        info.app_id = 20;
        assert_eq!(lan_game(&info), None);
    }
}
