//! Synthetic loopback replies from the layouts in Warfork/qfusion_old:
//! server/sv_main.c, revisions bae0c260, a4a2ba47 and d2fa7fcf.
use openase::{catalog, model::Server, quake2};
use std::{io, net::UdpSocket, thread, time::Duration};

fn query(reply: &'static [u8]) -> io::Result<Server> {
    let game = catalog::game("ase-qfusion").unwrap();
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    let port = socket.local_addr()?.port();
    let timeout = Duration::from_secs(2);
    socket.set_read_timeout(Some(timeout))?;
    let responder = thread::spawn(move || {
        let mut buf = [0; 128];
        let (size, peer) = socket.recv_from(&mut buf).unwrap();
        assert_eq!(&buf[..size], b"\xff\xff\xff\xffstatus\n");
        let (size, sender) = socket.recv_from(&mut buf).unwrap();
        assert_eq!(peer, sender);
        assert_eq!(&buf[..size], b"\xff\xff\xff\xffgetinfo openase\n");
        socket.send_to(reply, peer).unwrap();
    });
    let result = quake2::status(game, "127.0.0.1", port, timeout);
    responder.join().unwrap();
    result.map(|(server, _)| server)
}

#[test]
fn private_r10_server_reports_counts_without_a_roster() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let responder = thread::spawn(move || {
        let mut buf = [0; 128];
        for _ in 0..2 {
            socket.recv_from(&mut buf).unwrap();
        }
        let (size, peer) = socket.recv_from(&mut buf).unwrap();
        assert_eq!(&buf[..size], b"\xff\xff\xff\xffinfo 43 full empty\n");
        socket
            .send_to(
                b"\xff\xff\xff\xffinfo\n       LAN Arena ravendelux  2/ 8\n",
                peer,
            )
            .unwrap();
    });
    let (server, _) = quake2::status(
        catalog::game("ase-qfusion").unwrap(),
        "127.0.0.1",
        port,
        Duration::from_millis(400),
    )
    .unwrap();
    responder.join().unwrap();
    assert_eq!(server.name, "LAN Arena");
    assert_eq!(server.map, "ravendelux");
    assert_eq!((server.num_players, server.max_players), (2, Some(8)));
    assert!(server.players.is_empty());
}

#[test]
fn early_status_supports_both_hostname_keys() {
    let first =
        query(b"\xff\xff\xff\xffprint\n\\protocol\\37\\gamename\\baseq3\\hostname\\Arena\\maxclients\\8\n").unwrap();
    assert_eq!(first.name, "Arena");
    assert_eq!(first.max_players, Some(8));
    let fourth = query(b"\xff\xff\xff\xffprint\n\\protocol\\39\\sv_hostname\\Duel\\mapname\\q3dm6\n-1 35 \"A B\"\n").unwrap();
    assert_eq!(fourth.name, "Duel");
    assert_eq!(fourth.map, "q3dm6");
    assert_eq!(fourth.players[0].score, -1);
}

#[test]
fn public_info_has_trailing_challenge_and_reported_count() {
    let server = query(b"\xff\xff\xff\xffinfoResponse\n\\protocol\\43\\gamename\\qfusion\\sv_hostname\\Arena\\sv_maxclients\\8\\clients\\2\n3 21 \"Player\"\n\\challenge\\openase").unwrap();
    assert_eq!(server.name, "Arena");
    assert_eq!(server.max_players, Some(8));
    assert_eq!(server.num_players, 2);
    assert_eq!(server.players[0].name, "Player");
    assert_eq!(server.players[0].ping, Some(21));
    assert!(!server.rules.contains_key("challenge"));
}

#[test]
fn reject_unrelated_servers_and_wrong_challenges() {
    for reply in [
        &b"\xff\xff\xff\xffprint\n\\protocol\\34\\hostname\\Quake II\n"[..],
        b"\xff\xff\xff\xffinfoResponse\n\\protocol\\43\\gamename\\other\n\\challenge\\openase",
        b"\xff\xff\xff\xffinfoResponse\n\\protocol\\40\\gamename\\qfusion\n\\challenge\\wrong",
    ] {
        assert_eq!(query(reply).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }
}
