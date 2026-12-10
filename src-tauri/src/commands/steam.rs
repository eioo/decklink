use std::path::{Path, PathBuf};

use serde::Deserialize;
use tauri::AppHandle;

use crate::commands::discovery::{load_selected_steam_target, save_selected_steam_target};
use crate::steam::compatibility::{CompatibilityTool, detect_compatibility_tools};
use crate::steam::lifecycle::{self, SteamLifecycleOutcome};
use crate::steam::live::errors::LiveError;
use crate::steam::live::models::{
    LiveCompatibilityChange, LiveCompatibilityReset, LiveCompatibilityState,
    LiveCompatibilityWriteResult, LiveShortcutDraft, LiveShortcutList, LiveShortcutRemoval,
    LiveShortcutRemovalResult, LiveShortcutUpdate, LiveShortcutWriteResult, SteamLiveStatus,
};
use crate::steam::live::service;
use crate::steam::targets::{SteamOverview, SteamTargetSelection, detect_overview};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamTargetRequest {
    pub installation_id: String,
    pub account_id: String,
}

/// Read-only overview of detected Steam installations and accounts.
#[tauri::command]
pub fn list_steam_targets(app: AppHandle) -> Result<SteamOverview, String> {
    let home = home_directory()?;
    let mut overview = detect_overview(&home);
    let stored = load_selected_steam_target(&app)?;
    let has_stored = stored.is_some();
    let selected = stored.and_then(|selection| {
        let installation = overview
            .installations
            .iter()
            .find(|installation| installation.id == selection.installation_id)?;
        let account = installation
            .accounts
            .iter()
            .find(|account| account.id == selection.account_id)?;
        Some(SteamTargetSelection {
            installation_id: installation.id.clone(),
            account_id: account.id.clone(),
            label: account.label.clone(),
        })
    });
    if selected.is_none() && has_stored {
        overview
            .warnings
            .push("The selected Steam target is no longer available.".to_owned());
    }
    Ok(overview.with_selected(selected))
}

/// Confirms one detected installation/account as the shortcut source.
#[tauri::command]
pub fn set_steam_target(
    app: AppHandle,
    target: SteamTargetRequest,
) -> Result<SteamOverview, String> {
    let home = home_directory()?;
    let overview = detect_overview(&home);
    let installation = overview
        .installations
        .iter()
        .find(|installation| installation.id == target.installation_id)
        .ok_or_else(|| "The selected Steam installation is no longer available.".to_owned())?;
    let account = installation
        .accounts
        .iter()
        .find(|account| account.id == target.account_id)
        .ok_or_else(|| "The selected Steam account is no longer available.".to_owned())?;
    if let Some(error) = &account.read_error {
        return Err(format!(
            "The selected Steam account's shortcuts cannot be read: {error}"
        ));
    }

    let selection = SteamTargetSelection {
        installation_id: installation.id.clone(),
        account_id: account.id.clone(),
        label: account.label.clone(),
    };
    save_selected_steam_target(&app, Some(&selection))?;
    Ok(overview.with_selected(Some(selection)))
}

/// Installed Proton builds and custom compatibility tools, for a saved
/// per-game choice. Nothing is written to Steam in this build.
#[tauri::command]
pub fn list_compatibility_tools() -> Result<Vec<CompatibilityTool>, String> {
    let home = home_directory()?;
    Ok(detect_compatibility_tools(&home))
}

/// Read-only status of DeckLink's live Steam connection.
#[tauri::command]
pub async fn get_steam_live_status() -> Result<SteamLiveStatus, LiveError> {
    let home = live_home()?;
    Ok(service::status(&home).await)
}

/// Gracefully close Steam for an offline import. Never force-kills.
#[tauri::command]
pub async fn close_steam(confirm: bool) -> Result<SteamLifecycleOutcome, String> {
    if !confirm {
        return Err("Closing Steam requires explicit confirmation.".to_owned());
    }
    let home = home_directory()?;
    lifecycle::close(&home).await
}

/// Reopen the selected Steam installation after an offline import.
#[tauri::command]
pub fn launch_steam(app: AppHandle, confirm: bool) -> Result<(), String> {
    if !confirm {
        return Err("Starting Steam requires explicit confirmation.".to_owned());
    }
    let home = home_directory()?;
    let overview = detect_overview(&home);
    let selected = load_selected_steam_target(&app)?;
    let installation = selected
        .and_then(|selection| {
            overview
                .installations
                .iter()
                .find(|installation| installation.id == selection.installation_id)
                .cloned()
        })
        .or_else(|| overview.installations.first().cloned())
        .ok_or_else(|| "No Steam installation is available to start.".to_owned())?;
    lifecycle::launch(Path::new(&installation.path), installation.flavor)
}

/// Read non-Steam shortcuts from the running Steam client.
#[tauri::command]
pub async fn list_live_shortcuts() -> Result<LiveShortcutList, LiveError> {
    let home = live_home()?;
    service::list_shortcuts(&home).await
}

/// Read the forced compatibility tool for one live non-Steam shortcut.
#[tauri::command]
pub async fn get_live_compatibility(app_id: u32) -> Result<LiveCompatibilityState, LiveError> {
    let home = live_home()?;
    service::read_compatibility(&home, app_id).await
}

/// Create one non-Steam shortcut through the running Steam client.
#[tauri::command]
pub async fn create_live_shortcut(
    draft: LiveShortcutDraft,
) -> Result<LiveShortcutWriteResult, LiveError> {
    let home = live_home()?;
    service::create_shortcut(&home, draft).await
}

/// Update one existing non-Steam shortcut through the running Steam client.
#[tauri::command]
pub async fn update_live_shortcut(
    update: LiveShortcutUpdate,
) -> Result<LiveShortcutWriteResult, LiveError> {
    let home = live_home()?;
    service::update_shortcut(&home, update).await
}

/// Remove one existing non-Steam shortcut after an explicit confirmation.
#[tauri::command]
pub async fn remove_live_shortcut(
    removal: LiveShortcutRemoval,
) -> Result<LiveShortcutRemovalResult, LiveError> {
    let home = live_home()?;
    service::remove_shortcut(&home, removal).await
}

/// Force one compatibility tool on a non-Steam shortcut.
#[tauri::command]
pub async fn set_live_compatibility(
    change: LiveCompatibilityChange,
) -> Result<LiveCompatibilityWriteResult, LiveError> {
    let home = live_home()?;
    service::set_compatibility(&home, change).await
}

/// Reset a non-Steam shortcut to Steam's default compatibility behaviour.
#[tauri::command]
pub async fn reset_live_compatibility(
    reset: LiveCompatibilityReset,
) -> Result<LiveCompatibilityWriteResult, LiveError> {
    let home = live_home()?;
    service::reset_compatibility(&home, reset).await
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

pub(crate) fn live_home() -> Result<PathBuf, LiveError> {
    home_directory().map_err(|message| LiveError::new("home_unavailable", message, false))
}
