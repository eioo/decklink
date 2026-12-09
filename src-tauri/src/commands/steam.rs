use std::path::PathBuf;

use crate::steam::compatibility::{CompatibilityTool, detect_compatibility_tools};
use crate::steam::targets::{SteamOverview, detect_overview};

/// Read-only overview of detected Steam installations and accounts.
#[tauri::command]
pub fn list_steam_targets() -> Result<SteamOverview, String> {
    let home = home_directory()?;
    Ok(detect_overview(&home))
}

/// Installed Proton builds and custom compatibility tools, for a saved
/// per-game choice. Nothing is written to Steam in this build.
#[tauri::command]
pub fn list_compatibility_tools() -> Result<Vec<CompatibilityTool>, String> {
    let home = home_directory()?;
    Ok(detect_compatibility_tools(&home))
}

fn home_directory() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "Could not determine the home directory.".to_owned())?;

    if !home.is_dir() {
        return Err("The home directory does not exist or is not readable.".to_owned());
    }

    Ok(home)
}
