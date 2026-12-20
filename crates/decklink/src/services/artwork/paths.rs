//! Local paths for artwork credentials, preferences and caches.

use std::path::PathBuf;

use crate::artwork::credentials::CREDENTIALS_FILE_NAME;
use crate::services::context::AppHandle;
use crate::storage::artwork_preferences::ARTWORK_PREFERENCES_FILE_NAME;
use crate::storage::artwork_selections::ARTWORK_SELECTIONS_FILE_NAME;
use crate::storage::steam_pics::STEAM_PICS_CACHE_FILE_NAME;

pub(super) fn preferences_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(ARTWORK_PREFERENCES_FILE_NAME))
}

pub(super) fn artwork_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(ARTWORK_SELECTIONS_FILE_NAME))
}

pub(super) fn credentials_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(CREDENTIALS_FILE_NAME))
}

pub(super) fn steam_pics_cache_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_cache_dir()
        .map_err(|error| format!("Could not resolve the app cache directory: {error}"))?;
    Ok(directory.join(STEAM_PICS_CACHE_FILE_NAME))
}
