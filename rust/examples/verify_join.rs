//! Check for a new player after Join on a running loopback server.
//! Some servers list players during loading. Check logs for completed map loads.
//! Run with a dedicated test client and a unique name. Close the game afterwards.
//! Usage: cargo run --example verify_join -- <game-id> <game-port> <exe> <name> [extra-args]
//! OPENASE_TEST_PASSWORD is for disposable local passwords only. Games can log them.
//! Set OPENASE_TEST_QUERY_PORT when the server uses a separate custom query port.
//! OPENASE_TEST_WAIT_SECS overrides the 120-second player observation window.

use openase::{
    catalog::active_game,
    launch::join,
    model::Server,
    query::{QueryOptions, query_server, resolve_query_port},
    settings::GameSettings,
};
use std::{
    env, thread,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if !(4..=5).contains(&args.len()) || args[3].trim().is_empty() {
        return Err("usage: verify_join <game-id> <game-port> <exe> <name> [extra-args]".into());
    }
    let game = active_game(&args[0]).ok_or("unknown game")?;
    let port = args[1].parse::<std::num::NonZeroU16>()?.get();
    let wait = match env::var("OPENASE_TEST_WAIT_SECS") {
        Ok(value) => value.parse::<std::num::NonZeroU16>()?.get(),
        Err(env::VarError::NotPresent) => 120,
        Err(error) => return Err(error.into()),
    };
    let options = QueryOptions::default();
    let host = "127.0.0.1";
    let query_port = match env::var("OPENASE_TEST_QUERY_PORT") {
        Ok(value) => value.parse::<std::num::NonZeroU16>()?.get(),
        Err(env::VarError::NotPresent) => resolve_query_port(game, host, port, options.timeout),
        Err(error) => return Err(error.into()),
    };
    let query = || query_server(game, host, query_port, &options);
    let server = query();
    if !server.online || server.join_port != port {
        return Err(
            format!("no matching server on game port {port}, query port {query_port}").into(),
        );
    }
    // A previous session with the same name must never count as a successful join.
    let present = |s: &Server| s.players.iter().any(|p| p.name == args[3]);
    if present(&server) {
        return Err("player already present, choose a unique name".into());
    }
    let settings = GameSettings {
        program_location: args[2].clone(),
        player_name: args[3].clone(),
        extra_args: args.get(4).cloned().unwrap_or_default(),
        ..Default::default()
    };
    let password = env::var("OPENASE_TEST_PASSWORD").unwrap_or_default();
    println!(
        "{} game {port}, query {query_port}, protected {}",
        game.name, server.password
    );
    join(game, &settings, &server, &password)?;
    let start = Instant::now();
    let timeout = Duration::from_secs(wait.into());
    while start.elapsed() < timeout {
        thread::sleep(Duration::from_secs(2).min(timeout.saturating_sub(start.elapsed())));
        let current = query();
        if current.online && current.join_port == port && present(&current) {
            println!(
                "Server listed {} on {} after {:.1}s",
                args[3],
                current.map,
                start.elapsed().as_secs_f32()
            );
            return Ok(());
        }
    }
    Err(format!("player not observed within {wait}s, check the client and server logs").into())
}
