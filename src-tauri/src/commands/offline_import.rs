//! Tauri boundary for the closed-Steam `shortcuts.vdf` import fallback.

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, State};

use crate::commands::discovery::{home_directory, load_selected_steam_target};
use crate::steam::live::process::steam_is_running;
use crate::steam::offline_import::{
    ImportBackupList, ImportBackupSummary, OfflineImportOutcome, OfflineImportPlan,
    OfflineShortcutDraft, apply_offline_import as apply_import,
    list_import_backups as list_backups, plan_offline_import as plan_import,
    restore_import_backup as restore_backup,
};

#[derive(Default)]
pub struct OfflineImportState {
    lock: Mutex<()>,
}

#[tauri::command]
pub fn plan_offline_import(
    app: AppHandle,
    drafts: Vec<OfflineShortcutDraft>,
) -> Result<OfflineImportPlan, String> {
    let (home, selection) = target(&app)?;
    plan_import(&home, &selection, &drafts, steam_is_running(&home))
}

#[tauri::command]
pub fn apply_offline_import(
    app: AppHandle,
    state: State<'_, OfflineImportState>,
    plan: OfflineImportPlan,
    confirm: bool,
) -> Result<OfflineImportOutcome, String> {
    let _guard = state
        .lock
        .lock()
        .map_err(|_| "The offline import lock is unavailable.".to_owned())?;
    let (home, selection) = target(&app)?;
    let backup_root = backup_root(&app)?;
    apply_import(
        &home,
        &selection,
        &plan,
        confirm,
        steam_is_running(&home),
        &backup_root,
    )
}

#[tauri::command]
pub fn list_import_backups(app: AppHandle) -> Result<ImportBackupList, String> {
    list_backups(&backup_root(&app)?)
}

#[tauri::command]
pub fn restore_import_backup(
    app: AppHandle,
    state: State<'_, OfflineImportState>,
    backup_id: String,
    confirm: bool,
) -> Result<ImportBackupSummary, String> {
    let _guard = state
        .lock
        .lock()
        .map_err(|_| "The offline import lock is unavailable.".to_owned())?;
    let (home, selection) = target(&app)?;
    let backup_root = backup_root(&app)?;
    restore_backup(
        &home,
        &selection,
        &backup_root,
        &backup_id,
        confirm,
        steam_is_running(&home),
    )
}

fn target(
    app: &AppHandle,
) -> Result<(PathBuf, crate::steam::targets::SteamTargetSelection), String> {
    let home =
        home_directory().ok_or_else(|| "Could not determine the home directory.".to_owned())?;
    let selection = load_selected_steam_target(app)?.ok_or_else(|| {
        "Confirm a Steam account in Settings before importing offline.".to_owned()
    })?;
    Ok((home, selection))
}

fn backup_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|path| path.join("backups"))
        .map_err(|error| format!("Could not resolve the app data directory: {error}"))
}
