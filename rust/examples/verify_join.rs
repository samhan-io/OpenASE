//! Check for a new player after Join on a running loopback server.
//! Some servers list players during loading. Check logs for completed map loads.
//! Run with a dedicated test client and a unique name. Close the game afterwards.
//! Usage: cargo run --example verify_join -- <game-id> <game-port> <exe> <name> [extra-args]
//! QFusion requires OPENASE_TEST_QF_LOG pointing to the running server qconsole.log.
//! OPENASE_TEST_PASSWORD is for disposable local passwords only. Games can log them.
//! Set OPENASE_TEST_QUERY_PORT when the server uses a separate custom query port.
//! OPENASE_TEST_WAIT_SECS overrides the 120-second player observation window.
//! OPENASE_TEST_MOH_LOG requires a fresh OpenMoHAA CS_ACTIVE transition
//! in the running dedicated server's qconsole.log for this exact player.

use openase::{
    catalog::active_game,
    launch::join,
    model::Server,
    query::{QueryOptions, query_server, resolve_query_port},
    settings::GameSettings,
};
use std::{
    env,
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    thread,
    time::{Duration, Instant},
};

// Keep the handle on the original server log. Discard history and retain
// partial lines across polls so an old or similarly named player cannot pass.
struct Activation {
    log: File,
    pending: Vec<u8>,
    active: bool,
}

impl Activation {
    fn new(mut log: File) -> io::Result<Self> {
        log.seek(SeekFrom::End(0))?;
        Ok(Self {
            log,
            pending: Vec::new(),
            active: false,
        })
    }

    fn observed(&mut self, player: &str) -> io::Result<bool> {
        self.contains_line(
            &format!("Going from CS_PRIMED to CS_ACTIVE for {player}"),
            true,
        )
    }

    fn entered_qfusion(&mut self, player: &str) -> io::Result<bool> {
        self.contains_line(&format!("{player} ^7entered the game"), false)
    }

    fn contains_line(&mut self, expected: &str, timestamp: bool) -> io::Result<bool> {
        self.log
            .by_ref()
            .take(1024 * 1024)
            .read_to_end(&mut self.pending)?;
        let Some(end) = self.pending.iter().rposition(|b| *b == b'\n') else {
            return Ok(self.active);
        };
        for line in self.pending[..=end].split(|b| *b == b'\n') {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            let message = if timestamp {
                line.strip_prefix(b"[")
                    .and_then(|s| {
                        let i = s.iter().position(|b| *b == b']')?;
                        s[i + 1..].strip_prefix(b" ")
                    })
                    .unwrap_or(line)
            } else {
                line
            };
            self.active |= message == expected.as_bytes();
        }
        self.pending.drain(..=end);
        Ok(self.active)
    }
}

// query_server applies the catalog offset internally. The override is
// the actual UDP socket, so convert it to an address port exactly once.
fn address_port(socket: u16, offset: u16) -> Result<u16, &'static str> {
    socket
        .checked_sub(offset)
        .filter(|p| *p != 0)
        .ok_or("invalid query port for game offset")
}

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
    let address = match env::var("OPENASE_TEST_QUERY_PORT") {
        Ok(value) => address_port(value.parse()?, game.query_port_offset)?,
        Err(env::VarError::NotPresent) => resolve_query_port(game, host, port, options.timeout),
        Err(error) => return Err(error.into()),
    };
    let query_port = game
        .fixed_query_port
        .or_else(|| address.checked_add(game.query_port_offset))
        .ok_or("query port overflow")?;
    let query = || query_server(game, host, address, &options);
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
        game.name,
        server.password_status()
    );
    let mut activation = match env::var_os("OPENASE_TEST_MOH_LOG") {
        None => None,
        Some(path) if matches!(game.id.as_str(), "mohaa" | "mohaas" | "mohaab") => {
            Some(Activation::new(File::open(path)?)?)
        }
        Some(_) => return Err("OPENASE_TEST_MOH_LOG requires a Medal of Honor client".into()),
    };
    // A QFusion client can appear in the roster before its assets load.
    let mut qfusion = if game.id == "ase-qfusion" {
        let path = env::var_os("OPENASE_TEST_QF_LOG")
            .ok_or("set OPENASE_TEST_QF_LOG to the QFusion server qconsole.log")?;
        Some(Activation::new(File::open(path)?)?)
    } else {
        None
    };
    if !game.join.contains("{name}") {
        eprintln!("Configure the test player name in the game before joining.");
    }
    join(game, &settings, &server, &password)?;
    let start = Instant::now();
    let timeout = Duration::from_secs(wait.into());
    while start.elapsed() < timeout {
        thread::sleep(Duration::from_secs(2).min(timeout.saturating_sub(start.elapsed())));
        let current = query();
        if current.online && current.join_port == port && present(&current) {
            if let Some(log) = &mut qfusion
                && !log.entered_qfusion(&args[3])?
            {
                continue;
            }
            if let Some(log) = &mut activation {
                if !log.observed(&args[3])? {
                    continue;
                }
                println!("Confirmed CS_ACTIVE for {}", args[3]);
            }
            println!(
                "Server listed {} on {} after {:.1}s",
                args[3],
                current.map,
                start.elapsed().as_secs_f32()
            );
            return Ok(());
        }
    }
    Err(format!("join not confirmed within {wait}s, check the client and server logs").into())
}

#[test]
fn explicit_query_socket_is_not_offset_twice() {
    assert_eq!(address_port(2235, 1), Ok(2234));
    assert_eq!(address_port(42973, 0), Ok(42973));
    assert!(address_port(1, 1).is_err());
}

#[test]
fn qfusion_requires_fresh_entry_after_connect() {
    use std::io::Write;
    let mut log = tempfile::NamedTempFile::new().unwrap();
    writeln!(log, "Pilot ^7entered the game").unwrap();
    let mut check = Activation::new(log.reopen().unwrap()).unwrap();
    writeln!(
        log,
        "Pilot ^7connected\nPilot2 ^7entered the game\n[chat] Pilot ^7entered the game"
    )
    .unwrap();
    assert!(!check.entered_qfusion("Pilot").unwrap());
    write!(log, "Pilot ^7entered the game\r\n").unwrap();
    assert!(check.entered_qfusion("Pilot").unwrap());
}

#[test]
fn activation_requires_a_new_complete_line_for_the_exact_player() {
    use std::io::Write;
    let mut log = tempfile::NamedTempFile::new().unwrap();
    let marker = "Going from CS_PRIMED to CS_ACTIVE for Tester";
    writeln!(log, "{marker}").unwrap();
    let mut check = Activation::new(log.reopen().unwrap()).unwrap();
    writeln!(log, "[time] {marker}2\nchat: {marker}").unwrap();
    write!(log, "[time] {marker}").unwrap();
    assert!(!check.observed("Tester").unwrap());
    write!(log, "\r\n").unwrap();
    assert!(check.observed("Tester").unwrap());
}
