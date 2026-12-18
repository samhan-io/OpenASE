use openase::vcmp;
use std::time::Duration;

#[test]
fn parses_vcmp_status() {
    let mut packet = b"MP04\x7f\0\0\x01\x00\x20i".to_vec();
    packet.extend_from_slice(b"04rel006\0\0\0\0");
    packet.push(1);
    packet.extend_from_slice(&2u16.to_le_bytes());
    packet.extend_from_slice(&32u16.to_le_bytes());
    for value in ["Test server", "Deathmatch", "Vice City"] {
        packet.extend_from_slice(&(value.len() as u32).to_le_bytes());
        packet.extend_from_slice(value.as_bytes());
    }
    let server = vcmp::parse_status("vcmp", "127.0.0.1", 8192, &packet).unwrap();
    assert!(server.online);
    assert_eq!(server.name, "Test server");
    assert_eq!(server.game_type, "Deathmatch");
    assert_eq!(server.map, "Vice City");
    assert_eq!(server.num_players, 2);
    assert_eq!(server.max_players, Some(32));
    assert!(server.password);
}

#[test]
fn rejects_bad_vcmp_header() {
    assert!(vcmp::parse_status("vcmp", "127.0.0.1", 8192, b"bad").is_err());
}

#[test]
#[ignore = "requires external VC:MP directory and an online server"]
fn live_vcmp_directory_and_status() {
    let list =
        vcmp::master_list("https://master.vc-mp.org/servers/", Duration::from_secs(8)).unwrap();
    assert!(!list.is_empty());
    eprintln!("{} VC:MP endpoints", list.len());
    assert!(list.iter().take(10).any(|s| {
        let address = s.parse::<std::net::SocketAddr>().unwrap();
        vcmp::status(
            "vcmp",
            &address.ip().to_string(),
            address.port(),
            Duration::from_secs(2),
        )
        .is_ok()
    }));
}
