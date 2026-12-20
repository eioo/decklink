//! Library snapshots and persisted candidate edit commands.

use std::path::Path;

use crate::services::context::{AppHandle, State};
use serde::{Deserialize, Serialize};

use crate::discovery::MANUAL_INSTALLATION_ID;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::duplicates::{
    ShortcutMatch, ShortcutMatchKind, apply_compatibility_tools, match_shortcuts,
};
use crate::discovery::executable::ExecutableKind;
use crate::discovery::installation_edit::{
    InstallationEditContext, InstallationEditRequest, apply_installation_edit,
};
use crate::discovery::library::{
    candidate_exists as candidate_exists_in, merge_candidates, merge_library,
};
use crate::discovery::manual::{
    inspect_manual_executable, validate_launch_options, validate_title, validate_working_directory,
};
use crate::discovery::model::Installation;
use crate::discovery::scanner::DiscoverySnapshot;
use crate::steam::compatibility::validate_compatibility_tool;
use crate::steam::files::read_bounded;
use crate::steam::targets::{
    SteamShortcut, SteamTargetSelection, config_path_for_target, read_shortcuts_for_target,
};
use crate::storage::candidate_overrides::{
    CandidateOverride, remove_candidate_override, upsert_candidate_override,
};
use crate::storage::installation_overrides::TargetAnchor;

