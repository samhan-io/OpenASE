use openase::vcmp;
use std::time::Duration;

#[test]
fn queries_player_names_on_loopback() {
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let port = socket.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let mut buf = [0; 128];
        let (len, peer) = socket.recv_from(&mut buf).unwrap();
        assert_eq!(&buf[..4], b"VCMP");
        assert_eq!(buf[10], b'c');
        let mut response = buf[..len].to_vec();
        response[..4].copy_from_slice(b"MP04");
        response.extend_from_slice(&[2, 0, 3, b'B', b'o', b'b', 3, b'A', b'n', b'n']);
        socket.send_to(&response, peer).unwrap();
    });
    let players = vcmp::players("127.0.0.1", port, Duration::from_secs(2)).unwrap();
    assert_eq!(
        players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
        ["Bob", "Ann"]
    );
    server.join().unwrap();
}

#[test]
fn unavailable_roster_keeps_population_and_ping() {
    use openase::{
        catalog::game,
        query::{QueryOptions, query_details},
    };
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let timeout = Duration::from_secs(2);
    socket.set_read_timeout(Some(timeout)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let fixture = std::thread::spawn(move || {
        for opcode in *b"iic" {
            let mut buf = [0; 128];
            let (len, peer) = socket.recv_from(&mut buf).unwrap();
            assert_eq!(buf[10], opcode);
            let mut response = buf[..len].to_vec();
            response[..4].copy_from_slice(b"MP04");
            if opcode == b'i' {
                response.extend_from_slice(&[0; 13]);
                response.extend_from_slice(&[11, 0, 100, 0]);
                response.extend_from_slice(&[0; 12]);
            } else {
                // Incomplete player entry must never replace good status data.
                response.extend_from_slice(&[1, 0, 5, b'A']);
            }
            socket.send_to(&response, peer).unwrap();
        }
    });
    let row = query_details(
        game("vcmp").unwrap(),
        "127.0.0.1",
        port,
        &QueryOptions {
            timeout,
            pings: 2,
            retries: 0,
        },
    );
    fixture.join().unwrap();
    assert!(row.online && row.ping.is_some() && row.players.is_empty());
    assert_eq!((row.num_players, row.max_players), (11, Some(100)));
}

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
