//! Recovery journal persistence, backup listing and restore.

use std::fs;
use std::path::Path;

use crate::steam::targets::{
    SteamTargetSelection, config_path_for_target, shortcuts_path_for_target,
};
use crate::storage::atomic::write_atomic;

use super::model::{
    ABSENT_FINGERPRINT, BACKUP_VERSION, ImportBackupList, ImportBackupSummary, ImportJournal,
    ImportStatus, MAX_CONFIG_BYTES, MAX_SHORTCUTS_BYTES, UnreadableImportBackup,
};
use super::transaction::{ensure_steam_closed, fingerprint, read_optional_file, replace_file};

pub fn list_import_backups(backup_root: &Path) -> Result<ImportBackupList, String> {
    let directory = backup_root.join("imports");
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ImportBackupList {
                backups: Vec::new(),
                unreadable: Vec::new(),
            });
        }
        Err(error) => return Err(format!("Could not read import backups: {error}")),
    };
    let mut backups = Vec::new();
    let mut unreadable = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not read an import backup: {error}"))?;
        let id = entry.file_name().to_string_lossy().into_owned();
        match read_journal(&entry.path()) {
            Ok(journal) => backups.push(ImportBackupSummary {
                id: journal.id,
                created_at_ms: journal.created_at_ms,
                target_path: journal.target_path,
                status: journal.status,
                has_original: journal.backup_path.is_some() || journal.config_backup_path.is_some(),
                includes_config: journal.config_target_path.is_some(),
            }),
            Err(error) => unreadable.push(UnreadableImportBackup { id, error }),
        }
    }
    backups.sort_by_key(|backup| std::cmp::Reverse(backup.created_at_ms));
    unreadable.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(ImportBackupList {
        backups,
        unreadable,
    })
}

pub fn restore_import_backup(
    home: &Path,
    selection: &SteamTargetSelection,
    backup_root: &Path,
    backup_id: &str,
    confirm: bool,
    steam_running: bool,
) -> Result<ImportBackupSummary, String> {
    if !confirm {
        return Err("Restoring a backup requires explicit confirmation.".to_owned());
    }
    ensure_steam_closed(steam_running)?;
    validate_backup_id(backup_id)?;
    let directory = backup_root.join("imports").join(backup_id);
    let mut journal = read_journal(&directory)?;
    if journal.id != backup_id {
        return Err("The import journal does not match its backup directory.".to_owned());
    }
    let target_path = shortcuts_path_for_target(home, selection)?;
    if target_path.to_string_lossy() != journal.target_path {
        return Err("The backup belongs to a different Steam account.".to_owned());
    }

    let mut files = vec![RestoreFile {
        path: target_path,
        label: "shortcuts file",
        max_bytes: MAX_SHORTCUTS_BYTES,
        original_fingerprint: journal.original_fingerprint.clone(),
        expected_new_fingerprint: journal.expected_new_fingerprint.clone(),
        backup_path: journal.backup_path.clone(),
    }];
    if let Some(config_target) = &journal.config_target_path {
        let config_path = config_path_for_target(home, selection)?;
        if config_path.to_string_lossy() != *config_target {
            return Err("The backup belongs to a different Steam installation.".to_owned());
        }
        let original_fingerprint =
            journal.config_original_fingerprint.clone().ok_or_else(|| {
                "The import journal is missing the compatibility mapping fingerprint.".to_owned()
            })?;
        let expected_new_fingerprint =
            journal
                .config_expected_new_fingerprint
                .clone()
                .ok_or_else(|| {
                    "The import journal is missing the written compatibility mapping fingerprint."
                        .to_owned()
                })?;
        files.push(RestoreFile {
            path: config_path,
            label: "Steam config file",
            max_bytes: MAX_CONFIG_BYTES,
            original_fingerprint,
            expected_new_fingerprint,
            backup_path: journal.config_backup_path.clone(),
        });
    }

    let mut all_original = true;
    let mut pending = Vec::new();
    for file in &files {
        let current = read_optional_file(&file.path, file.label, file.max_bytes)?;
        let current_fingerprint = fingerprint(current.as_deref());
        if current_fingerprint == file.original_fingerprint {
            continue;
        }
        if current_fingerprint != file.expected_new_fingerprint {
            return Err(if files.len() > 1 {
                "The Steam files changed after this import. Refusing to overwrite newer data."
                    .to_owned()
            } else {
                "The shortcuts file changed after this import. Refusing to overwrite newer data."
                    .to_owned()
            });
        }
        all_original = false;
        pending.push(file);
    }
    if all_original {
        journal.status = ImportStatus::Restored;
        write_journal(&directory, &journal)?;
        return Ok(summary(&journal));
    }

    // Read and verify every backup before writing anything, so a damaged or
    // missing config backup cannot leave the shortcuts file partially restored.
    let mut prepared = Vec::new();
    for file in pending {
        let bytes = match &file.backup_path {
            Some(path) => {
                let backup_path = Path::new(path);
                if !backup_path.starts_with(&directory) {
                    return Err(
                        "The import journal points outside its backup directory.".to_owned()
                    );
                }
                let bytes = fs::read(backup_path)
                    .map_err(|error| format!("Could not read the backup file: {error}"))?;
                if fingerprint(Some(&bytes)) != file.original_fingerprint {
                    return Err("The backup file failed its integrity check.".to_owned());
                }
                Some(bytes)
            }
            None if file.original_fingerprint == ABSENT_FINGERPRINT => None,
            None => {
                return Err("The import journal is missing its original backup file.".to_owned());
            }
        };
        prepared.push((file, bytes));
    }

    for (file, bytes) in prepared {
        match bytes {
            Some(bytes) => replace_file(&file.path, &bytes, file.label)?,
            None => match fs::remove_file(&file.path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!(
                        "Could not remove the imported {}: {error}",
                        file.label
                    ));
                }
            },
        }
    }
    journal.status = ImportStatus::Restored;
    write_journal(&directory, &journal)?;
    Ok(summary(&journal))
}

