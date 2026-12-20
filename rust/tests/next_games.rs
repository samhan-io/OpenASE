//! GameSpy status by query port. The game port comes from the response.
use openase::{
    catalog::game,
    model::Server,
    query::{QueryOptions, query_server},
};
use std::{net::UdpSocket, thread, time::Duration};

fn status(id: &str, reply: &str) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let timeout = Duration::from_secs(3);
    socket.set_read_timeout(Some(timeout)).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut request = [0; 128];
            let (len, peer) = socket.recv_from(&mut request).unwrap();
            assert_eq!(&request[..len], br"\status\");
            socket.send_to(reply.as_bytes(), peer).unwrap();
        });
        query_server(
            game(id).unwrap(),
            "127.0.0.1",
            port,
            &QueryOptions {
                timeout,
                retries: 0,
                pings: 1,
            },
        )
    })
}

#[test]
fn gamespy_directory_titles_require_identity_and_reported_port() {
    // Reduced rules from the December 2026 directory snapshot. AquaNox
    // also returned this port pair in a direct UDP status response.
    for (id, query_port, game_port, version) in [
        ("aquanox", 30510, 30500, "1.17"),
        ("dtr2", 32140, 32263, "1.00"),
        ("f1comp", 34297, 34397, "1.026"),
        ("vietnamso", 13242, 60001, "1.03"),
    ] {
        assert_eq!(game(id).unwrap().default_port, query_port);
        let reply = format!(
            r"\gamename\{id}\gamever\{version}\hostname\Fixture\hostport\{game_port}\numplayers\0\maxplayers\8\final\\queryid\1.1"
        );
        let server = status(id, &reply);
        assert!(server.online, "{id}");
        assert_eq!(server.join_port, game_port);
        assert_eq!(server.name, "Fixture");
        assert!(!status(id, &reply.replace(id, "vietnamsod")).online);
        assert!(!status(id, &reply.replace(&game_port.to_string(), "0")).online);
    }
}

#[test]
fn legends_uses_gameport_instead_of_the_query_socket() {
    // All three public replies reported 29801 as hostport and 29800 as gameport.
    let packet = r"\gamename\legendsmm\gamever\1.100\hostname\Fixture\hostport\29801\gameport\29800\numplayers\0\maxplayers\16\final\\queryid\855.1";
    let server = status("legendsmm", packet);
    assert!(server.online);
    assert_eq!(server.join_port, 29800);
    assert_eq!(server.rule("hostport"), Some("29801"));
    for bad in [
        packet.replace("29800", "0"),
        packet.replace(r"\gameport\29800", ""),
        packet.replace("legendsmm", "other"),
    ] {
        assert!(!status("legendsmm", &bad).online);
    }
}

#[test]
fn untagged_status_needs_matching_game_fields_and_a_real_port() {
    // Reduced GameSpy rules from the December 17 snapshot.
    let samples = [
        (
            "swrcommando",
            11138,
            7777,
            r"\gamever\2226\dedicatedserver\1\numteams\0\friendlyfire\0\fraglimit\0",
            "2226",
        ),
        (
            "terminator3",
            60007,
            60007,
            r"\gamever\1121\isdedicated\1\gametype\0",
            "1121",
        ),
        (
            "thugpro",
            5153,
            5153,
            r"\groupid\2386\hostmode\0\numobservers\0\maxobservers\8",
            "2386",
        ),
    ];
    for (id, port, join, fields, signature) in samples {
        let reply = format!(
            r"{fields}\hostname\Fixture\hostport\{join}\numplayers\0\maxplayers\8\final\\queryid\1.1"
        );
        assert_eq!(game(id).unwrap().default_port, port);
        let s = status(id, &reply);
        assert!(s.online, "{id}");
        assert_eq!(s.join_port, join);
        assert!(!status(id, &reply.replace(signature, "1234")).online);
        assert!(!status(id, &format!(r"\gamename\other{reply}")).online);
        assert!(!status(id, &reply.replace(&join.to_string(), "65536")).online);
        for (other, ..) in samples {
            if other != id {
                assert!(!status(other, &reply).online);
            }
        }
    }
}
