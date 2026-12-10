//! Validated offline import into one account's `shortcuts.vdf`.
//!
//! Offline writes are allowed only while Steam is closed. A plan records the
//! original file fingerprint. Applying the plan re-reads the file, rejects a
//! stale plan, backs up the original, journals the transaction, writes a
//! temporary file and atomically renames it.

use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::discovery::manual::{
    inspect_manual_executable, validate_launch_options, validate_title, validate_working_directory,
};
use crate::steam::binary_vdf::{VdfDocument, parse_document, serialize_document};
use crate::steam::files::read_bounded;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::shortcut_document::{NewShortcut, empty_document, insert_shortcut};
use crate::steam::shortcuts::{Shortcut, read_shortcuts};
use crate::steam::targets::{SteamTargetSelection, shortcuts_path_for_target};
use crate::storage::atomic::write_atomic;

const MAX_SHORTCUTS_BYTES: u64 = 16_777_216;
const ABSENT_FINGERPRINT: &str = "absent";
const BACKUP_VERSION: u32 = 1;

/// Why a planned shortcut was not written. Serialized as the snake_case
/// strings the webview already consumes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    AlreadyInSteam,
    NameConflict,
    AppIdCollision,
    DuplicateInPlan,
}

impl fmt::Display for SkipReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::AlreadyInSteam => "already_in_steam",
            Self::NameConflict => "name_conflict",
            Self::AppIdCollision => "app_id_collision",
            Self::DuplicateInPlan => "duplicate_in_plan",
        })
    }
}

