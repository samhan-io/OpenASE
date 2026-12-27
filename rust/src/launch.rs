//! Joining a server: expand the game's command-line template and start it.

use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::catalog::{Game, Protocol};
use crate::i18n::{fill, tr};
use crate::model::Server;
use crate::settings::GameSettings;

/// Expand `{placeholders}` in a template. A `[...]` group is kept only when
/// every placeholder inside it has a non-empty value, as in ASE's JoinTemplate.
pub fn expand_template(template: &str, vars: &HashMap<&str, String>) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('[') {
        out.push_str(&substitute(&rest[..start], vars).0);
        let Some(len) = rest[start..].find(']') else {
            rest = &rest[start..];
            break;
        };
        let (text, complete) = substitute(&rest[start + 1..start + len], vars);
        if complete {
            out.push_str(&text);
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(&substitute(rest, vars).0);
    out
}

/// Replace placeholders; the flag is false when one of them was empty or unknown.
fn substitute(text: &str, vars: &HashMap<&str, String>) -> (String, bool) {
    let mut out = String::new();
    let mut complete = true;
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(len) = rest[start..].find('}') else {
            break;
        };
        let name = &rest[start + 1..start + len];
        match vars.get(name).filter(|value| !value.is_empty()) {
            Some(value) => out.push_str(value),
            None => complete = false,
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    (out, complete)
}

/// Split a command line into arguments, honoring double quotes.
pub fn split_args(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    for c in line.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    args.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            c => {
                current.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        args.push(current);
    }
    args
}

/// Combine player-supplied options with the game's server join arguments.
pub fn join_args(
    game: &Game,
    settings: &GameSettings,
    server: &Server,
    password: &str,
) -> Vec<String> {
    // MTA reads the raw Windows command line and expects a bare mtasa:// URI.
    // Spaces and tabs cause the argument to be quoted, and embedded quotes
    // reach the URI parser with an added backslash. CCore.cpp also copies at
    // most 63 bytes into szPassword. Leave authentication to the client if
    // passing the value on the command line would change it.
    let password =
        if game.id == "mta" && (password.len() > 63 || password.contains([' ', '\t', '"'])) {
            ""
        } else {
            password
        };
    let vars = HashMap::from([
        ("address", server.join_address()),
        ("name", settings.player_name.clone()),
        ("password", password.to_string()),
        ("config", settings.config_file.clone()),
        ("mod", game.launch_mod(&server.mod_name)),
        ("ip", server.host.clone()),
        ("port", server.join_port.to_string()),
    ]);
    let extra = split_args(&settings.extra_args);
    // Resolve optional groups first, but split only the template. Quotes and
    // spaces in a password or player name must never change argument boundaries.
    let placeholders = vars
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(&key, _)| (key, format!("{{{key}}}")))
        .collect();
    let template = expand_template(&game.join, &placeholders);
    let join = split_args(&template)
        .into_iter()
        .map(|arg| substitute(&arg, &vars).0);
    // Unreal clients and Nerf expect a travel URL first. IL-2's documented
    // client command also starts with the game endpoint before switches.
    if game.protocol == Protocol::Unreal2
        || matches!(
            game.id.as_str(),
            "ase-il-2-sturmovik"
                | "ut3pc"
                | "ase-il-2-sturmovik-forgotten-battles"
                | "ase-tribes-vengeance-demo"
                | "swat4"
                | "ase-nerf-arenablast"
                | "ase-unreal-tournament-2004-old"
        )
    {
        join.chain(extra).collect()
    } else {
        extra.into_iter().chain(join).collect()
    }
}

/// What [`join`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launched {
    Program(String),
    SteamUrl(String),
}

/// Build an unqueried destination for a direct launch. Never use a
/// directory or query port as a game port. Some clients take only an IP.
pub fn direct_target(game: &Game, address: &str) -> io::Result<Server> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            tr("Enter a valid IPv4 address and the requested game port."),
        )
    };
    if !game.allows_direct_join() {
        return Err(io::ErrorKind::Unsupported.into());
    }
    let address = address.trim();
    let (ip, port) = if game.join_needs_port() {
        let endpoint = address
            .parse::<std::net::SocketAddrV4>()
            .map_err(|_| invalid())?;
        if endpoint.port() == 0 {
            return Err(invalid());
        }
        (*endpoint.ip(), endpoint.port())
    } else {
        (
            address
                .parse::<std::net::Ipv4Addr>()
                .map_err(|_| invalid())?,
            0,
        )
    };
    if ip.is_unspecified() || ip.is_multicast() || ip.is_broadcast() {
        return Err(invalid());
    }
    Ok(Server::new(&game.id, &ip.to_string(), port))
}

fn missing_program(game: &Game) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        fill(
            tr("Set the program location of {} in Options > Games first."),
            &[&game.name],
        ),
    )
}

#[cfg(windows)]
mod moh;

