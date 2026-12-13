//! Transaction writer for validated offline imports.
//!
//! A plan records the original file fingerprint. Applying the plan re-reads the
//! file, rejects a stale plan, backs up the original, journals the transaction,
//! writes a temporary file and atomically renames it.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::steam::binary_vdf::{VdfDocument, parse_document, serialize_document};
use crate::steam::files::read_bounded;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::offline_artwork::{self, OfflineArtworkOutcome, PreparedOfflineArtwork};
use crate::steam::shortcut_document::{empty_document, insert_shortcut, update_shortcut};
use crate::steam::shortcuts::read_shortcuts;
use crate::steam::targets::{SteamTargetSelection, shortcuts_path_for_target};

use super::duplicate_reason;
use super::journal::{update_journal_status, write_journal};
use super::model::{
    ABSENT_FINGERPRINT, BACKUP_VERSION, ImportJournal, ImportStatus, MAX_SHORTCUTS_BYTES,
    OfflineImportOutcome, OfflineImportPlan, PlannedShortcut, PlannedShortcutUpdate,
};
use super::planner::{validate_planned, validate_planned_update};

pub(super) struct TargetFile {
    pub(super) path: PathBuf,
    pub(super) bytes: Option<Vec<u8>>,
    pub(super) document: VdfDocument,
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
    if plan.shortcuts.is_empty() && plan.updates.is_empty() {
        return Ok(OfflineImportOutcome {
            backup_id: None,
            target_path: plan.target_path.clone(),
            added: Vec::new(),
            updated: Vec::new(),
            skipped: plan.skipped.clone(),
            warnings: plan.warnings.clone(),
            artwork: Vec::new(),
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
        });
    }

    let bytes = serialize_document(&document)
        .map_err(|error| format!("Could not encode the shortcuts file: {error}"))?;
    let new_fingerprint = fingerprint(Some(&bytes));
    let backup = commit(
        &target.path,
        target.bytes.as_deref(),
        &bytes,
        &new_fingerprint,
        backup_root,
    )?;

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
    })
}

/// One write, verify and failure-recovery path for an already-built plan.
fn commit(
    target_path: &Path,
    original: Option<&[u8]>,
    bytes: &[u8],
    new_fingerprint: &str,
    backup_root: &Path,
) -> Result<ImportJournal, String> {
    let backup = create_backup(backup_root, target_path, original, new_fingerprint)?;

    if let Err(error) = replace_target(target_path, bytes) {
        return Err(fail_and_roll_back(
            backup_root,
            &backup,
            target_path,
            new_fingerprint,
            original,
            FailureKind::Write(&error),
        ));
    }

    let written = match read_bounded(target_path, MAX_SHORTCUTS_BYTES) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(fail_and_roll_back(
                backup_root,
                &backup,
                target_path,
                new_fingerprint,
                original,
                FailureKind::VerificationRead(format!(
                    "Could not verify the written shortcuts file: {error}"
                )),
            ));
        }
    };
    let verified =
        read_shortcuts(&written).is_ok() && fingerprint(Some(&written)) == new_fingerprint;
    if !verified {
        return Err(fail_and_roll_back(
            backup_root,
            &backup,
            target_path,
            new_fingerprint,
            original,
            FailureKind::Verification,
        ));
    }

    Ok(backup)
}

enum FailureKind<'a> {
    Write(&'a str),
    Verification,
    VerificationRead(String),
}