struct RestoreFile {
    path: std::path::PathBuf,
    label: &'static str,
    max_bytes: u64,
    original_fingerprint: String,
    expected_new_fingerprint: String,
    backup_path: Option<String>,
}

pub(super) fn update_journal_status(
    backup_root: &Path,
    journal: &ImportJournal,
    status: ImportStatus,
) -> Result<(), String> {
    let directory = backup_root.join("imports").join(&journal.id);
    let mut updated = journal.clone();
    updated.status = status;
    write_journal(&directory, &updated)
}

pub(super) fn read_journal(directory: &Path) -> Result<ImportJournal, String> {
    let path = directory.join("journal.json");
    let bytes = fs::read(&path).map_err(|error| {
        format!(
            "Could not read the import journal at {}: {error}",
            path.display()
        )
    })?;
    let journal: ImportJournal = serde_json::from_slice(&bytes)
        .map_err(|_| "The import journal is malformed.".to_owned())?;
    if journal.version != BACKUP_VERSION {
        return Err("The import journal uses an unsupported version.".to_owned());
    }
    Ok(journal)
}

pub(super) fn write_journal(directory: &Path, journal: &ImportJournal) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(journal)
        .map_err(|_| "Could not encode the import journal.".to_owned())?;
    write_atomic(&directory.join("journal.json"), &bytes)
        .map_err(|error| format!("Could not save the import journal: {error}"))
}

fn validate_backup_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || id.len() > 128
        || !id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return Err("The import backup identifier is invalid.".to_owned());
    }
    Ok(())
}