fn start_program(game: &Game, path: &Path, args: Vec<String>) -> io::Result<Launched> {
    #[cfg(windows)]
    moh::check_launch(game, path)?;
    let mut command = Command::new(path);
    command.args(args);
    if let Some(dir) = path.parent().filter(|dir| dir.is_dir()) {
        command.current_dir(dir);
    }
    command.spawn().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound && !path.is_file() {
            missing_program(game)
        } else {
            error
        }
    })?;
    Ok(Launched::Program(path.display().to_string()))
}

/// A manual LAN launch has no server, query, password or connection flags.
/// Keep only the user's extra arguments and the executable's working directory.
pub fn launch_lan(game: &Game, settings: &GameSettings) -> io::Result<Launched> {
    if !game.manual_lan {
        return Err(io::ErrorKind::Unsupported.into());
    }
    let program = settings.program_location.trim();
    if program.is_empty() {
        return Err(missing_program(game));
    }
    start_program(game, Path::new(program), split_args(&settings.extra_args))
}

/// Start a game whose clients choose sessions themselves. Never turn a lobby
/// or authentication service into a game address or pass it to steam://connect.
pub fn launch_multiplayer(game: &Game, settings: &GameSettings) -> io::Result<Launched> {
    if game.multiplayer.is_none() {
        return Err(io::ErrorKind::Unsupported.into());
    }
    let program = settings.program_location.trim();
    if !program.is_empty() {
        return start_program(game, Path::new(program), split_args(&settings.extra_args));
    }
    if let Some(id) = game.steam_appid {
        let url = format!("steam://rungameid/{id}");
        open_url(&url)?;
        return Ok(Launched::SteamUrl(url));
    }
    Err(missing_program(game))
}

/// Start the game on `server`. Falls back to a `steam://connect` link for
/// Steam games without a configured program.
pub fn join(
    game: &Game,
    settings: &GameSettings,
    server: &Server,
    password: &str,
) -> io::Result<Launched> {
    if game.join.is_empty() {
        return Err(io::Error::other(fill(
            tr("Join is not available for {}."),
            &[&game.name],
        )));
    }
    if game.id == crate::a2s::SOURCE_MODS
        && (!server.online || !crate::a2s::source_mod_folder(&server.mod_name))
    {
        return Err(io::Error::other(
            "Refresh this server to identify the installed Source mod before joining.",
        ));
    }
    // Silverback evaluates the address as part of its autoexec console script.
    // Only pass an IPv4 address or DNS name and a nonzero port.
    if game.id == crate::savage::DEMO_GAME_ID
        && (server.join_port == 0
            || server.host.is_empty()
            || server.host.len() > 253
            || !server
                .host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid Savage demo server address",
        ));
    }
    // These clients require a playable port in the EYE1 header.
    if crate::ase::uses_query_address(&game.id) && (!server.online || server.join_port == 0) {
        return Err(io::Error::other(tr(
            "Refresh this server to get its game port before joining.",
        )));
    }
    // These games use a separate query endpoint. Only a status reply
    // gives the game port, so a placeholder cannot be used to connect.
    if game.require_hostport
        && (!server.online
            || crate::gamespy::is_other_w3d_game(server)
            || server
                .rules
                .get("hostport")
                .and_then(|value| value.trim().parse::<u16>().ok())
                .is_none_or(|port| port == 0 || port != server.join_port))
    {
        return Err(io::Error::other(tr(
            "Refresh this server to get its game port before joining.",
        )));
    }
    // UT3's Steam client expects a numeric host in its travel URL.
    // Never pass a hostname or extra URL parameters from a saved address.
    if game.id == "ut3pc" && server.host.parse::<std::net::Ipv4Addr>().is_err() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            tr("Enter a valid IPv4 address and the requested game port."),
        ));
    }
    let program = settings.program_location.trim();
    if !program.is_empty() {
        let path = Path::new(program);
        // The AvP2 launchers show the setup dialog. The adjacent engine
        // accepts the resource list and GameSpy connection arguments.
        let engine;
        let path = if matches!(
            game.id.as_str(),
            "ase-aliens-vs-predator-2" | "ase-aliens-vs-predator-2-demo"
        ) && path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|name| {
                game.exe_names
                    .iter()
                    .any(|exe| exe.eq_ignore_ascii_case(name))
            }) {
            engine = path.with_file_name("lithtech.exe");
            engine.as_path()
        } else {
            path
        };
        return start_program(game, path, join_args(game, settings, server, password));
    }
    // UT3's App ID supports installation discovery, not steam://connect.
    if game.steam_appid.is_some() && game.id != "ut3pc" {
        let mut url = format!("steam://connect/{}", server.join_address());
        if !password.is_empty() {
            url.push('/');
            url.push_str(password);
        }
        open_url(&url)?;
        return Ok(Launched::SteamUrl(url));
    }
    Err(missing_program(game))
}

/// Open a URL with the system handler.
pub fn open_url(url: &str) -> io::Result<()> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", "", url]);
        command
    } else if cfg!(target_os = "macos") {
        let mut command = Command::new("open");
        command.arg(url);
        command
    } else {
        let mut command = Command::new("xdg-open");
        command.arg(url);
        command
    };
    command.spawn().map(|_| ())
}
