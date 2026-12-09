use std::path::PathBuf;

use crate::steam::targets::{SteamOverview, detect_overview};

/// Read-only overview of detected Steam installations and accounts.
#[tauri::command]
pub fn list_steam_targets() -> Result<SteamOverview, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "Could not determine the home directory.".to_owned())?;

    if !home.is_dir() {
        return Err("The home directory does not exist or is not readable.".to_owned());
    }

    Ok(detect_overview(&home))
}
