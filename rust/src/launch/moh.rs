//! The retail expansions can hand Join off to a configuration window and
//! exit successfully. A second expansion can then consume the first address.
//! Check both editions on each launch, including after restarting OpenASE.
use super::*;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};

const CLIENTS: [&str; 2] = ["moh_spearhead.exe", "moh_breakthrough.exe"];
const SETUP: [&str; 2] = ["configure_spearhead.exe", "configure_breakthrough.exe"];

pub(super) fn check_launch(game: &Game, path: &Path) -> io::Result<()> {
    let expected = match game.id.as_str() {
        "mohaas" => CLIENTS[0],
        "mohaab" => CLIENTS[1],
        _ => return Ok(()),
    };
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return Ok(());
    };
    // Leave custom engines and wrappers alone.
    if !name.eq_ignore_ascii_case(expected) {
        if is_retail(name) || name.eq_ignore_ascii_case("mohaa.exe") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                fill(
                    tr("Select {} in Options > Games for this edition."),
                    &[&expected],
                ),
            ));
        }
        return Ok(());
    }
    if running(is_retail)? {
        return Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            tr(
                "Spearhead or Breakthrough is already open. Finish or cancel the game's setup and close the game before joining another server.",
            ),
        ));
    }
    Ok(())
}

fn is_retail(name: &str) -> bool {
    CLIENTS
        .iter()
        .chain(&SETUP)
        .any(|n| name.eq_ignore_ascii_case(n))
}

fn running(matches: impl Fn(&str) -> bool) -> io::Result<bool> {
    // SAFETY: the snapshot is owned exactly once. ToolHelp writes into a
    // correctly sized entry and the handle stays alive throughout iteration.
    unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let snapshot = OwnedHandle::from_raw_handle(handle);
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snapshot.as_raw_handle(), &mut entry) == 0 {
            return Err(io::Error::last_os_error());
        }
        loop {
            let name = entry
                .szExeFile
                .split(|&v| v == 0)
                .next()
                .unwrap_or_default();
            if matches(&String::from_utf16_lossy(name)) {
                return Ok(true);
            }
            if Process32NextW(snapshot.as_raw_handle(), &mut entry) == 0 {
                return Ok(false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_clients_and_setup_but_allows_servers_and_custom_engines() {
        for name in [
            "MOH_Spearhead.exe",
            "moh_breakthrough.exe",
            "configure_Breakthrough.exe",
            "configure_spearhead.exe",
        ] {
            assert!(is_retail(name));
        }
        for name in ["moh_spearhead_server.exe", "omohaaded.exe", "openmohaa.exe"] {
            assert!(!is_retail(name));
        }
        let game = crate::catalog::active_game("mohaas").unwrap();
        assert!(check_launch(game, Path::new("openmohaa.exe")).is_ok());
        for name in [
            "MOHAA.exe",
            "moh_breakthrough.exe",
            "configure_spearhead.exe",
        ] {
            assert_eq!(
                check_launch(game, Path::new(name)).unwrap_err().kind(),
                io::ErrorKind::InvalidInput
            );
        }
    }

    #[test]
    fn snapshot_includes_current_process() {
        let exe = std::env::current_exe().unwrap();
        assert!(running(|name| Some(name) == exe.file_name().unwrap().to_str()).unwrap());
    }
}
