//! Offline Red Faction protocol checks.
use openase::redfaction::{master_list, parse_status};
use std::{net::UdpSocket, time::Duration};

// Public game-info response from FactionFiles.com [Run], 2026-12-17.
const REPLY: &[u8] =
    b"\x00\x018\x00\x89FactionFiles.com [Run]\x00\x02\x00 Oh Shit ! Will this stop ?\x00\x00\x03";

#[test]
fn game_info() {
    let s = parse_status("redfaction", "localhost", 7755, REPLY).unwrap();
    assert_eq!(s.name, "FactionFiles.com [Run]");
    assert_eq!(s.map, "Oh Shit ! Will this stop ?");
    assert_eq!(s.game_type, "Team Deathmatch");
    assert_eq!((s.num_players, s.max_players), (0, Some(32)));
    assert!(s.online && !s.password);
    for n in 0..REPLY.len() {
        let mut short = REPLY[..n].to_vec();
        if n >= 4 {
            short[2] = (n - 4) as u8;
        }
        assert!(parse_status("redfaction", "localhost", 7755, &short).is_err());
    }
}

#[test]
fn tracker_acknowledges_duplicate_batches_and_end() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = socket.local_addr().unwrap();
    let timeout = Duration::from_secs(3);
    socket.set_read_timeout(Some(timeout)).unwrap();
    let tracker = std::thread::spawn(move || {
        let mut buf = [0; 64];
        let (n, peer) = socket.recv_from(&mut buf).unwrap();
        assert_eq!(&buf[..n], &[2, 6, 5, 0, 0, 0, 0, 0, 10, 0, 0]);
        let batch = [
            2, 6, 6, 0, 232, 3, 22, 0, 21, 0, 1, 1, 0, 0, 0, 192, 0, 2, 1, 30, 75,
        ];
        for packet in [&batch[..], &batch[..], &[2, 6, 7, 0, 233, 3, 22, 0, 10, 0]] {
            socket.send_to(packet, peer).unwrap();
            let (n, _) = socket.recv_from(&mut buf).unwrap();
            assert_eq!(&buf[..n], &[2, 6, 1, 0, packet[4], 3, 22, 0, 10, 0, 0]);
        }
    });
    let list = master_list(&addr.to_string(), timeout).unwrap();
    tracker.join().unwrap();
    assert_eq!(list, ["192.0.2.1:7755"]);
}
