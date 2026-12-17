//! Alien Arena loopback fixtures based on protocol 36 replies and on
//! alienarena/alienarena's SV_StatusString (f03cc69).

use openase::catalog::{Master, Protocol, game};
use openase::model::Server;
use openase::query::{QueryOptions, fetch_master, query_server};
use std::{net::UdpSocket, thread, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(2);

fn query(id: &'static str, reply: &'static [u8]) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let responder = thread::spawn(move || {
        let mut request = [0; 128];
        let (size, peer) = socket.recv_from(&mut request).unwrap();
        assert_eq!(&request[..size], b"\xff\xff\xff\xffstatus\n");
        if id == "ase-qfusion" {
            let (size, sender) = socket.recv_from(&mut request).unwrap();
            assert_eq!(peer, sender);
            assert_eq!(&request[..size], b"\xff\xff\xff\xffgetinfo openase\n");
        }
        socket.send_to(reply, peer).unwrap();
    });
    let server = query_server(
        game(id).unwrap(),
        "127.0.0.1",
        port,
        &QueryOptions {
            timeout: TIMEOUT,
            pings: 1,
            retries: 0,
        },
    );
    responder.join().unwrap();
    server
}

#[test]
fn queries_status_without_including_the_player_address_or_team_in_the_name() {
    let server = query(
        "alienarena",
        b"\xff\xff\xff\xffprint\n\\game\\arena\\gamedir\\arena\\protocol\\36\\hostname\\^1Arena\\mapname\\ctf-blockwar\\maxclients\\20\\needpass\\1\\mods\\%ctf\n-1 35 \"^4Name \"quoted\"\" \"127.0.0.1\" 1\n2 0 \"Bot Name\" \"127.0.0.1\" 2\n",
    );
    assert!(server.online, "{:?}", server.error);
    assert_eq!(server.game, "alienarena");
    assert_eq!(server.name, "^1Arena");
    assert_eq!(server.map, "ctf-blockwar");
    assert_eq!(server.max_players, Some(20));
    assert_eq!(server.mod_name, "%ctf");
    assert!(server.password);
    assert_eq!(server.num_players, 2);
    assert_eq!(server.players[0].name, "^4Name \"quoted\"");
    assert_eq!(server.players[0].score, -1);
    assert_eq!(server.players[0].ping, Some(35));
    assert_eq!(server.players[1].name, "Bot Name");
    let settings = openase::settings::GameSettings {
        player_name: "Player One".into(),
        ..Default::default()
    };
    let args =
        openase::launch::join_args(game("alienarena").unwrap(), &settings, &server, "two words");
    assert_eq!(
        args,
        [
            "+set",
            "name",
            "Player One",
            "+set",
            "password",
            "two words",
            "+connect",
            &server.join_address()
        ]
    );
}

#[test]
fn distinguishes_alien_arena_from_quake2_and_qfusion() {
    assert!(
        !query(
            "alienarena",
            b"\xff\xff\xff\xffprint\n\\protocol\\36\\gamedir\\baseq2\\hostname\\Quake II\n",
        )
        .online
    );

    let reply = b"\xff\xff\xff\xffprint\n\\protocol\\36\\gamedir\\arena\\hostname\\Alien Arena\n";
    assert!(query("alienarena", reply).online);
    assert!(!query("q2", reply).online);
    assert!(!query("ase-qfusion", reply).online);
}

#[test]
fn fetches_an_alien_arena_master_list_using_the_quake2_wire_format() {
    let game = game("alienarena").unwrap();
    assert_eq!(game.protocol, Protocol::Quake2);
    assert_eq!(game.default_port, 27910);
    let queries: Vec<_> = game
        .masters
        .iter()
        .filter_map(|master| match master {
            Master::Quake2 { address, query } => Some((address.as_str(), query.as_str())),
            _ => None,
        })
        .collect();
    assert!(queries.contains(&("master.alienarena.org:27900", "query")));
    assert!(queries.contains(&("master2.alienarena.org:27900", "query")));

    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(TIMEOUT)).unwrap();
    let address = socket.local_addr().unwrap().to_string();
    let responder = thread::spawn(move || {
        let mut request = [0; 128];
        let (size, peer) = socket.recv_from(&mut request).unwrap();
        assert_eq!(&request[..size], b"query\n");
        socket
            .send_to(b"\xff\xff\xff\xffservers \xc0\x00\x02\x01\x6d\x06", peer)
            .unwrap();
    });
    let list = fetch_master(
        &Master::Quake2 {
            address,
            query: queries[0].1.to_string(),
        },
        TIMEOUT,
        "",
        500,
    )
    .unwrap();
    responder.join().unwrap();
    assert_eq!(list.servers.len(), 1);
    assert_eq!(list.servers[0].address, "192.0.2.1:27910");
}
