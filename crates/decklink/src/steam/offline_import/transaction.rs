//! Transaction writer for validated offline imports.
//!
//! A plan records the original file fingerprints. Applying the plan re-reads
//! each file, rejects a stale plan, backs up the originals, journals the
//! transaction, writes temporary files and atomically renames them.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::steam::binary_vdf::{VdfDocument, parse_document, serialize_document};
use crate::steam::compat_config::{read_compat_tool, set_compat_tool};
use crate::steam::compatibility::validate_compatibility_tool;
use crate::steam::files::read_bounded;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::offline_artwork::{self, OfflineArtworkOutcome, PreparedOfflineArtwork};
use crate::steam::shortcut_document::{empty_document, insert_shortcut, update_shortcut};
use crate::steam::shortcuts::read_shortcuts;
use crate::steam::targets::{
    SteamTargetSelection, config_path_for_target, shortcuts_path_for_target,
};

use super::duplicate_reason;
use super::journal::{update_journal_status, write_journal};
use super::model::{
    ABSENT_FINGERPRINT, BACKUP_VERSION, ImportJournal, ImportStatus, MAX_CONFIG_BYTES,
    MAX_SHORTCUTS_BYTES, OfflineImportOutcome, OfflineImportPlan, PlannedCompatibility,
    PlannedShortcut, PlannedShortcutUpdate,
};
use super::planner::{validate_planned, validate_planned_update};

pub(super) struct TargetFile {
    pub(super) path: PathBuf,
    pub(super) bytes: Option<Vec<u8>>,
    pub(super) document: VdfDocument,
}

