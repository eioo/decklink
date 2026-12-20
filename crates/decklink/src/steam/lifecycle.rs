//! Explicit, user-confirmed Steam lifecycle control for offline imports.
//!
//! Closing Steam is requested with SIGTERM and never escalated to SIGKILL.
//! The caller must have warned the user that downloads or a running game may be
//! interrupted, and only a Steam instance that DeckLink stopped is restarted.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::Serialize;

use crate::steam::live::process::{running_steam_pids, steam_is_running};
use crate::steam::targets::SteamFlavor;

const CLOSE_TIMEOUT: Duration = Duration::from_secs(30);
const CLOSE_POLL_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamLifecycleOutcome {
    /// True when Steam was running and DeckLink asked it to close.
    pub was_running: bool,
}

/// Requests a graceful Steam shutdown and waits for every Steam process to
/// disappear. A timeout leaves Steam untouched and returns an actionable error.
pub async fn close(home: &Path) -> Result<SteamLifecycleOutcome, String> {
    let pids = running_steam_pids(home);
    if pids.is_empty() {
        if steam_is_running(home) {
            return Err(
                "Steam is running, but DeckLink could not identify a Steam process to close. Close Steam manually, then try again."
                    .to_owned(),
            );
        }
        return Ok(SteamLifecycleOutcome { was_running: false });
    }

    let mut signalled = 0_usize;
    for pid in &pids {
        let result = unsafe { libc::kill(*pid as libc::pid_t, libc::SIGTERM) };
        if result == 0 {
            signalled += 1;
        } else {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(format!(
                    "Steam is running, but DeckLink could not ask it to close (PID {pid}): {error}."
                ));
            }
        }
    }
    if signalled == 0 {
        return Err(
            "Steam is running, but DeckLink could not find a Steam process to close.".to_owned(),
        );
    }

    let mut waited = Duration::ZERO;
    while waited < CLOSE_TIMEOUT {
        if running_steam_pids(home).is_empty() {
            return Ok(SteamLifecycleOutcome { was_running: true });
        }
        tokio::time::sleep(CLOSE_POLL_INTERVAL).await;
        waited += CLOSE_POLL_INTERVAL;
    }

    Err(format!(
        "Steam did not close within {} seconds. Close Steam manually, then try the import again.",
        CLOSE_TIMEOUT.as_secs()
    ))
}

/// Reopens the detected Steam installation after an offline import.
pub fn launch(installation: &Path, flavor: SteamFlavor) -> Result<(), String> {
    let mut command = match flavor {
        SteamFlavor::Flatpak => {
            let mut command = Command::new("flatpak");
            command.args(["run", "com.valvesoftware.Steam", "-silent"]);
            command
        }
        SteamFlavor::Native => {
            let script = installation.join("steam.sh");
            if script.is_file() {
                let mut command = Command::new(script);
                command.arg("-silent");
                command
            } else {
                let mut command = Command::new("steam");
                command.arg("-silent");
                command
            }
        }
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let mut child = command
        .spawn()
        .map_err(|error| format!("Could not start Steam: {error}"))?;
    // Reap the launcher without blocking DeckLink. Steam itself keeps running.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_outcome_reports_whether_steam_was_running() {
        let value = SteamLifecycleOutcome { was_running: true };
        let json = serde_json::to_value(value).expect("serialize");
        assert_eq!(json["wasRunning"], true);
    }
}
