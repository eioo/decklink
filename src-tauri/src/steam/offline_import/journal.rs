//! Recovery journal persistence, backup listing and restore.

use std::fs;
use std::path::Path;

use crate::steam::targets::{SteamTargetSelection, shortcuts_path_for_target};
use crate::storage::atomic::write_atomic;

use super::model::{
    BACKUP_VERSION, ImportBackupList, ImportBackupSummary, ImportJournal, ImportStatus,
    UnreadableImportBackup,
};
use super::transaction::{ensure_steam_closed, fingerprint, read_optional, replace_target};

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
                has_original: journal.backup_path.is_some(),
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

    let current = read_optional(&target_path)?;
    let current_fingerprint = fingerprint(current.as_deref());
    if current_fingerprint == journal.original_fingerprint {
        journal.status = ImportStatus::Restored;
        write_journal(&directory, &journal)?;
        return Ok(summary(&journal));
    }
    if current_fingerprint != journal.expected_new_fingerprint {
        return Err(
            "The shortcuts file changed after this import. Refusing to overwrite newer data."
                .to_owned(),
        );
    }

    match &journal.backup_path {
        Some(path) => {
            let backup_path = Path::new(path);
            if !backup_path.starts_with(&directory) {
                return Err("The import journal points outside its backup directory.".to_owned());
            }
            let bytes = fs::read(backup_path)
                .map_err(|error| format!("Could not read the backup file: {error}"))?;
            if fingerprint(Some(&bytes)) != journal.original_fingerprint {
                return Err("The backup file failed its integrity check.".to_owned());
            }
            replace_target(&target_path, &bytes)?;
        }
        None => {
            fs::remove_file(&target_path)
                .map_err(|error| format!("Could not remove the imported file: {error}"))?;
        }
    }
    journal.status = ImportStatus::Restored;
    write_journal(&directory, &journal)?;
    Ok(summary(&journal))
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
        has_original: journal.backup_path.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steam::offline_import::test_support::setup;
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
