use openase::samp::{parse_master_list, status};
use std::net::UdpSocket;
use std::time::Duration;

#[test]
fn parses_openmp_and_legacy_samp_previews_with_invalid_rows_mixed_in() {
    let body = r#"[
        {"ip":"149.56.45.135:7777","hn":"That War Server","pc":13,"pm":100,"gm":"Freeroam","la":"EN","pa":false,"vn":"omp 1.4.0.2783","omp":true,"pr":true},
        {"ip":"8.8.4.4:7778","hn":"Custom SA-MP server","pc":2,"pm":0,"gm":"Race","la":"FR","pa":true,"vn":"0.3.7","omp":false},
        {"ip":"149.56.45.135:7777","hn":"Duplicate","pc":5,"pm":100,"gm":"Freeroam","la":"EN","pa":false,"vn":"omp 1.4.0.2783","omp":true},
        {"ip":"127.0.0.1:7777","hn":"Loopback","pc":0,"pm":10,"gm":"Race","la":"FR","pa":true,"vn":"0.3.7","omp":false},
        {"ip":"0.0.0.0:7777","hn":"Unspecified","pc":0,"pm":10,"gm":"Race","la":"FR","pa":true,"vn":"0.3.7","omp":false},
        {"ip":"151.243.93.28:0","hn":"Invalid port","pc":0,"pm":10,"gm":"Race","la":"FR","pa":true,"vn":"0.3.7","omp":false},
        {"ip":"invalid"}
    ]"#;
    let listings = parse_master_list(body).unwrap();
    assert_eq!(listings.len(), 2);
    let first = listings[0].preview.as_ref().unwrap();
    assert_eq!(listings[0].address, "149.56.45.135:7777");
    assert_eq!(first.game, "samp");
    assert_eq!(first.name, "That War Server");
    assert_eq!(first.mod_name, "open.mp");
    assert_eq!(first.num_players, 13);
    assert_eq!(first.max_players, Some(100));
    assert_eq!(first.rule("gametype"), Some("Freeroam"));
    assert_eq!(first.rule("language"), Some("EN"));
    assert_eq!(first.rule("version"), Some("omp 1.4.0.2783"));
    assert!(first.listed);
    assert!(!first.online);

    let second = listings[1].preview.as_ref().unwrap();
    assert!(second.password);
    assert_eq!(second.mod_name, "SA-MP");
    assert_eq!(second.max_players, None);
}

#[test]
fn rejects_non_array_directory() {
    assert!(parse_master_list(r#"{"servers": []}"#).is_err());
    assert!(parse_master_list("[]").unwrap().is_empty());
}

#[test]
fn queries_using_the_samp_information_packet() {
    let (server, elapsed) = query_fixture(|response| {
        response.extend_from_slice(&[1, 13, 0, 0xf4, 1]);
        for field in ["Example café", "Freeroam", "EN"] {
            response.extend_from_slice(&(field.len() as u32).to_le_bytes());
            response.extend_from_slice(field.as_bytes());
        }
    })
    .unwrap();
    assert!(elapsed < Duration::from_secs(2));
    assert!(server.online);
    assert!(!server.listed);
    assert!(server.password);
    assert_eq!(server.name, "Example café");
    assert_eq!(server.num_players, 13);
    assert_eq!(server.max_players, Some(500));
    assert_eq!(server.game_type, "Freeroam");
    assert_eq!(server.rule("language"), Some("EN"));
}

#[test]
fn rejects_truncated_strings_and_wrong_response_headers() {
    let truncated =
        query_fixture(|response| response.extend_from_slice(&[0, 2, 0, 30, 0, 255, 0, 0, 0]));
    assert_eq!(
        truncated.unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );

    let wrong_header = query_fixture(|response| response[10] = b'r');
    assert_eq!(
        wrong_header.unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
}

fn query_fixture(
    build_response: impl FnOnce(&mut Vec<u8>) + Send,
) -> std::io::Result<(openase::model::Server, Duration)> {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let timeout = Duration::from_secs(2);
    socket.set_read_timeout(Some(timeout)).unwrap();
    let port = socket.local_addr().unwrap().port();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            let mut packet = [0; 32];
            let (len, peer) = socket.recv_from(&mut packet).unwrap();
            let [port_low, port_high] = port.to_le_bytes();
            assert_eq!(
                packet[..len],
                [
                    b'S', b'A', b'M', b'P', 127, 0, 0, 1, port_low, port_high, b'i'
                ]
            );
            let mut response = Vec::from(&packet[..len]);
            build_response(&mut response);
            socket.send_to(&response, peer).unwrap();
        });
        status("samp", "127.0.0.1", port, timeout)
    })
}