struct ConfigBase {
    path: PathBuf,
    bytes: Vec<u8>,
    text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WriteKind {
    Shortcuts,
    Config,
}

struct PendingWrite {
    path: PathBuf,
    original: Option<Vec<u8>>,
    bytes: Vec<u8>,
    new_fingerprint: String,
    label: &'static str,
    backup_name: &'static str,
    kind: WriteKind,
}

pub fn apply_offline_import(
    home: &Path,
    selection: &SteamTargetSelection,
    plan: &OfflineImportPlan,
    confirm: bool,
    steam_running: bool,
    backup_root: &Path,
) -> Result<OfflineImportOutcome, String> {
    apply_offline_import_with_artwork(
        home,
        selection,
        plan,
        confirm,
        steam_running,
        backup_root,
        &mut HashMap::new(),
    )
}

pub fn apply_offline_import_with_artwork(
    home: &Path,
    selection: &SteamTargetSelection,
    plan: &OfflineImportPlan,
    confirm: bool,
    steam_running: bool,
    backup_root: &Path,
    artwork: &mut HashMap<String, PreparedOfflineArtwork>,
) -> Result<OfflineImportOutcome, String> {
    if !confirm {
        return Err("Offline import requires explicit confirmation.".to_owned());
    }
    ensure_steam_closed(steam_running)?;
    validate_compatibility_plan(plan)?;
    let target = read_target(home, selection)?;
    if target.path.to_string_lossy() != plan.target_path {
        return Err("The import plan targets a different Steam account.".to_owned());
    }
    if fingerprint(target.bytes.as_deref()) != plan.expected_fingerprint {
        return Err(
            "The shortcuts file changed after the plan was created. Review the import again."
                .to_owned(),
        );
    }
    let config_base = if plan.compatibility.is_empty() {
        None
    } else {
        Some(read_config_base(home, selection, plan)?)
    };
    if plan.shortcuts.is_empty() && plan.updates.is_empty() {
        return Ok(OfflineImportOutcome {
            backup_id: None,
            target_path: plan.target_path.clone(),
            added: Vec::new(),
            updated: Vec::new(),
            skipped: plan.skipped.clone(),
            warnings: plan.warnings.clone(),
            artwork: Vec::new(),
            compatibility: Vec::new(),
        });
    }

    let existing = read_shortcuts(
        &serialize_document(&target.document)
            .map_err(|error| format!("Could not inspect the current shortcuts: {error}"))?,
    )
    .map_err(|error| format!("Could not inspect the current shortcuts: {error}"))?;
    let mut document = target.document;
    let mut added = Vec::new();
    let mut updated: Vec<PlannedShortcutUpdate> = Vec::new();
    let mut warnings = plan.warnings.clone();
    let mut artwork_outcomes: Vec<OfflineArtworkOutcome> = Vec::new();
    let grid = offline_artwork::grid_directory(&target.path);

    for planned in &plan.updates {
        let new_shortcut = validate_planned_update(planned)?;
        let current = existing
            .iter()
            .find(|shortcut| shortcut.order == planned.order)
            .ok_or_else(|| {
                format!(
                    "The shortcut {:?} is no longer in the shortcuts file.",
                    planned.expected_name
                )
            })?;
        if current.app_id != Some(planned.app_id) {
            return Err("The shortcut's AppID changed before the update was applied.".to_owned());
        }
        if current.app_name != planned.expected_name {
            return Err(
                "A shortcut's display name changed before the update was applied.".to_owned(),
            );
        }
        if existing.iter().any(|shortcut| {
            shortcut.order != current.order
                && title_key(&shortcut.app_name) == title_key(&new_shortcut.name)
        }) {
            return Err(format!(
                "{} is already used by another Steam shortcut.",
                new_shortcut.name
            ));
        }
        if updated.iter().any(|value| {
            title_key(&value.name) == title_key(&new_shortcut.name)
                || executable_key(&value.stored_executable)
                    == executable_key(&new_shortcut.stored_executable)
        }) {
            return Err("The import plan contains conflicting shortcut updates.".to_owned());
        }

        let mut icon = None;
        if let Some(grid) = grid.as_deref()
            && let Some(prepared) = artwork.remove(&planned.candidate_id)
        {
            let written = offline_artwork::write(grid, planned.app_id, prepared);
            icon = written.icon_path;
            if let Some(outcome) = written.outcome {
                for failed in &outcome.failed {
                    warnings.push(format!(
                        "{} {} artwork: {}",
                        new_shortcut.name, failed.category, failed.message
                    ));
                }
                warnings.extend(outcome.warnings.iter().cloned());
                artwork_outcomes.push(outcome);
            }
        }

        update_shortcut(
            &mut document,
            &planned.order,
            planned.app_id,
            &planned.expected_name,
            &new_shortcut,
            icon.as_deref(),
        )?;
        updated.push(planned.clone());
    }

    for planned in &plan.shortcuts {
        let mut new_shortcut = validate_planned(planned)?;
        if let Some(reason) = duplicate_reason(&existing, &new_shortcut) {
            warnings.push(format!(
                "{} was not added because it is already present ({reason}).",
                new_shortcut.name
            ));
            continue;
        }
        if added.iter().any(|value: &PlannedShortcut| {
            executable_key(&value.stored_executable)
                == executable_key(&new_shortcut.stored_executable)
                || title_key(&value.name) == title_key(&new_shortcut.name)
                || value.app_id == new_shortcut.app_id
        }) || updated.iter().any(|value| {
            executable_key(&value.stored_executable)
                == executable_key(&new_shortcut.stored_executable)
                || title_key(&value.name) == title_key(&new_shortcut.name)
        }) {
            warnings.push(format!(
                "{} was not added because the plan contains a duplicate.",
                new_shortcut.name
            ));
            continue;
        }

        if let Some(grid) = grid.as_deref()
            && let Some(prepared) = artwork.remove(&planned.candidate_id)
        {
            let written = offline_artwork::write(grid, new_shortcut.app_id, prepared);
            if let Some(icon) = written.icon_path {
                new_shortcut = new_shortcut.with_icon(icon);
            }
            if let Some(outcome) = written.outcome {
                for failed in &outcome.failed {
                    warnings.push(format!(
                        "{} {} artwork: {}",
                        new_shortcut.name, failed.category, failed.message
                    ));
                }
                warnings.extend(outcome.warnings.iter().cloned());
                artwork_outcomes.push(outcome);
            }
        }

        insert_shortcut(&mut document, new_shortcut);
        added.push(planned.clone());
    }

    if added.is_empty() && updated.is_empty() {
        return Ok(OfflineImportOutcome {
            backup_id: None,
            target_path: plan.target_path.clone(),
            added,
            updated,
            skipped: plan.skipped.clone(),
            warnings,
            artwork: artwork_outcomes,
            compatibility: Vec::new(),
        });
    }

    let applied_compatibility: Vec<PlannedCompatibility> = plan
        .compatibility
        .iter()
        .filter(|mapping| {
            added
                .iter()
                .any(|shortcut| shortcut.app_id == mapping.app_id)
                || updated
                    .iter()
                    .any(|shortcut| shortcut.app_id == mapping.app_id)
        })
        .cloned()
        .collect();
    let config_write = if applied_compatibility.is_empty() {
        None
    } else {
        let base = config_base.ok_or_else(|| {
            "The import plan has compatibility mappings but no Steam config target.".to_owned()
        })?;
        let mut text = base.text;
        for mapping in &applied_compatibility {
            text = set_compat_tool(&text, mapping.app_id, &mapping.tool_name)?;
        }
        for mapping in &applied_compatibility {
            if read_compat_tool(&text, mapping.app_id)?.as_deref()
                != Some(mapping.tool_name.as_str())
            {
                return Err("Steam config.vdf did not retain the compatibility tool.".to_owned());
            }
        }
        let bytes = text.into_bytes();
        let new_fingerprint = fingerprint(Some(&bytes));
        Some(PendingWrite {
            path: base.path,
            original: Some(base.bytes),
            bytes,
            new_fingerprint,
            label: "Steam config file",
            backup_name: "config.vdf",
            kind: WriteKind::Config,
        })
    };

    let bytes = serialize_document(&document)
        .map_err(|error| format!("Could not encode the shortcuts file: {error}"))?;
    let new_fingerprint = fingerprint(Some(&bytes));
    let shortcuts_write = PendingWrite {
        path: target.path,
        original: target.bytes,
        bytes,
        new_fingerprint,
        label: "shortcuts file",
        backup_name: "shortcuts.vdf",
        kind: WriteKind::Shortcuts,
    };
    let backup = commit_files(backup_root, shortcuts_write, config_write)?;

    if let Err(error) = update_journal_status(backup_root, &backup, ImportStatus::Committed) {
        warnings.push(format!(
            "The import succeeded, but the recovery journal could not be updated: {error}"
        ));
    }
    Ok(OfflineImportOutcome {
        backup_id: Some(backup.id),
        target_path: plan.target_path.clone(),
        added,
        updated,
        skipped: plan.skipped.clone(),
        warnings,
        artwork: artwork_outcomes,
        compatibility: applied_compatibility,
    })
}

fn validate_compatibility_plan(plan: &OfflineImportPlan) -> Result<(), String> {
    let mut seen: Vec<u32> = Vec::new();
    for mapping in &plan.compatibility {
        if mapping.app_id == 0 {
            return Err("A compatibility mapping has no shortcut AppID.".to_owned());
        }
        let Some(tool_name) = validate_compatibility_tool(&mapping.tool_name)? else {
            return Err("A compatibility mapping has no selected tool.".to_owned());
        };
        if tool_name != mapping.tool_name {
            return Err("A compatibility tool identifier is not normalized.".to_owned());
        }
        if seen.contains(&mapping.app_id) {
            return Err("The import plan contains duplicate compatibility mappings.".to_owned());
        }
        seen.push(mapping.app_id);
        let in_plan = plan
            .shortcuts
            .iter()
            .any(|shortcut| shortcut.app_id == mapping.app_id)
            || plan
                .updates
                .iter()
                .any(|update| update.app_id == mapping.app_id);
        if !in_plan {
            return Err(
                "A compatibility mapping targets a shortcut that is not in the import plan."
                    .to_owned(),
            );
        }
    }
    Ok(())
}

fn read_config_base(
    home: &Path,
    selection: &SteamTargetSelection,
    plan: &OfflineImportPlan,
) -> Result<ConfigBase, String> {
    let path = config_path_for_target(home, selection)?;
    if plan.config_path.is_empty() || path.to_string_lossy() != plan.config_path {
        return Err("The import plan targets a different Steam config.".to_owned());
    }
    let bytes = match read_bounded(&path, MAX_CONFIG_BYTES) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!(
                "Steam config.vdf is missing at {}. Start Steam once to create it, then plan the import again.",
                path.display()
            ));
        }
        Err(error) => {
            return Err(format!(
                "Could not read Steam config.vdf at {}: {error}",
                path.display()
            ));
        }
    };
    if fingerprint(Some(&bytes)) != plan.expected_config_fingerprint {
        return Err(
            "Steam config.vdf changed after the plan was created. Review the import again."
                .to_owned(),
        );
    }
    let text = String::from_utf8(bytes.clone())
        .map_err(|_| format!("Steam config.vdf at {} is not valid UTF-8.", path.display()))?;
    crate::steam::text_vdf::parse_document(&text)
        .map_err(|error| format!("Steam config.vdf is corrupt: {error}"))?;
    Ok(ConfigBase { path, bytes, text })
}

