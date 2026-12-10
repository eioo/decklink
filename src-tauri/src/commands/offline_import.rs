//! Tauri boundary for the closed-Steam `shortcuts.vdf` import fallback.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use futures_util::{StreamExt, stream};
use tauri::{AppHandle, Manager, State};

use crate::commands::artwork::{ArtworkState, artwork_image_cache_path, load_saved_artwork};
use crate::commands::discovery::{home_directory, load_selected_steam_target};
use crate::steam::artwork_image;
use crate::steam::live::process::steam_is_running;
use crate::steam::offline_artwork::{self, PreparedOfflineArtwork};
use crate::steam::offline_import::{
    ImportBackupList, ImportBackupSummary, OfflineImportOutcome, OfflineImportPlan,
    OfflineShortcutDraft, apply_offline_import_with_artwork as apply_import,
    list_import_backups as list_backups, plan_offline_import as plan_import,
    restore_import_backup as restore_backup,
};

const ARTWORK_PREPARE_CONCURRENCY: usize = 4;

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
pub async fn apply_offline_import(
    app: AppHandle,
    state: State<'_, OfflineImportState>,
    artwork_state: State<'_, ArtworkState>,
    plan: OfflineImportPlan,
    confirm: bool,
) -> Result<OfflineImportOutcome, String> {
    if !confirm {
        return Err("Offline import requires explicit confirmation.".to_owned());
    }
    let (home, selection) = target(&app)?;
    let steam_running = steam_is_running(&home);
    if steam_running {
        return Err(
            "Steam is running. Close Steam before using offline import, or use the live client."
                .to_owned(),
        );
    }

    let mut prepared = HashMap::new();
    let candidate_ids: Vec<String> = plan
        .shortcuts
        .iter()
        .map(|shortcut| shortcut.candidate_id.clone())
        .chain(
            plan.updates
                .iter()
                .map(|shortcut| shortcut.candidate_id.clone()),
        )
        .filter(|candidate_id| !candidate_id.is_empty())
        .collect();
    if !candidate_ids.is_empty() {
        let selections = load_saved_artwork(&app, artwork_state.inner())?;
        let cache_dir = artwork_image_cache_path(&app)?;
        let client = artwork_image::client()?;
        let jobs: Vec<(String, crate::artwork::model::CandidateArtwork)> = candidate_ids
            .into_iter()
            .filter_map(|candidate_id| {
                selections
                    .iter()
                    .find(|artwork| artwork.candidate_id == candidate_id)
                    .cloned()
                    .map(|artwork| (candidate_id, artwork))
            })
            .collect();
        let prepared_values: Vec<(String, PreparedOfflineArtwork)> = stream::iter(jobs)
            .map(|(candidate_id, artwork)| {
                let client = &client;
                let cache_dir = &cache_dir;
                async move {
                    (
                        candidate_id,
                        offline_artwork::prepare(client, &artwork, cache_dir).await,
                    )
                }
            })
            .buffer_unordered(ARTWORK_PREPARE_CONCURRENCY)
            .collect()
            .await;
        prepared.extend(prepared_values);
    }

    let _guard = state
        .lock
        .lock()
        .map_err(|_| "The offline import lock is unavailable.".to_owned())?;
    let backup_root = backup_root(&app)?;
    apply_import(
        &home,
        &selection,
        &plan,
        confirm,
        steam_is_running(&home),
        &backup_root,
        &mut prepared,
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
