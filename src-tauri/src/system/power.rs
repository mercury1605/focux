// System commands for the `>` mode. Only these fixed ids are accepted: the frontend never passes
// a program name or arguments.

use super::icon::ComGuard;
use std::path::PathBuf;
use std::process::Command;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::Shell::{
    SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND,
};

#[derive(Debug, PartialEq)]
enum Action {
    Lock,
    Sleep,
    /// Arguments for `shutdown.exe`.
    Shutdown(&'static [&'static str]),
    EmptyRecycleBin,
}

fn action(id: &str) -> Option<Action> {
    Some(match id {
        "lock" => Action::Lock,
        "sleep" => Action::Sleep,
        "restart" => Action::Shutdown(&["/r", "/t", "0"]),
        "shutdown" => Action::Shutdown(&["/s", "/t", "0"]),
        "signout" => Action::Shutdown(&["/l"]),
        "empty-recycle-bin" => Action::EmptyRecycleBin,
        _ => return None,
    })
}

/// `shutdown.exe` by full path, so nothing earlier on `PATH` can stand in for it.
fn shutdown_exe() -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    PathBuf::from(root).join("System32").join("shutdown.exe")
}

pub fn run_system_command(id: &str) -> Result<(), String> {
    match action(id).ok_or("unknown system command")? {
        // SAFETY: no arguments; returns an error if the session cannot be locked.
        Action::Lock => unsafe { LockWorkStation() }.map_err(|e| e.to_string()),
        Action::Sleep => {
            // SAFETY: plain flags. false, false, false = sleep (not hibernate), let apps veto,
            // keep wake events. Blocks until the PC wakes up.
            if unsafe { SetSuspendState(false, false, false) }.as_bool() {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error().to_string())
            }
        }
        Action::Shutdown(args) => {
            let status = Command::new(shutdown_exe())
                .args(args)
                .status()
                .map_err(|e| e.to_string())?;
            if status.success() {
                Ok(())
            } else {
                Err(format!("shutdown.exe exited with {status}"))
            }
        }
        Action::EmptyRecycleBin => {
            let _com = ComGuard::new();
            // SAFETY: no window, null root path = every drive's Recycle Bin.
            unsafe {
                SHEmptyRecycleBinW(
                    HWND::default(),
                    PCWSTR::null(),
                    SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
                )
            }
            .map_err(|e| e.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The actions themselves would lock or shut down the test machine; only the mapping is tested.
    #[test]
    fn only_known_ids_map_to_actions() {
        assert_eq!(action("lock"), Some(Action::Lock));
        assert_eq!(action("sleep"), Some(Action::Sleep));
        assert_eq!(action("restart"), Some(Action::Shutdown(&["/r", "/t", "0"])));
        assert_eq!(action("shutdown"), Some(Action::Shutdown(&["/s", "/t", "0"])));
        assert_eq!(action("signout"), Some(Action::Shutdown(&["/l"])));
        assert_eq!(action("empty-recycle-bin"), Some(Action::EmptyRecycleBin));
        for id in ["", "LOCK", "notepad.exe", "shutdown /a", "../lock"] {
            assert_eq!(action(id), None, "{id}");
        }
    }

    #[test]
    fn unknown_id_runs_nothing() {
        assert_eq!(
            run_system_command("format c:"),
            Err("unknown system command".to_string())
        );
    }

    #[test]
    fn shutdown_exe_is_an_absolute_system32_path() {
        let exe = shutdown_exe();
        assert!(exe.is_absolute());
        assert!(exe.ends_with("System32\\shutdown.exe"));
    }
}