/// One write, verify and failure-recovery path for an already-built plan.
fn commit_files(
    backup_root: &Path,
    shortcuts: PendingWrite,
    config: Option<PendingWrite>,
) -> Result<ImportJournal, String> {
    let backup = create_backup(backup_root, &shortcuts, config.as_ref())?;
    let mut writes = vec![&shortcuts];
    if let Some(config) = config.as_ref() {
        writes.push(config);
    }

    for write in &writes {
        if let Err(error) = replace_file(&write.path, &write.bytes, write.label) {
            return Err(fail_and_roll_back(
                backup_root,
                &backup,
                &writes,
                FailureKind::Write(&error),
            ));
        }
        let max_bytes = match write.kind {
            WriteKind::Shortcuts => MAX_SHORTCUTS_BYTES,
            WriteKind::Config => MAX_CONFIG_BYTES,
        };
        let written = match read_bounded(&write.path, max_bytes) {
            Ok(bytes) => bytes,
            Err(error) => {
                return Err(fail_and_roll_back(
                    backup_root,
                    &backup,
                    &writes,
                    FailureKind::VerificationRead(format!(
                        "Could not verify the written {}: {error}",
                        write.label
                    )),
                ));
            }
        };
        let parsed = match write.kind {
            WriteKind::Shortcuts => read_shortcuts(&written).is_ok(),
            WriteKind::Config => std::str::from_utf8(&written)
                .ok()
                .and_then(|text| crate::steam::text_vdf::parse_document(text).ok())
                .is_some(),
        };
        if !parsed || fingerprint(Some(&written)) != write.new_fingerprint {
            return Err(fail_and_roll_back(
                backup_root,
                &backup,
                &writes,
                FailureKind::Verification(write.label),
            ));
        }
    }

    Ok(backup)
}

