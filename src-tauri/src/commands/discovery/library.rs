//! Library snapshots and persisted candidate edit commands.

use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::discovery::candidate::ScanCandidate;
use crate::discovery::executable::ExecutableKind;
use crate::discovery::library::merge_candidates;
use crate::discovery::manual::{
    inspect_manual_executable, validate_launch_options, validate_title, validate_working_directory,
};
use crate::discovery::scanner::DiscoverySnapshot;
use crate::steam::compatibility::validate_compatibility_tool;
use crate::storage::candidate_overrides::{
    CandidateOverride, remove_candidate_override, upsert_candidate_override,
};

use super::{DiscoveryState, load_cached_snapshot, load_overrides, load_roots, save_overrides};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTarget {
    pub installation_id: String,
    pub account_id: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub target: LibraryTarget,
    pub candidates: Vec<ScanCandidate>,
    pub scanned_at: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateEdit {
    pub id: String,
    pub title: String,
    pub executable: String,
    pub working_directory: String,
    pub launch_options: String,
    #[serde(default)]
    pub compatibility_tool: String,
}

#[tauri::command]
pub fn add_manual_executable(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    path: String,
) -> Result<LibrarySnapshot, String> {
    let _guard = state
        .overrides_lock
        .lock()
        .map_err(|_| "The candidate edit lock is unavailable.".to_owned())?;

    let manual = inspect_manual_executable(Path::new(&path))?;
    let overrides = load_overrides(&app)?;
    let latest = current_snapshot(&app, &state)?;

    let already_present = overrides.iter().any(|edit| edit.id == manual.id)
        || latest.as_ref().is_some_and(|snapshot| {
            snapshot
                .candidates
                .iter()
                .any(|candidate| candidate.id == manual.id)
        });
    if already_present {
        return Err("This executable is already in the library.".to_owned());
    }

    let mut overrides = overrides;
    upsert_candidate_override(
        &mut overrides,
        CandidateOverride {
            id: manual.id,
            title: manual.title,
            executable: manual.executable,
            working_directory: manual.working_directory,
            launch_options: String::new(),
            compatibility_tool: None,
            kind: manual.kind,
            manual: true,
        },
    );
    save_overrides(&app, &overrides)?;

    build_library(&app, &state)
}

#[tauri::command]
pub fn update_candidate(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    edit: CandidateEdit,
) -> Result<LibrarySnapshot, String> {
    let _guard = state
        .overrides_lock
        .lock()
        .map_err(|_| "The candidate edit lock is unavailable.".to_owned())?;

    let title = validate_title(&edit.title)?;
    let executable = inspect_manual_executable(Path::new(edit.executable.trim()))?;
    let working_directory = validate_working_directory(Path::new(edit.working_directory.trim()))?;
    let launch_options = validate_launch_options(&edit.launch_options)?;
    let compatibility_tool = validate_compatibility_tool(&edit.compatibility_tool)?;
    let compatibility_tool = if executable.kind == ExecutableKind::WindowsPe {
        compatibility_tool
    } else {
        None
    };

    let overrides = load_overrides(&app)?;
    let latest = current_snapshot(&app, &state)?;
    let scan_candidates = latest
        .as_ref()
        .map(|snapshot| snapshot.candidates.as_slice())
        .unwrap_or(&[]);
    let current = merge_candidates(scan_candidates, &overrides)
        .into_iter()
        .find(|candidate| candidate.id == edit.id)
        .ok_or_else(|| "The candidate is no longer in the library.".to_owned())?;

    let mut overrides = overrides;
    upsert_candidate_override(
        &mut overrides,
        CandidateOverride {
            id: edit.id,
            title,
            executable: executable.executable,
            working_directory,
            launch_options,
            compatibility_tool,
            kind: executable.kind,
            manual: current.manual,
        },
    );
    save_overrides(&app, &overrides)?;

    build_library(&app, &state)
}

#[tauri::command]
pub fn remove_manual_candidate(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    id: String,
) -> Result<LibrarySnapshot, String> {
    let _guard = state
        .overrides_lock
        .lock()
        .map_err(|_| "The candidate edit lock is unavailable.".to_owned())?;

    let mut overrides = load_overrides(&app)?;
    let existing = overrides
        .iter()
        .find(|edit| edit.id == id)
        .ok_or_else(|| "This candidate has no manual selection to remove.".to_owned())?;
    if !existing.manual {
        return Err("This candidate was not selected manually.".to_owned());
    }

    remove_candidate_override(&mut overrides, &id);
    save_overrides(&app, &overrides)?;

    build_library(&app, &state)
}

#[tauri::command]
pub fn list_library(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
) -> Result<LibrarySnapshot, String> {
    build_library(&app, &state)
}

pub(crate) fn build_library(
    app: &AppHandle,
    state: &DiscoveryState,
) -> Result<LibrarySnapshot, String> {
    let latest = current_snapshot(app, state)?;
    let overrides = load_overrides(app)?;
    let scan_candidates = latest
        .as_ref()
        .map(|snapshot| snapshot.candidates.as_slice())
        .unwrap_or(&[]);
    let candidates = merge_candidates(scan_candidates, &overrides);

    let mut warnings = latest
        .as_ref()
        .map(|snapshot| snapshot.warnings.clone())
        .unwrap_or_default();
    if let Some(snapshot) = &latest {
        if snapshot.cancelled {
            warnings.push("Scan was cancelled; results are partial.".to_owned());
        }
    } else if candidates.is_empty() {
        warnings.push("No scan has been run yet. Add a folder and scan games.".to_owned());
    } else {
        warnings.push(
            "Showing manually selected executables. Run a folder scan to discover more.".to_owned(),
        );
    }

    Ok(LibrarySnapshot {
        target: LibraryTarget {
            installation_id: "local".to_owned(),
            account_id: "local".to_owned(),
            label: "Local folders".to_owned(),
        },
        candidates,
        scanned_at: latest.map(|snapshot| snapshot.scanned_at),
        warnings,
    })
}

fn current_snapshot(
    app: &AppHandle,
    state: &DiscoveryState,
) -> Result<Option<DiscoverySnapshot>, String> {
    let snapshot = match latest_memory_snapshot(state)? {
        Some(snapshot) => Some(snapshot),
        // The cache is only a startup convenience. A missing or damaged cache
        // must never block the library; the next background scan replaces it.
        None => load_cached_snapshot(app).unwrap_or(None),
    };
    let Some(snapshot) = snapshot else {
        return Ok(None);
    };
    let roots = load_roots(app).unwrap_or_default();
    if roots.is_empty()
        || !snapshot
            .root_ids
            .iter()
            .all(|id| roots.iter().any(|root| root.id == *id))
    {
        return Ok(None);
    }
    Ok(Some(snapshot))
}

fn latest_memory_snapshot(state: &DiscoveryState) -> Result<Option<DiscoverySnapshot>, String> {
    let jobs = state
        .jobs
        .lock()
        .map_err(|_| "The scan job registry is unavailable.".to_owned())?;

    Ok(jobs
        .values()
        .filter_map(|job| {
            job.snapshot
                .as_ref()
                .map(|snapshot| (job.sequence, snapshot))
        })
        .max_by_key(|(sequence, _)| *sequence)
        .map(|(_, snapshot)| snapshot.clone()))
}
