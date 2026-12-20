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
