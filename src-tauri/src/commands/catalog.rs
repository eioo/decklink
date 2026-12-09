//! Steam catalog status, refresh and title resolution commands.

use std::collections::BTreeMap;
use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};

use crate::artwork::model::validate_candidate_id;
use crate::catalog::matcher::{SteamCandidate, SteamResolution};
use crate::catalog::{CatalogState, CatalogStatus, ensure_loaded, refresh};
use crate::discovery::manual::validate_title;
use crate::storage::steam_matches::{
    STEAM_MATCHES_FILE_NAME, load_steam_matches, save_steam_matches,
};

#[tauri::command]
pub async fn steam_catalog_status(app: AppHandle) -> CatalogStatus {
    let loading_app = app.clone();
    let _ = tauri::async_runtime::spawn_blocking(move || {
        let state = loading_app.state::<CatalogState>();
        let _ = ensure_loaded(&loading_app, state.inner());
    })
    .await;

    let state = app.state::<CatalogState>();
    state.status()
}

#[tauri::command]
pub async fn steam_catalog_refresh(
    app: AppHandle,
    state: State<'_, CatalogState>,
    force: bool,
) -> Result<CatalogStatus, String> {
    Ok(refresh(app, state.inner(), force).await)
}

#[tauri::command]
pub fn steam_resolve_game(
    app: AppHandle,
    state: State<'_, CatalogState>,
    title: String,
    game_key: Option<String>,
) -> SteamResolution {
    let title = match validate_title(&title) {
        Ok(value) => value,
        Err(_) => {
            return SteamResolution::NotFound {
                candidates: Vec::new(),
            };
        }
    };
    let _ = ensure_loaded(&app, state.inner());

    if let Some(game_key) = game_key
        && validate_candidate_id(&game_key).is_ok()
        && let Ok(matches) = load_matches(&app)
        && let Some(app_id) = matches.get(&game_key).copied()
    {
        let index = state.index();
        let name = index
            .as_ref()
            .and_then(|index| index.game(app_id))
            .map_or_else(|| title.clone(), |game| game.name.clone());
        return SteamResolution::Matched {
            candidate: SteamCandidate {
                app_id,
                name,
                score: 1.0,
                reason: "Saved match".to_owned(),
            },
            method: "override".to_owned(),
        };
    }

    let Some(index) = state.index() else {
        return SteamResolution::CatalogUnavailable;
    };
    index.resolve(&title)
}

#[tauri::command]
pub fn steam_confirm_match(app: AppHandle, game_key: String, app_id: u32) -> Result<(), String> {
    validate_candidate_id(&game_key)?;
    if app_id == 0 {
        return Err("Choose a valid Steam App ID.".to_owned());
    }
    let mut matches = load_matches(&app)?;
    matches.insert(game_key, app_id);
    save_matches(&app, &matches)
}

#[tauri::command]
pub fn steam_clear_match(app: AppHandle, game_key: String) -> Result<(), String> {
    validate_candidate_id(&game_key)?;
    let mut matches = load_matches(&app)?;
    if matches.remove(&game_key).is_some() {
        save_matches(&app, &matches)?;
    }
    Ok(())
}

pub fn confirmed_match(app: &AppHandle, game_key: &str) -> Option<u32> {
    load_matches(app).ok()?.get(game_key).copied()
}

fn load_matches(app: &AppHandle) -> Result<BTreeMap<String, u32>, String> {
    load_steam_matches(&matches_path(app)?)
}

fn save_matches(app: &AppHandle, matches: &BTreeMap<String, u32>) -> Result<(), String> {
    save_steam_matches(&matches_path(app)?, matches)
}

fn matches_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(STEAM_MATCHES_FILE_NAME))
}
