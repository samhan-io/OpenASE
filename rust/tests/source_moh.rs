//! Local UDP exchanges for Source mods and Breakthrough demo builds.
use openase::{
    catalog::game,
    launch::join_args,
    model::Server,
    query::{QueryOptions, query_server},
    settings::GameSettings,
};
use std::{net::UdpSocket, thread, time::Duration};
const BT: &str = "ase-medal-of-honor-breakthrough-demo";
const MODS: &str = "ase-half-life-2-source-mods";

fn exchange(id: &str, reply: Vec<u8>, valid_mod: bool) -> Server {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let timeout = Duration::from_secs(2);
    socket.set_read_timeout(Some(timeout)).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut buf = [0; 128];
            let (n, peer) = socket.recv_from(&mut buf).unwrap();
            let expected: &[u8] = if id == BT {
                b"\xff\xff\xff\xff\x01getstatus openase\n"
            } else {
                b"\xff\xff\xff\xffTSource Engine Query\0"
            };
            assert_eq!(&buf[..n], expected);
            socket.send_to(&reply, peer).unwrap();
            if valid_mod {
                for response in [b"\xff\xff\xff\xffD\0".as_slice(), b"\xff\xff\xff\xffE\0\0"] {
                    socket.recv_from(&mut buf).unwrap();
                    socket.send_to(response, peer).unwrap();
                }
            }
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
fn breakthrough_requires_demo_identity_and_moh_header() {
    for (version, protocol, valid) in [
        ("Medal of Honor: Breakthrough Demo 0.30", 16, true),
        (
            "Medal of Honor: Breakthrough 0.31+0.82.1 (OpenMoHAA 0.82.1)",
            16,
            true,
        ),
        ("Medal of Honor: Breakthrough 2.40b", 17, false),
        ("Medal of Honor: Breakthrough Demo", 17, false),
        ("Medal of Honor: Spearhead", 16, false),
    ] {
        let mut reply = b"\xff\xff\xff\xff\x01statusResponse\n".to_vec();
        reply.extend_from_slice(format!(r"\protocol\{protocol}\com_gamename\mohaab\version\{version}\mapname\lib/mp_anzio_lib").as_bytes());
        let server = exchange(BT, reply, false);
        assert_eq!(server.online, valid);
        if valid {
            assert_eq!(server.map, "lib/mp_anzio_lib");
            assert_eq!(
                join_args(
                    game(BT).unwrap(),
                    &GameSettings::default(),
                    &server,
                    "secret"
                ),
                [
                    "+set",
                    "cl_playintro",
                    "0",
                    "+password",
                    "secret",
                    "+connect",
                    &server.address()
                ]
            );
        }
    }
    assert!(!exchange(BT,b"\xff\xff\xff\xffstatusResponse\n\\version\\Medal of Honor: Breakthrough Demo\\protocol\\16".to_vec(),false).online);
}

#[test]
fn source_mod_requires_the_correct_app_and_a_safe_custom_folder() {
    for (folder, app, valid) in [
        ("sample_mod", 320u16, true),
        ("hl2mp", 320, false),
        ("CStrike", 320, false),
        ("tf", 440, false),
        ("../escape", 320, false),
        ("-flag", 320, false),
        ("..", 320, false),
    ] {
        let mut reply = b"\xff\xff\xff\xffI\x11Host\0map\0".to_vec();
        reply.extend_from_slice(folder.as_bytes());
        reply.extend_from_slice(b"\0Sample\0");
        reply.extend(app.to_le_bytes());
        reply.extend_from_slice(b"\0\x10\0dl\0\0v1\0");
        let server = exchange(MODS, reply, valid);
        assert_eq!(server.online, valid, "{folder}: {:?}", server.error);
        if valid {
            assert_eq!(
                join_args(game(MODS).unwrap(), &GameSettings::default(), &server, ""),
                ["-game", folder, "+connect", &server.address()]
            );
        }
    }
}