enum FailureKind<'a> {
    Write(&'a str),
    Verification(&'static str),
    VerificationRead(String),
}

/// Roll back a partially applied import, persist the resulting journal status
/// and build the user-facing error. Both the write and verification failures
/// share this ordering and these messages.
fn fail_and_roll_back(
    backup_root: &Path,
    backup: &ImportJournal,
    writes: &[&PendingWrite],
    failure: FailureKind<'_>,
) -> String {
    let rollback = rollback_writes(writes);
    let status = if rollback.is_ok() {
        ImportStatus::Failed
    } else {
        ImportStatus::NeedsRecovery
    };
    let journal_error = update_journal_status(backup_root, backup, status).err();
    let restored = if writes.len() == 1 {
        "the original was restored"
    } else {
        "the original files were restored"
    };
    let message = match (&failure, &rollback) {
        (FailureKind::Write(error), Ok(())) => {
            format!("Offline import failed and {restored}: {error}")
        }
        (FailureKind::Write(error), Err(rollback_error)) => format!(
            "Offline import failed: {error}. Automatic rollback also failed: {rollback_error}"
        ),
        (FailureKind::Verification(label), Ok(())) => {
            format!("The written {label} failed verification and {restored}.")
        }
        (FailureKind::Verification(label), Err(error)) => {
            format!("The written {label} failed verification and rollback failed: {error}")
        }
        (FailureKind::VerificationRead(error), Ok(())) => {
            format!("{error}. The original was restored.")
        }
        (FailureKind::VerificationRead(error), Err(rollback_error)) => {
            format!("{error}. Rollback failed: {rollback_error}")
        }
    };
    match journal_error {
        Some(journal_error) => {
            format!("{message} The recovery journal could not be updated: {journal_error}")
        }
        None => message,
    }
}

pub(super) fn read_target(
    home: &Path,
    selection: &SteamTargetSelection,
) -> Result<TargetFile, String> {
    let path = shortcuts_path_for_target(home, selection)?;
    let parent = path
        .parent()
        .ok_or_else(|| "The shortcuts file has no parent directory.".to_owned())?;
    if !parent.is_dir() {
        return Err(format!(
            "The selected Steam account's config directory is missing: {}",
            parent.display()
        ));
    }
    let bytes = read_optional(&path)?;
    let document = match bytes.as_deref() {
        Some(bytes) => parse_document(bytes)
            .map_err(|error| format!("The shortcuts file is corrupt: {error}"))?,
        None => empty_document(),
    };
    Ok(TargetFile {
        path,
        bytes,
        document,
    })
}

pub(super) fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    read_optional_file(path, "shortcuts file", MAX_SHORTCUTS_BYTES)
}

pub(super) fn read_optional_file(
    path: &Path,
    label: &str,
    max_bytes: u64,
) -> Result<Option<Vec<u8>>, String> {
    match read_bounded(path, max_bytes) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "Could not read the {label} at {}: {error}",
            path.display()
        )),
    }
}

pub(super) fn ensure_steam_closed(steam_running: bool) -> Result<(), String> {
    if steam_running {
        return Err(
            "Steam is running. Close Steam before making offline changes, or use the live client."
                .to_owned(),
        );
    }
    Ok(())
}

pub(super) fn fingerprint(bytes: Option<&[u8]>) -> String {
    let Some(bytes) = bytes else {
        return ABSENT_FINGERPRINT.to_owned();
    };
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub(super) fn replace_file(path: &Path, bytes: &[u8], label: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("The {label} has no parent directory."))?;
    let permissions = fs::metadata(path)
        .ok()
        .map(|metadata| metadata.permissions());
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("steam-file");
    let temporary = parent.join(format!(".{file_name}.{}.tmp", std::process::id()));

    let result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        if let Some(permissions) = permissions {
            fs::set_permissions(&temporary, permissions)?;
        }
        fs::rename(&temporary, path)?;
        if let Ok(directory) = fs::File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(|error| format!("Could not replace the {label}: {error}"))
}

