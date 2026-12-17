//! Loopback verification of DirectPlay 4 UDP enumeration and TCP responses.

use openase::{catalog, directplay};
use std::{
    io::{self, Write},
    net::{Ipv4Addr, TcpStream, UdpSocket},
    thread,
    time::Duration,
};

const AOK_GUID: [u8; 16] = [
    0x60, 0xa2, 0x69, 0xfb, 0x31, 0x50, 0xd3, 0x11, 0xa2, 0xd4, 0x00, 0x60, 0x97, 0xba, 0x65, 0x50,
];
const AOC_GUID: [u8; 16] = [
    0x3f, 0x3f, 0xe9, 0x5d, 0x90, 0xfc, 0xe1, 0x4e, 0xae, 0x5a, 0x63, 0xda, 0xfa, 0x05, 0x59, 0x50,
];

fn reply(guid: [u8; 16]) -> Vec<u8> {
    // Fixed layout and envelope-relative NameOffset are taken from the sample
    // in the Microsoft DirectPlay 4 specifications, §4.2.
    let mut packet = vec![0; 112];
    packet.extend(
        "Partie privée 🏰\0"
            .encode_utf16()
            .flat_map(u16::to_le_bytes),
    );
    let header = 0xfab0_0000 | packet.len() as u32;
    packet[..4].copy_from_slice(&header.to_le_bytes());
    packet[4..8].copy_from_slice(&[2, 0, 0x09, 0x04]); // AF_INET, port 2308
    packet[20..28].copy_from_slice(b"play\x01\x00\x0e\x00");
    packet[28..32].copy_from_slice(&80u32.to_le_bytes());
    packet[32..36].copy_from_slice(&0x400u32.to_le_bytes());
    packet[52..68].copy_from_slice(&guid);
    packet[68..72].copy_from_slice(&8u32.to_le_bytes());
    packet[72..76].copy_from_slice(&2u32.to_le_bytes());
    packet[108..112].copy_from_slice(&92u32.to_le_bytes());
    packet
}

fn verify_exchange(id: &str, guid: [u8; 16], other_guid: [u8; 16]) {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let port = socket.local_addr().unwrap().port();
    let host = thread::spawn(move || {
        let mut buf = [0; 128];
        let (size, source) = socket.recv_from(&mut buf).unwrap();
        assert_eq!(size, 52);
        assert_eq!(buf[..6], [52, 0, 0xb0, 0xfa, 2, 0]);
        assert_eq!(&buf[8..20], &[0; 12]);
        assert_eq!(&buf[20..28], b"play\x02\x00\x0e\x00");
        assert_eq!(&buf[28..44], &guid);
        assert_eq!(&buf[44..52], &[0, 0, 0, 0, 2, 0, 0, 0]);
        let callback_port = u16::from_be_bytes([buf[6], buf[7]]);
        assert!((2300..=2400).contains(&callback_port));
        let callback = (source.ip(), callback_port);

        let mut wrong_game = reply(other_guid);
        wrong_game[72..76].copy_from_slice(&5u32.to_le_bytes());
        TcpStream::connect(callback)
            .unwrap()
            .write_all(&wrong_game)
            .unwrap();
        let mut malformed = reply(guid);
        malformed[108..112].copy_from_slice(&u32::MAX.to_le_bytes());
        malformed[72..76].copy_from_slice(&7u32.to_le_bytes());
        TcpStream::connect(callback)
            .unwrap()
            .write_all(&malformed)
            .unwrap();
        let response = reply(guid);
        let mut stream = TcpStream::connect(callback).unwrap();
        stream.write_all(&response[..2]).unwrap();
        thread::sleep(Duration::from_millis(10));
        stream.write_all(&response[2..]).unwrap();
    });

    let game = catalog::game(id).unwrap();
    assert_eq!(game.default_port, directplay::PORT);
    let server = openase::query::query_server(
        game,
        "127.0.0.1",
        port,
        &openase::query::QueryOptions {
            timeout: Duration::from_secs(2),
            retries: 0,
            ..Default::default()
        },
    );
    host.join().unwrap();
    assert!(server.online);
    assert_eq!(server.game, id);
    assert_eq!(server.name, "Partie privée 🏰");
    assert_eq!((server.port, server.join_port), (port, 2308));
    assert_eq!((server.num_players, server.max_players), (2, Some(8)));
    assert!(server.password);
}

#[test]
fn enumerates_catalog_editions() {
    verify_exchange(
        "ase-cossacks",
        [
            0x60, 0xb0, 0xfd, 0x5b, 0xa4, 0x6, 0xd0, 0x11, 0x9c, 0x4f, 0x0, 0xa0, 0xc7, 0x5, 0x47,
            0x5f,
        ],
        AOK_GUID,
    );
    verify_exchange(
        "ase-praetorians",
        [
            0x14, 0x13, 0x3e, 0xc9, 0x6c, 0xac, 0xe4, 0x49, 0xac, 0x64, 0x14, 0xf6, 0x35, 0x8f,
            0x88, 0x1a,
        ],
        AOK_GUID,
    );
    verify_exchange(
        "ase-praetorians-demo",
        [
            0x67, 0x64, 0x75, 0xde, 0xbd, 0x2c, 0x2a, 0x43, 0x88, 0x6, 0xd0, 0xc7, 0x9d, 0x7a,
            0xb9, 0xfb,
        ],
        AOK_GUID,
    );

    verify_exchange("ase-age-of-empires-ii", AOK_GUID, AOC_GUID);
    verify_exchange("ase-age-of-empires-ii-the-conquerors", AOC_GUID, AOK_GUID);
}

#[test]
fn missing_tcp_callback_times_out() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let game = catalog::game("ase-age-of-empires-ii").unwrap();
    let result = directplay::status(game, "127.0.0.1", port, Duration::from_millis(25));
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
}
