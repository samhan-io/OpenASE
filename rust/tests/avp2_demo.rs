//! AvP2 edition separation and LithTech launch arguments.

use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::catalog::{Game, Master, Protocol, game};
use openase::launch::join_args;
use openase::model::Server;
use openase::query::{QueryOptions, query_server};
use openase::settings::GameSettings;

const RETAIL: &str = "ase-aliens-vs-predator-2";
const DEMO: &str = "ase-aliens-vs-predator-2-demo";

#[test]
fn avp2_editions_keep_separate_query_and_discovery_metadata() {
    let retail = game(RETAIL).unwrap();
    let demo = game(DEMO).unwrap();
    for (entry, gamename, executable) in [
        (retail, "avp2", "AVP2.EXE"),
        (demo, "avp2demo", "AVP2Demo.EXE"),
    ] {
        assert_eq!(entry.protocol, Protocol::Gamespy);
        assert_eq!(entry.default_port, 27888);
        assert_eq!(entry.gamespy_name, gamename);
        assert!(
            entry
                .exe_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(executable))
        );
    }
    assert!(matches!(retail.masters.as_slice(), [Master::Avp2 { .. }]));
    assert!(demo.masters.is_empty());
}

#[test]
fn avp2_gamespy_status_rejects_replies_from_the_other_edition() {
    for (id, matching_name, other_name) in
        [(RETAIL, "avp2", "avp2demo"), (DEMO, "avp2demo", "avp2")]
    {
        let entry = game(id).unwrap();
        let status = loopback_status(
            entry,
            &format!(
                r"\gamename\{matching_name}\hostname\Sample server\hostport\27889\mapname\Alesserfate\gametype\Team DM\final\"
            ),
        );
        assert!(status.online, "{id}: {:?}", status.error);
        assert_eq!(status.name, "Sample server");
        assert_eq!(status.map, "Alesserfate");
        assert_eq!(status.game_type, "Team DM");
        assert_eq!(status.join_port, 27889);

        for reply in [
            format!(r"\gamename\{other_name}\final\"),
            r"\hostname\Missing identity\final\".to_string(),
        ] {
            let rejected = loopback_status(entry, &reply);
            assert!(!rejected.online, "{id} accepted {reply:?}");
        }
    }
}

#[test]
fn avp2_join_uses_edition_resources_and_the_game_port() {
    let settings = GameSettings {
        player_name: "Player One".into(),
        ..GameSettings::default()
    };
    for id in [RETAIL, DEMO] {
        let entry = game(id).unwrap();
        let mut server = Server::new(id, "192.0.2.1", 27888);
        server.join_port = 27889;
        let mut expected = vec![
            "-windowtitle",
            "Aliens vs. Predator 2",
            "-rez",
            "AVP2.REZ",
            "-rez",
            "SOUNDS.REZ",
            "-rez",
            "AVP2L.REZ",
            "-rez",
            "AVP2DLL.REZ",
            "-rez",
            "MULTI.REZ",
        ];
        if id == RETAIL {
            expected.extend(["-rez", "AVP2P.REZ", "-rez", "AVP2P1.REZ"]);
        }
        expected.extend(["+gsa", "1", "+gsa_ip", "192.0.2.1", "+gsa_port", "27889"]);
        assert_eq!(
            join_args(entry, &GameSettings::default(), &server, ""),
            expected
        );

        expected.extend(["+gsa_pw", "two words", "+gsa_name", "Player One"]);
        assert_eq!(join_args(entry, &settings, &server, "two words"), expected);
    }
}

fn loopback_status(entry: &Game, response: &str) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let address = socket.local_addr().unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut buffer = [0; 128];
            let (size, peer) = socket.recv_from(&mut buffer).unwrap();
            assert_eq!(&buffer[..size], b"\\status\\");
            socket.send_to(response.as_bytes(), peer).unwrap();
        });
        query_server(
            entry,
            "127.0.0.1",
            address.port(),
            &QueryOptions {
                timeout: Duration::from_secs(2),
                pings: 1,
                retries: 0,
            },
        )
    })
}