fn rollback_writes(writes: &[&PendingWrite]) -> Result<(), String> {
    let mut errors = Vec::new();
    for write in writes {
        let max_bytes = match write.kind {
            WriteKind::Shortcuts => MAX_SHORTCUTS_BYTES,
            WriteKind::Config => MAX_CONFIG_BYTES,
        };
        let current = match read_optional_file(&write.path, write.label, max_bytes) {
            Ok(current) => current,
            Err(error) => {
                errors.push(error);
                continue;
            }
        };
        let current_fingerprint = fingerprint(current.as_deref());
        let original_fingerprint = fingerprint(write.original.as_deref());
        if current_fingerprint == original_fingerprint {
            continue;
        }
        if current_fingerprint != write.new_fingerprint {
            errors.push(if write.kind == WriteKind::Shortcuts {
                "The target changed before rollback; manual recovery is required.".to_owned()
            } else {
                format!(
                    "The {} changed before rollback; manual recovery is required.",
                    write.label
                )
            });
            continue;
        }
        match write.original.as_deref() {
            Some(bytes) => {
                if let Err(error) = replace_file(&write.path, bytes, write.label) {
                    errors.push(error);
                }
            }
            None => match fs::remove_file(&write.path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    errors.push(format!("Could not remove the new {}: {error}", write.label));
                }
            },
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" "))
    }
}

fn next_backup_id(created_at_ms: u64) -> String {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    format!(
        "{created_at_ms}-{}-{}",
        std::process::id(),
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    )
}

fn create_backup(
    backup_root: &Path,
    shortcuts: &PendingWrite,
    config: Option<&PendingWrite>,
) -> Result<ImportJournal, String> {
    let created_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("Could not read the system clock: {error}"))?
        .as_millis() as u64;
    let id = next_backup_id(created_at_ms);
    let directory = backup_root.join("imports").join(&id);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Could not create the backup directory: {error}"))?;

    let backup_path = write_backup_file(&directory, shortcuts)?;
    let config_backup_path = match config {
        Some(config) => write_backup_file(&directory, config)?,
        None => None,
    };

    let journal = ImportJournal {
        version: BACKUP_VERSION,
        id,
        created_at_ms,
        target_path: shortcuts.path.to_string_lossy().into_owned(),
        original_fingerprint: fingerprint(shortcuts.original.as_deref()),
        expected_new_fingerprint: shortcuts.new_fingerprint.clone(),
        backup_path,
        config_target_path: config.map(|write| write.path.to_string_lossy().into_owned()),
        config_original_fingerprint: config.map(|write| fingerprint(write.original.as_deref())),
        config_expected_new_fingerprint: config.map(|write| write.new_fingerprint.clone()),
        config_backup_path,
        status: ImportStatus::Prepared,
    };
    write_journal(&directory, &journal)?;
    Ok(journal)
}

fn write_backup_file(directory: &Path, write: &PendingWrite) -> Result<Option<String>, String> {
    let Some(bytes) = write.original.as_deref() else {
        return Ok(None);
    };
    let path = directory.join(write.backup_name);
    let mut file = fs::File::create(&path)
        .map_err(|error| format!("Could not create the {} backup: {error}", write.label))?;
    file.write_all(bytes)
        .map_err(|error| format!("Could not write the {} backup: {error}", write.label))?;
    file.sync_all()
        .map_err(|error| format!("Could not flush the {} backup: {error}", write.label))?;
    let stored = fs::read(&path)
        .map_err(|error| format!("Could not verify the {} backup: {error}", write.label))?;
    if fingerprint(Some(&stored)) != fingerprint(Some(bytes)) {
        return Err(format!(
            "The {} backup failed its integrity check.",
            write.label
        ));
    }
    Ok(Some(path.to_string_lossy().into_owned()))
}

#[cfg(test)]
mod tests {
    use super::super::journal::read_journal;
    use super::*;
    use crate::artwork::model::ArtworkCategory;
    use crate::steam::artwork_image::PreparedImage;
    use crate::steam::offline_artwork::PreparedChoice;
    use crate::steam::offline_import::test_support::{CONFIG_FIXTURE, FIXTURE, setup};
    use crate::steam::offline_import::{
        SkipReason, list_import_backups, plan_offline_import, restore_import_backup,
    };
    use std::sync::{Arc, Barrier};
    use tempfile::TempDir;

    #[test]
    fn plans_and_applies_an_offline_import_with_a_backup() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        assert_eq!(plan.shortcuts.len(), 1);
        assert_eq!(plan.skipped.len(), 0);
        assert_ne!(plan.expected_fingerprint, ABSENT_FINGERPRINT);

        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        assert_eq!(outcome.added.len(), 1);
        assert!(outcome.backup_id.is_some());

        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let shortcuts = read_shortcuts(&fs::read(&target).expect("written")).expect("parse");
        assert_eq!(shortcuts.len(), 4);
        assert_eq!(shortcuts[3].app_name, "Offline Game");
        assert_eq!(shortcuts[3].launch_options, "-windowed");
        assert_eq!(
            shortcuts[0].fields.get_string("DeckLinkFixtureUnknown"),
            Some("preserve me")
        );

