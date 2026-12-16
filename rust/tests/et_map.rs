//! Synthetic loopback replies for the shared ET / OpenArena query port.
use openase::{
    catalog::game,
    detect::disk_search_names,
    lan::guess_quake3_game,
    query::{QueryOptions, query_server},
};
use std::{net::UdpSocket, thread, time::Duration};

const TEST: &str = "ase-wolfenstein-enemy-territory-test";

fn online(id: &str, fields: &str) -> bool {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let timeout = Duration::from_secs(2);
    socket.set_read_timeout(Some(timeout)).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut request = [0; 64];
            let (n, sender) = socket.recv_from(&mut request).unwrap();
            assert!(request[..n].starts_with(b"\xff\xff\xff\xffgetstatus"));
            let mut packet = b"\xff\xff\xff\xffstatusResponse\n".to_vec();
            packet.extend_from_slice(fields.as_bytes());
            socket.send_to(&packet, sender).unwrap();
        });
        query_server(
            game(id).unwrap(),
            "127.0.0.1",
            port,
            &QueryOptions {
                timeout,
                pings: 1,
                retries: 0,
            },
        )
        .online
    })
}

#[test]
fn map_test_requires_both_protocol_and_identity() {
    for fields in [
        r"\protocol\71\gamename\ETMain",
        r"\protocol\80\version\ET test",
    ] {
        assert!(online(TEST, fields), "{fields}");
        assert!(!online("et", fields));
        assert!(!online("oa", fields));
    }
    for fields in [
        r"\protocol\70\gamename\etmain",
        r"\protocol\71",
        r"\protocol\71\gamename\OpenArena",
        r"\protocol\81\gamename\etmain",
        r"\protocol\84\gamename\etmain",
        r"\gamename\etmain",
    ] {
        assert!(!online(TEST, fields), "{fields}");
    }
    assert!(online("et", r"\protocol\81\gamename\etmain"));
    assert!(online("oa", r"\protocol\71\gamename\OpenArena"));
}

#[test]
fn lan_keeps_openarena_and_retail_separate() {
    for (name, protocol, expected) in [
        ("etmain", "71", TEST),
        ("OpenArena", "71", "oa"),
        ("etmain", "81", "et"),
    ] {
        let info = [
            ("gamename".into(), name.into()),
            ("protocol".into(), protocol.into()),
        ]
        .into();
        assert_eq!(guess_quake3_game(&info, 27960), expected);
    }
}

#[test]
fn shared_executables_do_not_identify_special_editions() {
    for id in [
        TEST,
        "ase-unreal-tournament-2004-old",
        "ase-battlefield-vietnam-ase-sdk-test",
    ] {
        assert!(disk_search_names(game(id).unwrap()).is_empty());
    }
    assert!(
        game(TEST)
            .unwrap()
            .registry
            .iter()
            .any(|entry| entry.key.ends_with("Enemy Territory Map Test")
                && entry.exe.eq_ignore_ascii_case("ET.exe"))
    );
}