/// Lifecycle state of one offline import transaction, also persisted in its
/// recovery journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportStatus {
    Prepared,
    Committed,
    Failed,
    NeedsRecovery,
    Restored,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineShortcutDraft {
    pub name: String,
    pub executable: String,
    #[serde(default)]
    pub start_dir: String,
    #[serde(default)]
    pub launch_options: String,
    #[serde(default)]
    pub compatibility_tool: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedShortcut {
    pub name: String,
    pub executable: String,
    pub start_dir: String,
    pub launch_options: String,
    pub stored_executable: String,
    pub app_id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedShortcut {
    pub name: String,
    pub executable: String,
    pub reason: SkipReason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportPlan {
    pub target_path: String,
    pub expected_fingerprint: String,
    pub shortcuts: Vec<PlannedShortcut>,
    pub skipped: Vec<SkippedShortcut>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportOutcome {
    pub backup_id: Option<String>,
    pub target_path: String,
    pub added: Vec<PlannedShortcut>,
    pub skipped: Vec<SkippedShortcut>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportBackupSummary {
    pub id: String,
    pub created_at_ms: u64,
    pub target_path: String,
    pub status: ImportStatus,
    pub has_original: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportJournal {
    version: u32,
    id: String,
    created_at_ms: u64,
    target_path: String,
    original_fingerprint: String,
    expected_new_fingerprint: String,
    backup_path: Option<String>,
    status: ImportStatus,
}

struct TargetFile {
    path: PathBuf,
    bytes: Option<Vec<u8>>,
    document: VdfDocument,
}

pub fn plan_offline_import(
    home: &Path,
    selection: &SteamTargetSelection,
    drafts: &[OfflineShortcutDraft],
    steam_running: bool,
) -> Result<OfflineImportPlan, String> {
    ensure_steam_closed(steam_running)?;
    let target = read_target(home, selection)?;
    let existing = read_shortcuts(
        &serialize_document(&target.document)
            .map_err(|error| format!("Could not inspect the current shortcuts: {error}"))?,
    )
    .map_err(|error| format!("Could not inspect the current shortcuts: {error}"))?;
    let expected_fingerprint = fingerprint(target.bytes.as_deref());
    let mut planned = Vec::new();
    let mut skipped = Vec::new();
    let mut warnings = Vec::new();

    for draft in drafts {
        let new_shortcut = validate_draft(draft, &mut warnings)?;
        if let Some(reason) = duplicate_reason(&existing, &new_shortcut) {
            skipped.push(SkippedShortcut {
                name: new_shortcut.name,
                executable: new_shortcut.executable,
                reason,
            });
            continue;
        }
        if planned.iter().any(|value: &PlannedShortcut| {
            executable_key(&value.stored_executable)
                == executable_key(&new_shortcut.stored_executable)
                || title_key(&value.name) == title_key(&new_shortcut.name)
                || value.app_id == new_shortcut.app_id
        }) {
            skipped.push(SkippedShortcut {
                name: new_shortcut.name,
                executable: new_shortcut.executable,
                reason: SkipReason::DuplicateInPlan,
            });
            continue;
        }
        planned.push(PlannedShortcut {
            name: new_shortcut.name,
            executable: new_shortcut.executable,
            start_dir: new_shortcut.start_dir,
            launch_options: new_shortcut.launch_options,
            stored_executable: new_shortcut.stored_executable,
            app_id: new_shortcut.app_id,
        });
    }

    Ok(OfflineImportPlan {
        target_path: target.path.to_string_lossy().into_owned(),
        expected_fingerprint,
        shortcuts: planned,
        skipped,
        warnings,
    })
}

pub fn apply_offline_import(
    home: &Path,
    selection: &SteamTargetSelection,
    plan: &OfflineImportPlan,
    confirm: bool,
    steam_running: bool,
    backup_root: &Path,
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
    if plan.shortcuts.is_empty() {
        return Ok(OfflineImportOutcome {
            backup_id: None,
            target_path: plan.target_path.clone(),
            added: Vec::new(),
            skipped: plan.skipped.clone(),
            warnings: plan.warnings.clone(),
        });
    }

    let existing = read_shortcuts(
        &serialize_document(&target.document)
            .map_err(|error| format!("Could not inspect the current shortcuts: {error}"))?,
    )
    .map_err(|error| format!("Could not inspect the current shortcuts: {error}"))?;
    let mut document = target.document;
    let mut added = Vec::new();
    let mut warnings = plan.warnings.clone();
    for planned in &plan.shortcuts {
        let new_shortcut = validate_planned(planned)?;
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
        }) {
            warnings.push(format!(
                "{} was not added because the plan contains a duplicate.",
                new_shortcut.name
            ));
            continue;
        }
        insert_shortcut(&mut document, new_shortcut.clone());
        added.push(planned.clone());
    }

    if added.is_empty() {
        return Ok(OfflineImportOutcome {
            backup_id: None,
            target_path: plan.target_path.clone(),
            added,
            skipped: plan.skipped.clone(),
            warnings,
        });
    }

    let bytes = serialize_document(&document)
        .map_err(|error| format!("Could not encode the shortcuts file: {error}"))?;
    let new_fingerprint = fingerprint(Some(&bytes));
    let backup = create_backup(
        backup_root,
        &target.path,
        target.bytes.as_deref(),
        &new_fingerprint,
    )?;

    let write_result = replace_target(&target.path, &bytes);
    if let Err(error) = write_result {
        let rollback =
            rollback_if_matching(&target.path, &new_fingerprint, target.bytes.as_deref());
        let status = if rollback.is_ok() {
            ImportStatus::Failed
        } else {
            ImportStatus::NeedsRecovery
        };
        let journal_error = update_journal_status(backup_root, &backup, status).err();
        let message = match rollback {
            Ok(()) => format!("Offline import failed and the original was restored: {error}"),
            Err(rollback_error) => format!(
                "Offline import failed: {error}. Automatic rollback also failed: {rollback_error}"
            ),
        };
        return Err(match journal_error {
            Some(journal_error) => {
                format!("{message} The recovery journal could not be updated: {journal_error}")
            }
            None => message,
        });
    }

    let written = read_bounded(&target.path, MAX_SHORTCUTS_BYTES)
        .map_err(|error| format!("Could not verify the written shortcuts file: {error}"))?;
    let verified =
        read_shortcuts(&written).is_ok() && fingerprint(Some(&written)) == new_fingerprint;
    if !verified {
        let rollback =
            rollback_if_matching(&target.path, &new_fingerprint, target.bytes.as_deref());
        let status = if rollback.is_ok() {
            ImportStatus::Failed
        } else {
            ImportStatus::NeedsRecovery
        };
        let journal_error = update_journal_status(backup_root, &backup, status).err();
        let message = match rollback {
            Ok(()) => {
                "The written shortcuts file failed verification and the original was restored."
                    .to_owned()
            }
            Err(error) => format!(
                "The written shortcuts file failed verification and rollback failed: {error}"
            ),
        };
        return Err(match journal_error {
            Some(journal_error) => {
                format!("{message} The recovery journal could not be updated: {journal_error}")
            }
            None => message,
        });
    }

    if let Err(error) = update_journal_status(backup_root, &backup, ImportStatus::Committed) {
        warnings.push(format!(
            "The import succeeded, but the recovery journal could not be updated: {error}"
        ));
    }
    Ok(OfflineImportOutcome {
        backup_id: Some(backup.id),
        target_path: plan.target_path.clone(),
        added,
        skipped: plan.skipped.clone(),
        warnings,
    })
}

pub fn list_import_backups(backup_root: &Path) -> Result<Vec<ImportBackupSummary>, String> {
    let directory = backup_root.join("imports");
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("Could not read import backups: {error}")),
    };
    let mut backups = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not read an import backup: {error}"))?;
        let Ok(journal) = read_journal(&entry.path()) else {
            continue;
        };
        backups.push(ImportBackupSummary {
            id: journal.id,
            created_at_ms: journal.created_at_ms,
            target_path: journal.target_path,
            status: journal.status,
            has_original: journal.backup_path.is_some(),
        });
    }
    backups.sort_by_key(|backup| std::cmp::Reverse(backup.created_at_ms));
    Ok(backups)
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

fn validate_draft(
    draft: &OfflineShortcutDraft,
    warnings: &mut Vec<String>,
) -> Result<NewShortcut, String> {
    let name = validate_title(&draft.name)?;
    let executable = inspect_manual_executable(Path::new(draft.executable.trim()))?;
    let start_dir = if draft.start_dir.trim().is_empty() {
        executable.working_directory.clone()
    } else {
        validate_working_directory(Path::new(draft.start_dir.trim()))?
    };
    let launch_options = validate_launch_options(&draft.launch_options)?;
    if !draft.compatibility_tool.trim().is_empty() {
        warnings.push(format!(
            "{}: compatibility tools cannot be applied during offline import; Steam's default is used.",
            name
        ));
    }
    NewShortcut::build(name, executable.executable, start_dir, launch_options)
}

fn validate_planned(planned: &PlannedShortcut) -> Result<NewShortcut, String> {
    let name = validate_title(&planned.name)?;
    let executable = inspect_manual_executable(Path::new(planned.executable.trim()))?;
    let start_dir = validate_working_directory(Path::new(planned.start_dir.trim()))?;
    let launch_options = validate_launch_options(&planned.launch_options)?;
    let validated = NewShortcut::build(name, executable.executable, start_dir, launch_options)?;
    if validated.name != planned.name
        || validated.executable != planned.executable
        || validated.start_dir != planned.start_dir
        || validated.launch_options != planned.launch_options
        || validated.stored_executable != planned.stored_executable
        || validated.app_id != planned.app_id
    {
        return Err("The import plan contains inconsistent shortcut data.".to_owned());
    }
    Ok(validated)
}

pub(crate) fn duplicate_reason(existing: &[Shortcut], planned: &NewShortcut) -> Option<SkipReason> {
    let executable = executable_key(&planned.executable);
    if existing
        .iter()
        .any(|shortcut| executable_key(shortcut.executable_path()) == executable)
    {
        return Some(SkipReason::AlreadyInSteam);
    }
    if existing
        .iter()
        .any(|shortcut| title_key(&shortcut.app_name) == title_key(&planned.name))
    {
        return Some(SkipReason::NameConflict);
    }
    if existing
        .iter()
        .any(|shortcut| shortcut.app_id == Some(planned.app_id))
    {
        return Some(SkipReason::AppIdCollision);
    }
    None
}

fn read_target(home: &Path, selection: &SteamTargetSelection) -> Result<TargetFile, String> {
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

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match read_bounded(path, MAX_SHORTCUTS_BYTES) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "Could not read the shortcuts file at {}: {error}",
            path.display()
        )),
    }
}

