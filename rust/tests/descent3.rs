//! Offline protocol tests using captured and synthetic direct-IP replies.
use openase::descent3::{STATUS_REQUEST, parse_status};

// MP_GAME_INFO reply from the TseTseFly direct-IP list, 2026-12-10.
const CAPTURED_STATUS: &[u8] =
    b"\x01\x1fe\x00\x00\x00\x00\x00\x00\x00/\x08\x00\x00\x00\x00\x00\x00\x00\x00\x20\
    DF.NET - TseTseFly 3 [1.5 2024]\x00\rcoliseum.mn3\x00\tcoliseum\x00\x08Anarchy\x00\
    \x01\x00\x00\x00\x08\x00\x00\x00\x00\x00#\x92\x02\x00\x01\x02";

fn packet() -> Vec<u8> {
    let mut p = vec![1, 31, 0, 0];
    p.extend_from_slice(&[0; 16]);
    for value in ["Server", "map.mn3", "Map title", "anarchy"] {
        p.push((value.len() + 1) as u8);
        p.extend_from_slice(value.as_bytes());
        p.push(0);
    }
    p.extend_from_slice(&1u16.to_le_bytes());
    p.extend_from_slice(&4u16.to_le_bytes());
    p.extend_from_slice(&20u16.to_le_bytes());
    p.extend_from_slice(&[0; 4]);
    p.extend_from_slice(&42u32.to_le_bytes());
    p.extend_from_slice(&[1, 3]);
    let len = (p.len() - 1) as u16;
    p[2..4].copy_from_slice(&len.to_le_bytes());
    p
}

#[test]
fn decodes_status_and_join_port() {
    assert_eq!(STATUS_REQUEST, &[1, 30, 11, 0, 0, 0, 0, 0, 10, 0, 0, 0]);
    let server = parse_status("descent3", "188.40.82.48", 2095, CAPTURED_STATUS).unwrap();
    assert_eq!(
        (
            server.name.as_str(),
            server.map.as_str(),
            server.game_type.as_str()
        ),
        ("DF.NET - TseTseFly 3 [1.5 2024]", "coliseum", "Anarchy")
    );
    assert_eq!(
        (server.num_players, server.max_players, server.join_port),
        (0, Some(8), 2095)
    );
    assert_eq!(server.rules["mission"], "coliseum.mn3");
    assert_eq!(server.rules["flags"], "168483");
}

#[test]
fn rejects_truncations_and_wrong_headers() {
    let p = packet();
    for i in 0..p.len() {
        assert!(parse_status("d3", "127.0.0.1", 2092, &p[..i]).is_err());
    }
    let mut bad = p.clone();
    bad[1] = 30;
    assert!(parse_status("d3", "127.0.0.1", 2092, &bad).is_err());
    let mut bad = p.clone();
    bad[20] = 255;
    assert!(parse_status("d3", "127.0.0.1", 2092, &bad).is_err());
    let mut bad = p.clone();
    bad[27] = b'x';
    assert!(parse_status("d3", "127.0.0.1", 2092, &bad).is_err());
    let mut bad = p.clone();
    let n = bad.len();
    bad[n - 10] = 1;
    assert!(parse_status("d3", "127.0.0.1", 2092, &bad).is_err());
}
