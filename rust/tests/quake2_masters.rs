//! Quake II discovery combines UDP masters with Q2Servers' plain-text feed.

use openase::catalog::{Master, game};
use openase::query::{fetch_master, merge_listed};
use std::time::Duration;

const TELEFRAGGED: &str = "master.telefragged.com:27900";
const Q2SERVERS: &str = "https://q2servers.com/?raw=1";

#[test]
fn quake2_includes_telefragged_and_q2servers() {
    let masters = &game("q2").unwrap().masters;
    assert!(
        masters
            .iter()
            .any(|m| matches!(m, Master::Quake2 { address, query }
        if address == TELEFRAGGED && query == "query"))
    );
    assert!(
        masters
            .iter()
            .any(|m| matches!(m, Master::HttpList { url } if url == Q2SERVERS))
    );
}

/// Check the actual discovery path without querying any individual game server.
#[test]
#[ignore = "requires public Quake II masters"]
fn live_quake2_lists() {
    let game = game("q2").unwrap();
    let mut entries = Vec::new();
    let mut verified = Vec::new();
    for master in &game.masters {
        let label = master.label();
        match fetch_master(master, Duration::from_secs(1), "", 0) {
            Ok(list) => {
                println!("{label} returned {} entries", list.servers.len());
                if matches!(label.as_str(), TELEFRAGGED | Q2SERVERS) {
                    assert!(!list.servers.is_empty());
                    assert!(
                        list.servers
                            .iter()
                            .all(|s| s.address.parse::<std::net::SocketAddrV4>().is_ok())
                    );
                    verified.push(label);
                }
                entries.extend(list.servers);
            }
            Err(error) => println!("{label} failed: {error}"),
        }
    }
    println!("{} unique addresses", merge_listed(game, entries).len());
    assert!(verified.iter().any(|label| label == TELEFRAGGED));
    assert!(verified.iter().any(|label| label == Q2SERVERS));
}
