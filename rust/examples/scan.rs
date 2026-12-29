//! Command-line scan of one catalog game, without the GUI.
//!
//! Usage: cargo run --example scan -- <game-id> [limit]
//!        cargo run --example scan -- community <game-id> <list-url> [limit]
//!        cargo run --example scan -- lan <game-id>
//!        cargo run --example scan -- list
//!        cargo run --example scan -- directories <game-id> [game-id ...]
//! The directories command checks each built-in source independently, without
//! custom settings or individual server queries. An empty reply is a success.
//! Uses the profile's per-game master selection. Set STEAM_API_KEY for Steam games (cs16).

use openase::catalog::{Master, active_game, games_by_name};
use openase::colors::strip_quake_colors;
use openase::quake3::parse_address;
use openase::query::{QueryOptions, fetch_all_masters, fetch_master, query_server};

fn directories(ids: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    if ids.is_empty() {
        return Err("usage: scan directories <game-id> [game-id ...]".into());
    }
    let timeout = QueryOptions::default().timeout;
    let key = std::env::var("STEAM_API_KEY").unwrap_or_default();
    let mut failed = false;
    for id in ids {
        let game = active_game(&id).ok_or_else(|| format!("unknown game {id}"))?;
        if game.masters.is_empty() {
            println!("{id}\tno built-in directory");
        }
        for master in &game.masters {
            // Different editions and protocol versions can share an endpoint.
            let source = match master {
                Master::Quake3 { address, query } => format!("{address} {query}"),
                Master::Networks333 { gamename, .. } => format!("{} {gamename}", master.label()),
                _ => master.label(),
            };
            match fetch_master(master, timeout, &key, 500) {
                Ok(list) => println!(
                    "{id}\t{source}\t{} listed",
                    list.total.unwrap_or(list.servers.len())
                ),
                Err(error) => {
                    failed = true;
                    eprintln!("{id}\t{source}\tfailed: {error}");
                }
            }
        }
    }
    if failed {
        return Err("one or more directory requests failed".into());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let id = args.next().unwrap_or_else(|| "q3".to_string());
    if id == "directories" {
        return directories(args.collect());
    }
    if id == "lan" {
        let id = args.next().ok_or("usage: scan lan <game-id>")?;
        let game = active_game(&id).ok_or("unknown game")?;
        let rows = openase::lan::discover_game(game, std::time::Duration::from_millis(1500))?;
        println!("{}: {} LAN servers", game.name, rows.len());
        for row in rows {
            println!("{}", row.address);
        }
        return Ok(());
    }
    if id == "list" {
        for game in games_by_name() {
            println!("{:<6} {}", game.id, game.name);
        }
        return Ok(());
    }
    // Check a candidate independently. Never mix in saved sources or write
    // profile changes, otherwise an unrelated master could mask an empty list.
    let community = id == "community";
    let (id, candidate_url) = if community {
        let usage = "usage: scan community <game-id> <list-url> [limit]";
        let id = args.next().ok_or(usage)?;
        let url = args.next().ok_or(usage)?;
        (id, Some(url))
    } else {
        (id, None)
    };
    let limit: usize = args.next().map_or(Ok(8), |raw| raw.parse())?;
    if community && (args.next().is_some() || !(1..=32).contains(&limit)) {
        return Err("community checks require a limit between 1 and 32".into());
    }
    let game = active_game(&id).ok_or_else(|| format!("unknown game {id}; try `list`"))?;
    let game = &if let Some(url) = candidate_url {
        let mut isolated = openase::settings::GameSettings {
            master_servers: Some(Vec::new()),
            ..Default::default()
        };
        openase::masters::add(game, &mut isolated, &url)?;
        let candidate = openase::masters::configured_game(game, &isolated);
        if !matches!(candidate.masters.as_slice(), [Master::HttpList { .. }]) {
            return Err("expected a compatible plain text list URL (.txt)".into());
        }
        candidate
    } else {
        openase::masters::configured_game(game, &openase::settings::Settings::load().game(&id))
    };
    if !game.supports_queries() {
        return Err(format!("server queries are not available for {}", game.name).into());
    }
    if game.masters.is_empty() {
        println!(
            "{} has no automatic server list; use the query example with an address",
            game.name
        );
        return Ok(());
    }
    let options = QueryOptions::default();
    let steam_key = std::env::var("STEAM_API_KEY").unwrap_or_default();

    let list = fetch_all_masters(game, options.timeout, &steam_key, 500);
    for error in &list.errors {
        eprintln!("master error: {error}");
    }
    if community && list.servers.is_empty() {
        return Err("no server addresses retrieved from the candidate list".into());
    }
    match list.paged_total {
        Some(total) => println!(
            "{}: {} servers listed ({} on the largest 333networks list)",
            game.name,
            list.servers.len(),
            total
        ),
        None => println!("{}: {} servers listed", game.name, list.servers.len()),
    }

    // Servers listed with their details (333networks) are printed as listed,
    // without querying them; the others are queried.
    let (previews, addresses): (Vec<_>, Vec<_>) = list
        .servers
        .into_iter()
        .partition(|entry| entry.preview.is_some());
    for server in previews
        .into_iter()
        .filter_map(|entry| entry.preview)
        .take(limit)
    {
        println!(
            "{:<22} listed          {:>2}/{:<2} {:<18} {:<14} {}",
            server.address(),
            server.num_players,
            server
                .max_players
                .map_or("?".to_string(), |max| max.to_string()),
            game.game_type_name(&server.game_type),
            server.map,
            server.name.chars().take(40).collect::<String>(),
        );
    }

    let servers: Vec<_> = std::thread::scope(|scope| {
        let handles: Vec<_> = addresses
            .iter()
            .take(limit)
            .map(|entry| {
                let address = &entry.address;
                let options = &options;
                scope.spawn(move || {
                    let (host, port) = parse_address(address, game.default_port).ok()?;
                    Some(query_server(game, &host, port, options))
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok().flatten())
            .collect()
    });

    let mut online = 0;
    for server in servers
        .into_iter()
        .filter(|server| !openase::gamespy::is_other_w3d_game(server))
    {
        if server.online {
            online += 1;
            println!(
                "{:<22} ping {:>4} ±{:<3} PL {:>3}%  {:>2}/{:<2} {:<18} {:<14} {}",
                server.address(),
                server.ping.unwrap_or(0),
                server.flux.unwrap_or(0),
                server.packet_loss.unwrap_or(0),
                server.num_players,
                server
                    .max_players
                    .map_or("?".to_string(), |max| max.to_string()),
                game.game_type_name(&server.game_type),
                server.map,
                strip_quake_colors(&server.name)
                    .chars()
                    .take(40)
                    .collect::<String>(),
            );
        } else {
            println!(
                "{:<22} offline ({})",
                server.address(),
                server.error.unwrap_or_default()
            );
        }
    }
    if community && online == 0 {
        return Err("no compatible server answered in the checked sample".into());
    }
    Ok(())
}