fn ensure_steam_closed(steam_running: bool) -> Result<(), String> {
    if steam_running {
        return Err(
            "Steam is running. Close Steam before using offline import, or use the live client."
                .to_owned(),
        );
    }
    Ok(())
}

fn fingerprint(bytes: Option<&[u8]>) -> String {
    let Some(bytes) = bytes else {
        return ABSENT_FINGERPRINT.to_owned();
    };
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn replace_target(path: &Path, bytes: &[u8]) -> Result<(), String> {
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
    let id = format!("{created_at_ms}-{}", std::process::id());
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

fn update_journal_status(
    backup_root: &Path,
    journal: &ImportJournal,
    status: ImportStatus,
) -> Result<(), String> {
    let directory = backup_root.join("imports").join(&journal.id);
    let mut updated = journal.clone();
    updated.status = status;
    write_journal(&directory, &updated)
}

fn read_journal(directory: &Path) -> Result<ImportJournal, String> {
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

fn write_journal(directory: &Path, journal: &ImportJournal) -> Result<(), String> {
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
    use crate::steam::targets::detect_overview;
    use tempfile::TempDir;

    const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/steam/shortcuts.vdf");

    fn write_pe(path: &Path) {
        let mut bytes = vec![0_u8; 256];
        bytes[0..2].copy_from_slice(b"MZ");
        bytes[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());
        bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
        fs::write(path, bytes).expect("PE fixture");
    }

    fn setup() -> (
        TempDir,
        TempDir,
        SteamTargetSelection,
        PathBuf,
        OfflineShortcutDraft,
    ) {
        let home = TempDir::new().expect("home");
        let backups = TempDir::new().expect("backups");
        let root = home.path().join(".local/share/Steam");
        let config = root.join("userdata/1/config");
        fs::create_dir_all(&config).expect("config");
        fs::write(config.join("shortcuts.vdf"), FIXTURE).expect("shortcuts fixture");

        let games = home.path().join("games/Offline Game");
        fs::create_dir_all(&games).expect("game directory");
        let executable = games.join("Offline Game.exe");
        write_pe(&executable);

        let overview = detect_overview(home.path());
        let selection = SteamTargetSelection {
            installation_id: overview.installations[0].id.clone(),
            account_id: "1".to_owned(),
            label: "Fixture Player".to_owned(),
        };
        let draft = OfflineShortcutDraft {
            name: "Offline Game".to_owned(),
            executable: executable.to_string_lossy().into_owned(),
            start_dir: games.to_string_lossy().into_owned(),
            launch_options: "-windowed".to_owned(),
            compatibility_tool: String::new(),
        };
        (home, backups, selection, games, draft)
    }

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
        assert_eq!(backups_list.len(), 1);
        assert_eq!(backups_list[0].status, ImportStatus::Committed);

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
    fn repeat_import_is_a_no_op() {
        let (home, backups, selection, _games, draft) = setup();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
            .expect("first import");

        let repeat =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("repeat plan");
        assert!(repeat.shortcuts.is_empty());
        assert_eq!(repeat.skipped[0].reason, SkipReason::AlreadyInSteam);

        let outcome = apply_offline_import(
            home.path(),
            &selection,
            &repeat,
            true,
            false,
            backups.path(),
        )
        .expect("repeat apply");
        assert!(outcome.backup_id.is_none());
        assert!(outcome.added.is_empty());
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
    fn refuses_to_write_while_steam_is_running() {
        let (home, _backups, selection, _games, draft) = setup();

        assert!(
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), true)
                .expect_err("steam running")
                .contains("Steam is running")
        );
    }

    #[test]
    fn creates_and_removes_a_missing_shortcuts_file() {
        let (home, backups, selection, _games, draft) = setup();
        let target = shortcuts_path_for_target(home.path(), &selection).expect("target");
        fs::remove_file(&target).expect("remove fixture");

        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        assert_eq!(plan.expected_fingerprint, ABSENT_FINGERPRINT);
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

    #[test]
    fn detects_an_app_id_collision() {
        let existing = Shortcut {
            order: "0".to_owned(),
            app_id: Some(42),
            app_name: "Other Game".to_owned(),
            executable: "\"/games/Other/game\"".to_owned(),
            start_dir: "/games/Other".to_owned(),
            icon: String::new(),
            launch_options: String::new(),
            tags: Vec::new(),
            fields: crate::steam::binary_vdf::VdfObject::default(),
        };
        let planned = NewShortcut {
            name: "New Game".to_owned(),
            executable: "/games/New/game".to_owned(),
            start_dir: "/games/New".to_owned(),
            launch_options: String::new(),
            stored_executable: "\"/games/New/game\"".to_owned(),
            app_id: 42,
        };

        assert_eq!(
            duplicate_reason(&[existing], &planned),
            Some(SkipReason::AppIdCollision)
        );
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
    fn skips_a_name_conflict() {
        let (home, _backups, selection, _games, mut draft) = setup();
        draft.name = "Synthetic Linux Game".to_owned();

        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        assert!(plan.shortcuts.is_empty());
        assert_eq!(plan.skipped[0].reason, SkipReason::NameConflict);
    }

    #[test]
    fn wire_values_keep_their_snake_case_names() {
        let reasons = [
            (SkipReason::AlreadyInSteam, "already_in_steam"),
            (SkipReason::NameConflict, "name_conflict"),
            (SkipReason::AppIdCollision, "app_id_collision"),
            (SkipReason::DuplicateInPlan, "duplicate_in_plan"),
        ];
        for (reason, expected) in reasons {
            let skipped = SkippedShortcut {
                name: "Game".to_owned(),
                executable: "/games/Game".to_owned(),
                reason,
            };
            let value = serde_json::to_value(&skipped).expect("serialize skipped shortcut");
            assert_eq!(value["reason"], expected);
        }

        let statuses = [
            (ImportStatus::Prepared, "prepared"),
            (ImportStatus::Committed, "committed"),
            (ImportStatus::Failed, "failed"),
            (ImportStatus::NeedsRecovery, "needs_recovery"),
            (ImportStatus::Restored, "restored"),
        ];
        for (status, expected) in statuses {
            let summary = ImportBackupSummary {
                id: "1-1".to_owned(),
                created_at_ms: 1,
                target_path: "/games/shortcuts.vdf".to_owned(),
                status,
                has_original: true,
            };
            let value = serde_json::to_value(&summary).expect("serialize backup summary");
            assert_eq!(value["status"], expected);
        }
    }
}