use super::{
    DiscoveryState, home_directory, load_cached_snapshot, load_installation_decisions,
    load_overrides, load_roots, load_selected_steam_target, save_installation_decisions,
    save_library_edits, save_overrides,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTarget {
    pub installation_id: String,
    pub account_id: String,
    pub label: String,
    pub confirmed: bool,
}

const MAX_CONFIG_BYTES: u64 = 16_777_216;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub target: LibraryTarget,
    pub candidates: Vec<ScanCandidate>,
    pub installations: Vec<Installation>,
    #[serde(default)]
    pub shortcuts: Vec<SteamShortcut>,
    #[serde(default)]
    pub shortcut_matches: Vec<ShortcutMatch>,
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

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityEdit {
    pub app_id: Option<u64>,
    pub sgdb_game_id: Option<u64>,
    pub sgdb_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationEdit {
    pub id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub preferred_target: Option<TargetAnchor>,
    #[serde(default)]
    pub alternative_target_ids: Vec<String>,
    #[serde(default)]
    pub ignored_target_ids: Vec<String>,
    #[serde(default)]
    pub app_id: Option<u64>,
    #[serde(default)]
    pub sgdb_game_id: Option<u64>,
    #[serde(default)]
    pub sgdb_name: Option<String>,
    #[serde(default)]
    pub confirmed: bool,
}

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

pub fn update_candidate(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    edit: CandidateEdit,
) -> Result<LibrarySnapshot, String> {
    update_candidate_with_identity(app, state, edit, None)
}

pub fn update_candidate_with_identity(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    edit: CandidateEdit,
    identity: Option<IdentityEdit>,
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

    let installation_id = current.installation_id.clone();
    let mut decisions = if installation_id == MANUAL_INSTALLATION_ID {
        Vec::new()
    } else {
        load_installation_decisions(&app)?
    };
    let existing = decisions
        .iter()
        .find(|decision| decision.id == installation_id)
        .cloned();
    let installation = latest.as_ref().and_then(|snapshot| {
        snapshot
            .installations
            .iter()
            .find(|installation| installation.id == installation_id)
    });
    let scan_current = scan_candidates
        .iter()
        .find(|candidate| candidate.id == current.id || candidate.executable == current.executable);
    let current_display_title = existing
        .as_ref()
        .and_then(|decision| decision.title.clone())
        .or_else(|| {
            installation.map(|installation| {
                if current.recommended
                    && scan_current.is_some_and(|scan| current.title != scan.title)
                {
                    current.title.clone()
                } else {
                    installation.title.clone()
                }
            })
        })
        .unwrap_or_else(|| current.title.clone());
    let title_changed = title != current_display_title;
    let mut overrides = overrides;
    upsert_candidate_override(
        &mut overrides,
        CandidateOverride {
            id: edit.id.clone(),
            title: title.clone(),
            executable: executable.executable,
            working_directory,
            launch_options,
            compatibility_tool,
            kind: executable.kind,
            manual: current.manual,
        },
    );

    // The installation title is the display name. Write it only when the user
    // actually changed the title; a launch-option-only save must not retitle an
    // installation through the legacy candidate-title promotion. Identity edits
    // carry the existing target decisions forward and never confirm an install.
    let identity_changed = identity.is_some();
    if identity_changed
        && (installation_id == MANUAL_INSTALLATION_ID
            || (installation.is_none() && existing.is_none()))
    {
        return Err("The installation is no longer in the library.".to_owned());
    }
    let mut installation_changed = false;
    if installation_id != MANUAL_INSTALLATION_ID
        && (title_changed || identity_changed)
        && (installation.is_some() || existing.is_some())
    {
        let mut preferred_target = existing
            .as_ref()
            .and_then(|decision| decision.preferred_target.clone());
        if title_changed && let Some(target) = preferred_target.as_mut() {
            target.title = Some(title.clone());
        }
        let decision_title = if title_changed {
            Some(title.clone())
        } else {
            existing
                .as_ref()
                .and_then(|decision| decision.title.clone())
        };
        let mut request = InstallationEditRequest::preserving_existing(
            installation_id,
            decision_title,
            preferred_target,
            existing.as_ref(),
        );
        if let Some(identity) = identity {
            request.app_id = identity.app_id;
            request.sgdb_game_id = identity.sgdb_game_id;
            request.sgdb_name = identity
                .sgdb_name
                .map(|name| name.trim().to_owned())
                .filter(|name| !name.is_empty());
        }
        apply_installation_edit(
            request,
            InstallationEditContext {
                installation,
                existing_decision: existing.as_ref(),
            },
            &mut decisions,
        )?;
        installation_changed = true;
    }

    if installation_changed {
        save_library_edits(&app, &overrides, &decisions)?;
    } else {
        save_overrides(&app, &overrides)?;
    }

    build_library(&app, &state)
}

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

pub fn list_library(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
) -> Result<LibrarySnapshot, String> {
    build_library(&app, &state)
}

pub fn update_installation(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    edit: InstallationEdit,
) -> Result<LibrarySnapshot, String> {
    let _guard = state
        .overrides_lock
        .lock()
        .map_err(|_| "The installation edit lock is unavailable.".to_owned())?;

    let latest = current_snapshot(&app, &state)?;
    let mut decisions = load_installation_decisions(&app)?;
    let existing = decisions
        .iter()
        .find(|decision| decision.id == edit.id)
        .cloned();
    let installation = latest.as_ref().and_then(|snapshot| {
        snapshot
            .installations
            .iter()
            .find(|installation| installation.id == edit.id)
    });
    apply_installation_edit(
        InstallationEditRequest {
            id: edit.id,
            title: edit.title,
            preferred_target: edit.preferred_target,
            alternative_target_ids: edit.alternative_target_ids,
            ignored_target_ids: edit.ignored_target_ids,
            app_id: edit.app_id,
            sgdb_game_id: edit.sgdb_game_id,
            sgdb_name: edit.sgdb_name,
            confirmed: edit.confirmed,
        },
        InstallationEditContext {
            installation,
            existing_decision: existing.as_ref(),
        },
        &mut decisions,
    )?;
    save_installation_decisions(&app, &decisions)?;

    build_library(&app, &state)
}

pub(crate) fn build_library(
    app: &AppHandle,
    state: &DiscoveryState,
) -> Result<LibrarySnapshot, String> {
    let latest = current_snapshot(app, state)?;
    let overrides = load_overrides(app)?;
    let installation_decisions = load_installation_decisions(app)?;
    let scan_candidates = latest
        .as_ref()
        .map(|snapshot| snapshot.candidates.as_slice())
        .unwrap_or(&[]);
    let scan_installations = latest
        .as_ref()
        .map(|snapshot| snapshot.installations.as_slice())
        .unwrap_or(&[]);
    let (mut candidates, installations) = merge_library(
        scan_candidates,
        scan_installations,
        &overrides,
        &installation_decisions,
    );

    let mut warnings = latest
        .as_ref()
        .map(|snapshot| snapshot.warnings.clone())
        .unwrap_or_default();
    let selection = match load_selected_steam_target(app) {
        Ok(selection) => selection,
        Err(error) => {
            warnings.push(error);
            None
        }
    };
    let target = match &selection {
        Some(selection) => LibraryTarget {
            installation_id: selection.installation_id.clone(),
            account_id: selection.account_id.clone(),
            label: selection.label.clone(),
            confirmed: true,
        },
        None => LibraryTarget {
            installation_id: "local".to_owned(),
            account_id: "local".to_owned(),
            label: "Local folders".to_owned(),
            confirmed: false,
        },
    };

    let mut shortcuts = Vec::new();
    let mut shortcut_matches = Vec::new();
    if let Some(selection) = &selection {
        match home_directory() {
            Some(home) => match read_shortcuts_for_target(&home, selection) {
                Ok(found) => {
                    shortcuts = found;
                    shortcut_matches = match_shortcuts(&mut candidates, &shortcuts);
                    let needs_compatibility = shortcut_matches.iter().any(|matched| {
                        matched.kind == ShortcutMatchKind::Executable
                            && candidates.iter().any(|candidate| {
                                candidate.id == matched.candidate_id
                                    && candidate
                                        .compatibility_tool
                                        .as_deref()
                                        .is_some_and(|tool| !tool.trim().is_empty())
                            })
                    });
                    if needs_compatibility {
                        let config = read_target_config(&home, selection);
                        apply_compatibility_tools(
                            &mut shortcut_matches,
                            &candidates,
                            config.as_deref(),
                        );
                    }
                }
                Err(error) => warnings.push(error),
            },
            None => warnings.push(
                "Could not determine the home directory for Steam shortcut matching.".to_owned(),
            ),
        }
    }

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
        target,
        candidates,
        installations,
        shortcuts,
        shortcut_matches,
        scanned_at: latest.map(|snapshot| snapshot.scanned_at),
        warnings,
    })
}

fn read_target_config(home: &Path, selection: &SteamTargetSelection) -> Option<String> {
    let path = config_path_for_target(home, selection).ok()?;
    let bytes = read_bounded(&path, MAX_CONFIG_BYTES).ok()?;
    String::from_utf8(bytes).ok()
}

/// Resolves whether one candidate id exists in the merged library.
///
/// Unlike [`build_library`] this performs no Steam shortcut matching, no
/// materialization of installation decisions and no serialization; preferred
/// targets are checked directly instead of being synthesized as candidates.
pub(crate) fn candidate_exists(
    app: &AppHandle,
    state: &DiscoveryState,
    id: &str,
) -> Result<bool, String> {
    let latest = current_snapshot(app, state)?;
    let overrides = load_overrides(app)?;
    let installation_decisions = load_installation_decisions(app)?;
    let scan_candidates = latest
        .as_ref()
        .map(|snapshot| snapshot.candidates.as_slice())
        .unwrap_or(&[]);
    Ok(candidate_exists_in(
        scan_candidates,
        &overrides,
        &installation_decisions,
        id,
    ))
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

#[cfg(test)]
mod tests;