fn summary(journal: &ImportJournal) -> ImportBackupSummary {
    ImportBackupSummary {
        id: journal.id.clone(),
        created_at_ms: journal.created_at_ms,
        target_path: journal.target_path.clone(),
        status: journal.status,
        has_original: journal.backup_path.is_some() || journal.config_backup_path.is_some(),
        includes_config: journal.config_target_path.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steam::offline_import::test_support::{CONFIG_FIXTURE, FIXTURE, setup};
    use crate::steam::offline_import::{apply_offline_import, plan_offline_import};

    #[test]
    fn creates_and_removes_a_missing_shortcuts_file() {
        let (home, backups, selection, _games, draft) = setup();
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        fs::remove_file(&target).expect("remove fixture");

        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        assert_eq!(
            plan.expected_fingerprint,
            super::super::model::ABSENT_FINGERPRINT
        );
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        assert!(target.is_file());

        restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &outcome.backup_id.expect("backup id"),
            true,
            false,
        )
        .expect("restore absent");
        assert!(!target.exists());
    }

    #[test]
    fn lists_damaged_journals_alongside_restorable_backups() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let backup_id = outcome.backup_id.expect("backup id");

        let damaged = backups.path().join("imports").join("damaged-1");
        fs::create_dir_all(&damaged).expect("damaged directory");
        fs::write(damaged.join("journal.json"), b"{\"version\": 1").expect("damaged journal");

        let listing = list_import_backups(backups.path()).expect("list");
        assert_eq!(listing.backups.len(), 1);
        assert_eq!(listing.backups[0].id, backup_id);
        assert_eq!(listing.backups[0].status, ImportStatus::Committed);
        assert_eq!(listing.unreadable.len(), 1);
        assert_eq!(listing.unreadable[0].id, "damaged-1");
        assert!(
            listing.unreadable[0].error.contains("malformed"),
            "unexpected error: {}",
            listing.unreadable[0].error
        );

        restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &backup_id,
            true,
            false,
        )
        .expect("restore the readable backup");
    }

    #[test]
    fn refuses_to_restore_over_newer_external_data() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let mut changed = fs::read(&target).expect("imported");
        changed.push(0x08);
        fs::write(&target, changed).expect("external change");

        assert!(
            restore_import_backup(
                home.path(),
                &selection,
                backups.path(),
                &outcome.backup_id.expect("backup id"),
                true,
                false,
            )
            .expect_err("newer data")
            .contains("newer data")
        );
    }

    #[test]
    fn refuses_to_restore_compatibility_backups_over_newer_config_data() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");
        let mut changed = fs::read(&config_path).expect("config");
        changed.extend_from_slice(b"\n// newer data\n");
        fs::write(&config_path, changed).expect("external change");

        let error = restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &outcome.backup_id.expect("backup id"),
            true,
            false,
        )
        .expect_err("newer config data");

        assert!(error.contains("newer data"), "unexpected error: {error}");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        assert_ne!(fs::read(&target).expect("shortcuts"), FIXTURE);
        assert_ne!(fs::read(&config_path).expect("config"), CONFIG_FIXTURE);
    }

    #[test]
    fn restore_completes_a_partially_restored_transaction() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");
        fs::write(&target, FIXTURE).expect("simulate partial restore");

        let summary = restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &outcome.backup_id.expect("backup id"),
            true,
            false,
        )
        .expect("complete restore");

        assert_eq!(summary.status, ImportStatus::Restored);
        assert_eq!(fs::read(&target).expect("shortcuts"), FIXTURE);
        assert_eq!(fs::read(&config_path).expect("config"), CONFIG_FIXTURE);
    }

    #[test]
    fn missing_config_backup_leaves_both_imported_files_untouched() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let backup_id = outcome.backup_id.expect("backup id");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");
        let imported_shortcuts = fs::read(&target).expect("imported shortcuts");
        let imported_config = fs::read(&config_path).expect("imported config");
        fs::remove_file(
            backups
                .path()
                .join("imports")
                .join(&backup_id)
                .join("config.vdf"),
        )
        .expect("remove config backup");

        let error = restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &backup_id,
            true,
            false,
        )
        .expect_err("missing config backup");

        assert!(
            error.contains("Could not read the backup file"),
            "unexpected error: {error}"
        );
        assert_eq!(fs::read(&target).expect("shortcuts"), imported_shortcuts);
        assert_eq!(fs::read(&config_path).expect("config"), imported_config);
    }

    #[test]
    fn restore_fails_when_the_backup_file_is_missing() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let backup_id = outcome.backup_id.expect("backup id");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let imported = fs::read(&target).expect("imported bytes");
        fs::remove_file(
            backups
                .path()
                .join("imports")
                .join(&backup_id)
                .join("shortcuts.vdf"),
        )
        .expect("remove backup file");

        let error = restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &backup_id,
            true,
            false,
        )
        .expect_err("missing backup file");

        assert!(
            error.contains("Could not read the backup file"),
            "unexpected error: {error}"
        );
        assert_eq!(
            fs::read(&target).expect("untouched target"),
            imported,
            "a missing backup must not overwrite the imported file"
        );
    }

    #[test]
    fn restore_rejects_a_changed_backup_file() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("apply");
        let backup_id = outcome.backup_id.expect("backup id");
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        let imported = fs::read(&target).expect("imported bytes");
        fs::write(
            backups
                .path()
                .join("imports")
                .join(&backup_id)
                .join("shortcuts.vdf"),
            b"tampered backup",
        )
        .expect("tamper backup file");

        let error = restore_import_backup(
            home.path(),
            &selection,
            backups.path(),
            &backup_id,
            true,
            false,
        )
        .expect_err("changed backup file");

        assert!(
            error.contains("failed its integrity check"),
            "unexpected error: {error}"
        );
        assert_eq!(
            fs::read(&target).expect("untouched target"),
            imported,
            "a changed backup must not overwrite the imported file"
        );
    }
}