/// Roll back a partially applied import, persist the resulting journal status
/// and build the user-facing error. Both the write and verification failures
/// share this ordering and these messages.
fn fail_and_roll_back(
    backup_root: &Path,
    backup: &ImportJournal,
    target_path: &Path,
    expected_new_fingerprint: &str,
    original: Option<&[u8]>,
    failure: FailureKind<'_>,
) -> String {
    let rollback = rollback_if_matching(target_path, expected_new_fingerprint, original);
    let status = if rollback.is_ok() {
        ImportStatus::Failed
    } else {
        ImportStatus::NeedsRecovery
    };
    let journal_error = update_journal_status(backup_root, backup, status).err();
    let message = match (&failure, &rollback) {
        (FailureKind::Write(error), Ok(())) => {
            format!("Offline import failed and the original was restored: {error}")
        }
        (FailureKind::Write(error), Err(rollback_error)) => format!(
            "Offline import failed: {error}. Automatic rollback also failed: {rollback_error}"
        ),
        (FailureKind::Verification, Ok(())) => {
            "The written shortcuts file failed verification and the original was restored."
                .to_owned()
        }
        (FailureKind::Verification, Err(error)) => {
            format!("The written shortcuts file failed verification and rollback failed: {error}")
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
    match read_bounded(path, MAX_SHORTCUTS_BYTES) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "Could not read the shortcuts file at {}: {error}",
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

pub(super) fn replace_target(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "The shortcuts file has no parent directory.".to_owned())?;
    let permissions = fs::metadata(path)
        .ok()
        .map(|metadata| metadata.permissions());
    let temporary = parent.join(format!(".shortcuts.vdf.{}.tmp", std::process::id()));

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
    result.map_err(|error| format!("Could not replace the shortcuts file: {error}"))
}

fn rollback_if_matching(
    target_path: &Path,
    expected_new_fingerprint: &str,
    original: Option<&[u8]>,
) -> Result<(), String> {
    let current = read_optional(target_path)?;
    if fingerprint(current.as_deref()) != expected_new_fingerprint {
        return Err("The target changed before rollback; manual recovery is required.".to_owned());
    }
    match original {
        Some(bytes) => replace_target(target_path, bytes),
        None => fs::remove_file(target_path)
            .map_err(|error| format!("Could not remove the new shortcuts file: {error}")),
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
    target_path: &Path,
    original: Option<&[u8]>,
    expected_new_fingerprint: &str,
) -> Result<ImportJournal, String> {
    let created_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("Could not read the system clock: {error}"))?
        .as_millis() as u64;
    let id = next_backup_id(created_at_ms);
    let directory = backup_root.join("imports").join(&id);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Could not create the backup directory: {error}"))?;

    let backup_path = match original {
        Some(bytes) => {
            let path = directory.join("shortcuts.vdf");
            let mut file = fs::File::create(&path)
                .map_err(|error| format!("Could not create the shortcuts backup: {error}"))?;
            file.write_all(bytes)
                .map_err(|error| format!("Could not write the shortcuts backup: {error}"))?;
            file.sync_all()
                .map_err(|error| format!("Could not flush the shortcuts backup: {error}"))?;
            if fingerprint(Some(&fs::read(&path).map_err(|error| {
                format!("Could not verify the shortcuts backup: {error}")
            })?))
                != fingerprint(Some(bytes))
            {
                return Err("The shortcuts backup failed its integrity check.".to_owned());
            }
            Some(path.to_string_lossy().into_owned())
        }
        None => None,
    };

    let journal = ImportJournal {
        version: BACKUP_VERSION,
        id,
        created_at_ms,
        target_path: target_path.to_string_lossy().into_owned(),
        original_fingerprint: fingerprint(original),
        expected_new_fingerprint: expected_new_fingerprint.to_owned(),
        backup_path,
        status: ImportStatus::Prepared,
    };
    write_journal(&directory, &journal)?;
    Ok(journal)
}

#[cfg(test)]
mod tests {
    use super::super::journal::read_journal;
    use super::*;
    use crate::artwork::model::ArtworkCategory;
    use crate::steam::artwork_image::PreparedImage;
    use crate::steam::offline_artwork::PreparedChoice;
    use crate::steam::offline_import::test_support::{FIXTURE, setup};
    use crate::steam::offline_import::{
        list_import_backups, plan_offline_import, restore_import_backup,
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
            status: ImportStatus::Prepared,
        };
        let directory = backup_root.join("imports").join(&journal.id);
        fs::create_dir_all(&directory).expect("journal directory");
        write_journal(&directory, &journal).expect("journal");
        journal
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

        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &target,
            &journal.expected_new_fingerprint,
            Some(&original),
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

        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &target,
            &journal.expected_new_fingerprint,
            Some(&original),
            FailureKind::Verification,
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
        block_replace_target(&target);

        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &target,
            &journal.expected_new_fingerprint,
            Some(&original),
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

        let message = fail_and_roll_back(
            backup_root.path(),
            &journal,
            &target,
            &journal.expected_new_fingerprint,
            Some(&original),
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
