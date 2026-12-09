//! Approved scan root commands.

use std::path::Path;

use tauri::{AppHandle, State};

use crate::storage::scan_roots::{
    MergeResult, ScanRoot, load_scan_roots, merge_scan_root, save_scan_roots, validate_scan_root,
};

use super::{DiscoveryState, home_directory, load_roots, roots_path};

#[tauri::command]
pub fn list_scan_roots(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
) -> Result<Vec<ScanRoot>, String> {
    let _guard = state
        .roots_lock
        .lock()
        .map_err(|_| "The scan root settings lock is unavailable.".to_owned())?;
    load_roots(&app)
}

#[tauri::command]
pub fn add_scan_root(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    path: String,
) -> Result<Vec<ScanRoot>, String> {
    let _guard = state
        .roots_lock
        .lock()
        .map_err(|_| "The scan root settings lock is unavailable.".to_owned())?;

    let home = home_directory();
    let root = validate_scan_root(Path::new(&path), home.as_deref())
        .map_err(|error| format!("{error}"))?;

    let path = roots_path(&app)?;
    let mut roots = load_scan_roots(&path).map_err(|error| format!("{error}"))?;

    if merge_scan_root(&mut roots, root) == MergeResult::Added {
        save_scan_roots(&path, &roots).map_err(|error| format!("{error}"))?;
    }

    Ok(roots)
}

#[tauri::command]
pub fn remove_scan_root(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    id: String,
) -> Result<Vec<ScanRoot>, String> {
    let _guard = state
        .roots_lock
        .lock()
        .map_err(|_| "The scan root settings lock is unavailable.".to_owned())?;

    let path = roots_path(&app)?;
    let mut roots = load_scan_roots(&path).map_err(|error| format!("{error}"))?;
    let original_len = roots.len();
    roots.retain(|root| root.id != id);

    if roots.len() != original_len {
        save_scan_roots(&path, &roots).map_err(|error| format!("{error}"))?;
    }

    Ok(roots)
}