        let backups_list = list_import_backups(backups.path()).expect("list");
        assert_eq!(backups_list.backups.len(), 1);
        assert_eq!(backups_list.backups[0].status, ImportStatus::Committed);
        assert!(backups_list.unreadable.is_empty());

        restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &outcome.backup_id.expect("backup id"),
            true,
            false,
        )
        .expect("restore");
        assert_eq!(fs::read(&target).expect("restored"), FIXTURE);
    }

    #[test]
    fn applies_a_compatibility_tool_and_restores_shortcuts_and_config() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        assert!(plan.warnings.is_empty(), "no offline compatibility warning");
        assert_eq!(plan.compatibility.len(), 1);
        let app_id = plan.shortcuts[0].app_id;
        assert_eq!(plan.compatibility[0].app_id, app_id);
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");
        assert_eq!(plan.config_path, config_path.to_string_lossy());
        assert_ne!(plan.expected_config_fingerprint, ABSENT_FINGERPRINT);

        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        assert_eq!(outcome.compatibility.len(), 1);
        let text = fs::read_to_string(&config_path).expect("config text");
        assert_eq!(
            read_compat_tool(&text, app_id).expect("read mapping"),
            Some("proton_hotfix".to_owned())
        );
        assert_eq!(
            read_compat_tool(&text, 0).expect("existing mapping"),
            Some("proton_9".to_owned())
        );
        assert!(text.contains("\"DeckLinkFixtureUnknown\"\t\t\"preserve me\""));

        let summary = restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &outcome.backup_id.expect("backup id"),
            true,
            false,
        )
        .expect("restore");
        assert_eq!(summary.status, ImportStatus::Restored);
        assert!(summary.has_original);
        assert!(summary.includes_config);
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        assert_eq!(fs::read(&target).expect("shortcuts"), FIXTURE);
        assert_eq!(fs::read(&config_path).expect("config"), CONFIG_FIXTURE);
    }

    #[test]
    fn changing_only_the_compatibility_tool_updates_an_existing_shortcut() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let first =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        apply_offline_import(home.path(), &selection, &first, true, false, backups.path())
            .expect("first apply");
        let app_id = first.shortcuts[0].app_id;
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");

        let same =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("same plan");
        assert!(same.updates.is_empty());
        assert_eq!(same.skipped[0].reason, SkipReason::AlreadyInSteam);

        draft.compatibility_tool = "proton_experimental".to_owned();
        let changed =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("change plan");
        assert_eq!(changed.updates.len(), 1);
        assert_eq!(changed.compatibility.len(), 1);
        assert_eq!(changed.compatibility[0].app_id, app_id);
        apply_offline_import(
            home.path(),
            &selection,
            &changed,
            true,
            false,
            backups.path(),
        )
        .expect("change apply");
        let text = fs::read_to_string(&config_path).expect("config text");
        assert_eq!(
            read_compat_tool(&text, app_id).expect("mapping"),
            Some("proton_experimental".to_owned())
        );
        assert_eq!(
            read_compat_tool(&text, 0).expect("existing mapping"),
            Some("proton_9".to_owned())
        );
    }

    #[test]
    fn rejects_a_stale_config_plan() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");
        let mut changed = fs::read(&config_path).expect("config");
        changed.extend_from_slice(b"\n// changed\n");
        fs::write(&config_path, changed).expect("external change");

        let error =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect_err("stale config plan");
        assert!(
            error.contains("config.vdf changed after the plan"),
            "{error}"
        );
    }

    #[test]
    fn rolls_back_shortcuts_when_the_config_write_fails() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");
        let temporary = config_path
            .parent()
            .expect("config parent")
            .join(format!(".config.vdf.{}.tmp", std::process::id()));
        fs::create_dir(&temporary).expect("blocking temporary path");

        let error =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect_err("config write failure");
        assert!(
            error.contains("Offline import failed and the original files were restored"),
            "unexpected error: {error}"
        );
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        assert_eq!(fs::read(&target).expect("shortcuts"), FIXTURE);
        assert_eq!(fs::read(&config_path).expect("config"), CONFIG_FIXTURE);
    }

    #[test]
    fn writes_saved_artwork_and_the_icon_field_offline() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.candidate_id = "candidate-1".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        assert_eq!(plan.shortcuts[0].candidate_id, "candidate-1");
        let app_id = plan.shortcuts[0].app_id;

        let mut artwork = HashMap::new();
        artwork.insert(
            "candidate-1".to_owned(),
            PreparedOfflineArtwork {
                choices: vec![
                    PreparedChoice {
                        category: ArtworkCategory::Portrait,
                        image: PreparedImage {
                            bytes: b"portrait".to_vec(),
                            image_type: "png",
                        },
                    },
                    PreparedChoice {
                        category: ArtworkCategory::Icon,
                        image: PreparedImage {
                            bytes: b"icon".to_vec(),
                            image_type: "png",
                        },
                    },
                ],
                failed: Vec::new(),
                warnings: Vec::new(),
            },
        );

        let outcome = apply_offline_import_with_artwork(
            home.path(),
            &selection,
            &plan,
            true,
            false,
            backups.path(),
            &mut artwork,
        )
        .expect("apply");
        assert_eq!(outcome.artwork.len(), 1);
        assert!(outcome.artwork[0].verified);
        assert_eq!(
            outcome.artwork[0].applied,
            ["Portrait".to_owned(), "Icon".to_owned()]
        );

        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let grid = target.parent().expect("config").join("grid");
        assert!(grid.join(format!("{app_id}p.png")).is_file());
        let icon = grid.join(format!("{app_id}_icon.png"));
        assert!(icon.is_file());

        let shortcuts = read_shortcuts(&fs::read(&target).expect("written")).expect("parse");
        let added = shortcuts
            .iter()
            .find(|shortcut| shortcut.app_id == Some(app_id))
            .expect("added shortcut");
        assert_eq!(added.icon, icon.to_string_lossy());
    }

    #[test]
    fn rejects_a_stale_plan() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let mut changed = fs::read(&target).expect("original");
        changed.push(0x08);
        fs::write(&target, changed).expect("external change");

        assert!(
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect_err("stale plan")
                .contains("changed after the plan")
        );
    }

    #[test]
    fn rejects_tampered_plan_fields() {
        let (home, backups, selection, _games, draft) = setup();
        let mut plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        plan.shortcuts[0].name = "Bad\nName".to_owned();

        assert!(
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect_err("tampered plan")
                .contains("control characters")
        );
    }

    fn rollback_journal(backup_root: &Path, original: &[u8], written: &[u8]) -> ImportJournal {
        let journal = ImportJournal {
            version: BACKUP_VERSION,
            id: "1-1".to_owned(),
            created_at_ms: 1,
            target_path: "/games/shortcuts.vdf".to_owned(),
            original_fingerprint: fingerprint(Some(original)),
            expected_new_fingerprint: fingerprint(Some(written)),
            backup_path: None,
            config_target_path: None,
            config_original_fingerprint: None,
            config_expected_new_fingerprint: None,
            config_backup_path: None,
            status: ImportStatus::Prepared,
        };
        let directory = backup_root.join("imports").join(&journal.id);
        fs::create_dir_all(&directory).expect("journal directory");
        write_journal(&directory, &journal).expect("journal");
        journal
    }

    fn pending_write(path: &Path, original: Option<&[u8]>, written: &[u8]) -> PendingWrite {
        PendingWrite {
            path: path.to_path_buf(),
            original: original.map(<[u8]>::to_vec),
            bytes: written.to_vec(),
            new_fingerprint: fingerprint(Some(written)),
            label: "shortcuts file",
            backup_name: "shortcuts.vdf",
            kind: WriteKind::Shortcuts,
        }
    }

    #[test]
    fn rollback_helper_restores_the_original_and_marks_failed() {
        let backup_root = TempDir::new().expect("backups");
        let target_directory = TempDir::new().expect("target");
        let target = target_directory.path().join("shortcuts.vdf");
        let original = b"original".to_vec();
        let written = b"written".to_vec();
        fs::write(&target, &written).expect("written target");
        let journal = rollback_journal(backup_root.path(), &original, &written);
        let write = pending_write(&target, Some(&original), &written);

        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &[&write],
            FailureKind::Write("disk full"),
        );

        assert_eq!(fs::read(&target).expect("restored"), original);
        assert_eq!(
            message,
            "Offline import failed and the original was restored: disk full"
        );
        let stored = read_journal(&backup_root.path().join("imports").join(&journal.id))
            .expect("stored journal");
        assert_eq!(stored.status, ImportStatus::Failed);
    }

    #[test]
    fn rollback_helper_requires_recovery_when_the_target_changed() {
        let backup_root = TempDir::new().expect("backups");
        let target_directory = TempDir::new().expect("target");
        let target = target_directory.path().join("shortcuts.vdf");
        let original = b"original".to_vec();
        let written = b"written".to_vec();
        let unexpected = b"unexpected".to_vec();
        fs::write(&target, &unexpected).expect("changed target");
        let journal = rollback_journal(backup_root.path(), &original, &written);
        let write = pending_write(&target, Some(&original), &written);

        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &[&write],
            FailureKind::Verification("shortcuts file"),
        );

        assert_eq!(fs::read(&target).expect("unchanged"), unexpected);
        assert_eq!(
            message,
            "The written shortcuts file failed verification and rollback failed: \
             The target changed before rollback; manual recovery is required."
        );
        let stored = read_journal(&backup_root.path().join("imports").join(&journal.id))
            .expect("stored journal");
        assert_eq!(stored.status, ImportStatus::NeedsRecovery);
    }

    /// Occupies the exact temporary path `replace_target` uses so the restore
    /// write fails while the target still matches the intended new bytes.
    fn block_replace_target(target: &Path) {
        let parent = target.parent().expect("target parent");
        let temporary = parent.join(format!(".shortcuts.vdf.{}.tmp", std::process::id()));
        fs::create_dir(&temporary).expect("blocking temporary path");
    }

    #[test]
    fn rollback_helper_marks_needs_recovery_when_the_original_cannot_be_restored() {
        let backup_root = TempDir::new().expect("backups");
        let target_directory = TempDir::new().expect("target");
        let target = target_directory.path().join("shortcuts.vdf");
        let original = b"original".to_vec();
        let written = b"written".to_vec();
        fs::write(&target, &written).expect("written target");
        let journal = rollback_journal(backup_root.path(), &original, &written);
        let write = pending_write(&target, Some(&original), &written);
        block_replace_target(&target);

        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &[&write],
            FailureKind::Write("disk full"),
        );

        assert_eq!(fs::read(&target).expect("still written"), written);
        assert!(
            message.contains("Automatic rollback also failed"),
            "unexpected message: {message}"
        );
        let stored = read_journal(&backup_root.path().join("imports").join(&journal.id))
            .expect("stored journal");
        assert_eq!(stored.status, ImportStatus::NeedsRecovery);
    }

    #[test]
    fn rollback_reports_an_unwritable_journal_even_when_the_original_was_restored() {
        let backup_root = TempDir::new().expect("backups");
        let target_directory = TempDir::new().expect("target");
        let target = target_directory.path().join("shortcuts.vdf");
        let original = b"original".to_vec();
        let written = b"written".to_vec();
        fs::write(&target, &written).expect("written target");
        let journal = rollback_journal(backup_root.path(), &original, &written);

        // A directory at journal.json makes the atomic rename fail, so the
        // rollback status cannot be persisted even though the target was restored.
        let journal_directory = backup_root.path().join("imports").join(&journal.id);
        let journal_path = journal_directory.join("journal.json");
        fs::remove_file(&journal_path).expect("remove journal");
        fs::create_dir(&journal_path).expect("block journal path");

        let write = pending_write(&target, Some(&original), &written);
        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &[&write],
            FailureKind::Write("disk full"),
        );

        assert_eq!(fs::read(&target).expect("restored"), original);
        assert!(
            message.starts_with("Offline import failed and the original was restored: disk full"),
            "unexpected message: {message}"
        );
        assert!(
            message.contains("The recovery journal could not be updated"),
            "unexpected message: {message}"
        );
        assert!(journal_path.is_dir(), "the journal path must stay occupied");
    }

    #[test]
    fn concurrent_reapply_is_rejected_without_corrupting_the_target() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let committed = fs::read(&target).expect("committed bytes");
        let workers = 4;
        let barrier = Arc::new(Barrier::new(workers));
        let mut handles = Vec::new();
        for _ in 0..workers {
            let home = home.path().to_path_buf();
            let backups = backups.path().to_path_buf();
            let selection = selection.clone();
            let plan = plan.clone();
            let barrier = Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                barrier.wait();
                apply_offline_import(&home, &selection, &plan, true, false, &backups)
            }));
        }

        for handle in handles {
            let error = handle
                .join()
                .expect("worker")
                .expect_err("stale concurrent apply");
            assert!(
                error.contains("changed after the plan"),
                "unexpected error: {error}"
            );
        }

        assert_eq!(fs::read(&target).expect("unchanged"), committed);
        let shortcuts = read_shortcuts(&committed).expect("target still parses");
        assert_eq!(shortcuts.len(), 4);
        let listing = list_import_backups(backups.path()).expect("list");
        assert_eq!(listing.backups.len(), 1);
        assert_eq!(listing.backups[0].id, outcome.backup_id.expect("backup id"));
    }
    #[test]
    fn backup_ids_stay_unique_within_the_same_millisecond() {
        let first = next_backup_id(1_700_000_000_000);
        let second = next_backup_id(1_700_000_000_000);
        assert_ne!(first, second);
        assert!(first.starts_with("1700000000000-"));
    }
}
