//! Offline tests using synthetic DirectPlay enumeration replies.
use openase::freelancer::{STATUS_REQUEST, parse_status};

fn response() -> Vec<u8> {
    let mut data = vec![0; 92];
    data[..4].copy_from_slice(&[0, 3, 0x30, 0x12]);
    data[76..].copy_from_slice(&[
        0x26, 0xf0, 0x90, 0xa6, 0xf0, 0x26, 0x57, 0x4e, 0xac, 0xa0, 0xec, 0xf8, 0x68, 0xe4, 0x8d,
        0x21,
    ]);
    for (offset, value) in [(12, 80), (16, 192), (20, 33), (24, 3), (28, 88), (32, 8)] {
        data[offset] = value;
    }
    data.extend("G\u{e9}o\0".encode_utf16().flat_map(u16::to_le_bytes));
    data
}

#[test]
fn shadow_magic_requires_its_own_guid_and_counts_the_host() {
    use openase::{
        catalog,
        query::{QueryOptions, query_server},
    };
    use std::{net::UdpSocket, time::Duration};
    let game = catalog::game("ase-age-of-wonders-shadow-magic").unwrap();
    let guid = [
        0x54, 0x9b, 0xb3, 0xc1, 0x52, 0xd1, 0xf0, 0x49, 0x89, 0x37, 0xaf, 0x0d, 0x84, 0x76, 0x68,
        0xa4,
    ];
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let options = QueryOptions {
        pings: 1,
        retries: 0,
        timeout: Duration::from_secs(2),
    };
    socket.set_read_timeout(Some(options.timeout)).unwrap();
    let peer = std::thread::spawn(move || {
        let mut data = response();
        for matching in [false, true] {
            let mut buf = [0; 64];
            let (n, from) = socket.recv_from(&mut buf).unwrap();
            assert_eq!(buf[..5], [0, 2, 0x30, 0x12, 1]);
            assert_eq!(buf[5..n], guid);
            if matching {
                data[76..92].copy_from_slice(&guid);
            }
            socket.send_to(&data, from).unwrap();
        }
    });
    assert!(!query_server(game, "127.0.0.1", port, &options).online);
    let s = query_server(game, "127.0.0.1", port, &options);
    peer.join().unwrap();
    assert!(s.online && s.password);
    assert_eq!((s.num_players, s.max_players), (3, Some(33)));
}

#[test]
fn freelancer_identity_and_host_slot() {
    let data = response();
    assert_eq!(&STATUS_REQUEST[..5], &[0, 2, 0x30, 0x12, 1]);
    assert_eq!(&STATUS_REQUEST[5..], &data[76..92]);
    let s = parse_status("ase-freelancer", "localhost", 2302, &data).unwrap();
    assert_eq!(s.name, "G\u{e9}o");
    assert_eq!(
        (s.num_players, s.max_players, s.join_port),
        (2, Some(32), 2302)
    );
    assert!(s.password && s.online);
}

#[test]
fn reject_truncation_wrong_game_bad_ranges_and_counts() {
    let parse = |data: &[u8]| parse_status("ase-freelancer", "localhost", 2302, data);
    let data = response();
    for end in 0..data.len() {
        assert!(parse(&data[..end]).is_err());
    }
    for (index, value) in [
        (1, 2),
        (2, 0),
        (76, 1),
        (12, 0),
        (20, 2),
        (24, 0),
        (28, 87),
        (31, 255),
        (32, 7),
        (8, 1),
        (93, 0xd8),
    ] {
        let mut bad = data.clone();
        bad[index] = value;
        assert!(parse(&bad).is_err(), "offset {index}");
    }
}

#[test]
fn ranking_only_accepts_unique_public_ipv4_links() {
    use openase::freelancer::parse_directory;
    let mut html = String::new();
    for addr in [
        "localhost:2302",
        "127.0.0.1:2302",
        "10.0.0.1:1",
        "169.254.169.254:80",
        "100.65.0.1:80",
        "198.18.1.1:123",
        "224.1.2.3:123",
        "192.0.2.1:2302",
        "8.8.8.8:0",
        "8.8.8.8:65536",
        "[::1]:2302",
    ] {
        html.push_str(&format!("<a href=\"freelancer://{addr}\">server</a>"));
    }
    assert!(parse_directory(&html).is_err());
    for _ in 0..2 {
        html.push_str(r#"<a href="freelancer://37.230.137.109:2302">address</a>"#);
    }
    assert_eq!(parse_directory(&html).unwrap(), ["37.230.137.109:2302"]);
}
