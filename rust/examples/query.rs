//! Query one server and print everything OpenASE knows about it.
//!
//! Usage: cargo run --example query -- <game-id> <host:port>

use openase::catalog::active_game;
use openase::colors::strip_quake_colors;
use openase::quake3::parse_address;
use openase::query::{QueryOptions, query_details, resolve_query_port};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(id), Some(address)) = (args.next(), args.next()) else {
        return Err("usage: query <game-id> <host:port>".into());
    };
    let game = active_game(&id).ok_or_else(|| format!("unknown game {id}"))?;
    let game =
        &openase::masters::configured_game(game, &openase::settings::Settings::load().game(&id));
    let (host, port) = parse_address(&address, game.default_port)?;
    // Like Add server: a game port of an Unreal engine server becomes its query port.
    let options = QueryOptions::default();
    let query_port = resolve_query_port(game, &host, port, options.timeout);
    if query_port != port {
        println!("game port {port} -> query port {query_port}");
    }
    let server = query_details(game, &host, query_port, &options);
    if !server.has_info() {
        return Err(format!("offline: {}", server.error.unwrap_or_default()).into());
    }
    println!("{}", strip_quake_colors(&server.name));
    println!(
        "map {}  type {}  mod {}  players {}/{}  bots {}  password {}",
        server.map,
        game.game_type_name(&server.game_type),
        server.mod_name,
        server.num_players,
        server.max_players.unwrap_or(0),
        server.bots,
        server.password_status()
    );
    if server.listed {
        println!("listed without ping  join {}", server.join_address());
    } else {
        println!(
            "ping {} ms  flux ±{}  loss {}%  join {}",
            server.ping.unwrap_or(0),
            server.flux.unwrap_or(0),
            server.packet_loss.unwrap_or(0),
            server.join_address()
        );
    }
    if matches!(
        game.protocol,
        openase::catalog::Protocol::Samp | openase::catalog::Protocol::Vcmp
    ) {
        println!("{} player names returned", server.players.len());
    }
    for player in server.players.iter().take(8) {
        println!(
            "  {:<28} score {:>4}  ping {:>4}  time {:>5}s",
            strip_quake_colors(&player.name),
            if game.protocol == openase::catalog::Protocol::Vcmp {
                "-".to_owned()
            } else {
                player.score.to_string()
            },
            player.ping.map_or("-".into(), |p| p.to_string()),
            player.time_secs.map_or("-".into(), |t| t.to_string())
        );
    }
    println!("{} rules", server.rules.len());
    Ok(())
}
