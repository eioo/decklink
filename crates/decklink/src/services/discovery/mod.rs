//! Read-only discovery commands and job state.
//!
//! The command surface is split by responsibility: roots, scan jobs and the
//! merged library/edit view. Shared state and local settings paths live here.

pub mod identity;
pub mod library;
pub mod roots;
pub mod scan;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::services::context::AppHandle;

use crate::discovery::scanner::DiscoverySnapshot;
use crate::steam::targets::SteamTargetSelection;
use crate::storage::candidate_overrides::{
    CANDIDATE_OVERRIDES_FILE_NAME, CandidateOverride, load_candidate_overrides,
    save_candidate_overrides,
};
use crate::storage::installation_overrides::{
    INSTALLATION_OVERRIDES_FILE_NAME, InstallationOverride, load_installation_overrides,
    save_installation_overrides,
};
use crate::storage::library_snapshot::{
    LIBRARY_SNAPSHOT_FILE_NAME, load_library_snapshot, save_library_snapshot,
};
use crate::storage::scan_roots::{SCAN_ROOTS_FILE_NAME, ScanRoot, load_scan_roots};
use crate::storage::steam_target::{STEAM_TARGET_FILE_NAME, load_steam_target, save_steam_target};

#[derive(Default)]
pub struct DiscoveryState {
    jobs: Arc<Mutex<HashMap<String, scan::ScanJobRecord>>>,
    roots_lock: Mutex<()>,
    overrides_lock: Mutex<()>,
    snapshot_lock: Arc<Mutex<()>>,
}

/// Serialises read-modify-write cycles on `library-snapshot.json`.
///
/// The scan worker clones the `Arc` and takes the same lock only around its
/// save, so a slow scan or a network call never blocks identity validation.
pub(super) fn lock_snapshot(lock: &Mutex<()>) -> Result<MutexGuard<'_, ()>, String> {
    lock.lock()
        .map_err(|_| "The cached library lock is unavailable.".to_owned())
}

fn roots_path(app: &AppHandle) -> Result<PathBuf, String> {
    config_path(app, SCAN_ROOTS_FILE_NAME)
}

fn overrides_path(app: &AppHandle) -> Result<PathBuf, String> {
    config_path(app, CANDIDATE_OVERRIDES_FILE_NAME)
}

fn library_snapshot_path(app: &AppHandle) -> Result<PathBuf, String> {
    config_path(app, LIBRARY_SNAPSHOT_FILE_NAME)
}

fn installation_overrides_path(app: &AppHandle) -> Result<PathBuf, String> {
    config_path(app, INSTALLATION_OVERRIDES_FILE_NAME)
}

fn steam_target_path(app: &AppHandle) -> Result<PathBuf, String> {
    config_path(app, STEAM_TARGET_FILE_NAME)
}

pub(crate) fn load_selected_steam_target(
    app: &AppHandle,
) -> Result<Option<SteamTargetSelection>, String> {
    load_steam_target(&steam_target_path(app)?)
}

pub(crate) fn save_selected_steam_target(
    app: &AppHandle,
    target: Option<&SteamTargetSelection>,
) -> Result<(), String> {
    save_steam_target(&steam_target_path(app)?, target)
}

fn config_path(app: &AppHandle, file_name: &str) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not resolve the app config directory: {error}"))?;
    Ok(directory.join(file_name))
}

fn load_roots(app: &AppHandle) -> Result<Vec<ScanRoot>, String> {
    let path = roots_path(app)?;
    load_scan_roots(&path).map_err(|error| format!("{error}"))
}

fn load_overrides(app: &AppHandle) -> Result<Vec<CandidateOverride>, String> {
    let path = overrides_path(app)?;
    load_candidate_overrides(&path).map_err(|error| format!("{error}"))
}

fn save_overrides(app: &AppHandle, overrides: &[CandidateOverride]) -> Result<(), String> {
    let path = overrides_path(app)?;
    save_candidate_overrides(&path, overrides).map_err(|error| format!("{error}"))
}

fn load_installation_decisions(app: &AppHandle) -> Result<Vec<InstallationOverride>, String> {
    let path = installation_overrides_path(app)?;
    load_installation_overrides(&path).map_err(|error| format!("{error}"))
}

fn save_installation_decisions(
    app: &AppHandle,
    installations: &[InstallationOverride],
) -> Result<(), String> {
    let path = installation_overrides_path(app)?;
    save_installation_overrides(&path, installations).map_err(|error| format!("{error}"))
}

fn load_cached_snapshot(app: &AppHandle) -> Result<Option<DiscoverySnapshot>, String> {
    let path = library_snapshot_path(app)?;
    load_library_snapshot(&path).map_err(|error| format!("{error}"))
}

fn save_cached_snapshot(app: &AppHandle, snapshot: &DiscoverySnapshot) -> Result<(), String> {
    let path = library_snapshot_path(app)?;
    save_library_snapshot(&path, snapshot).map_err(|error| format!("{error}"))
}

pub(crate) fn home_directory() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
}
