use std::io;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

use openase::{catalog, darkplaces};

/// Serve a reply on loopback using the challenge from the actual query.
fn query(
    game: &str,
    header: &str,
    rules: &str,
    roster: &str,
    correct_challenge: bool,
) -> io::Result<openase::model::Server> {
    let server = UdpSocket::bind("127.0.0.1:0").unwrap();
    server
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let port = server.local_addr().unwrap().port();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let mut request = [0; 128];
            let (len, client) = server.recv_from(&mut request).unwrap();
            let challenge = request[..len]
                .strip_prefix(b"\xff\xff\xff\xffgetstatus ")
                .unwrap();
            assert!(!challenge.is_empty());
            assert!(challenge.iter().all(u8::is_ascii_hexdigit));
            let challenge = if correct_challenge {
                std::str::from_utf8(challenge).unwrap()
            } else {
                "wrong"
            };
            let mut reply = b"\xff\xff\xff\xff".to_vec();
            reply.extend_from_slice(
                format!("{header}\n{rules}\\challenge\\{challenge}{roster}").as_bytes(),
            );
            server.send_to(&reply, client).unwrap();
        });
        let result = darkplaces::status(
            catalog::game(game).unwrap(),
            "127.0.0.1",
            port,
            Duration::from_secs(2),
        );
        worker.join().unwrap();
        result.map(|(server, _)| server)
    })
}

#[test]
fn xonotic_status_includes_counts_rules_and_team_players() {
    let result = query(
        "xonotic",
        "statusResponse",
        r"\gamename\Xonotic\protocol\3\gameversion\806\hostname\Café 🌌\mapname\TarxMini\modname\data_extra\qcstatus\ctf:git:P50:S24\sv_maxclients\26\clients\2\bots\1",
        "\n-666 46 0 \"😆 player\"\n9,2:bot 0 2 \"[BOT]Scorcher\"\n",
        true,
    )
    .unwrap();
    assert!(result.online);
    assert_eq!(result.name, "Café 🌌");
    assert_eq!(result.map, "TarxMini");
    assert_eq!(result.game_type, "ctf");
    assert_eq!(result.mod_name, "data_extra");
    assert_eq!(result.max_players, Some(26));
    assert_eq!(result.num_players, 2);
    assert_eq!(result.bots, 1);
    assert_eq!(result.rules["gameversion"], "806");
    assert_eq!(result.players[0].name, "😆 player");
    assert_eq!(result.players[0].score, -666);
    assert_eq!(result.players[0].ping, Some(46));
    assert_eq!(result.players[1].score, 9);
    assert_eq!(result.players[1].ping, Some(0));
}

#[test]
fn nexuiz_accepts_status_and_info_fallback() {
    let rules = r"\gamename\Nexuiz\protocol\3\hostname\Akimbo\sv_maxclients\32\clients\1\bots\0";
    let status = query(
        "nexuiz",
        "statusResponse",
        rules,
        "\n3 47 \"Player\"\n",
        true,
    )
    .unwrap();
    assert_eq!(status.players[0].score, 3);

    let info = query("nexuiz", "infoResponse", rules, "\n", true).unwrap();
    assert_eq!(info.num_players, 1);
    assert!(info.players.is_empty());
}

#[test]
fn rejects_wrong_game_protocol_and_challenge() {
    for (rules, correct_challenge) in [
        (r"\gamename\Nexuiz\protocol\3", true),
        (r"\gamename\Xonotic\protocol\68", true),
        (r"\gamename\Xonotic\protocol\3", false),
        (r"\gamename\Nexuiz\gamename\Xonotic\protocol\3", true),
        (r"\hostname\Xonotic\protocol\3", true),
    ] {
        let error = query("xonotic", "statusResponse", rules, "\n", correct_challenge).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
