//! Wire types, persisted types and shared constants for offline import.
//!
//! These shapes are serialized to the UI or to the recovery journal, so field
//! names and serde attributes must stay stable.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::steam::offline_artwork::OfflineArtworkOutcome;

pub(super) const MAX_SHORTCUTS_BYTES: u64 = 16_777_216;
pub(super) const MAX_CONFIG_BYTES: u64 = 16_777_216;
pub(super) const ABSENT_FINGERPRINT: &str = "absent";
pub(super) const BACKUP_VERSION: u32 = 1;

/// Why a planned shortcut was not written. Serialized as stable snake_case
/// strings consumed by the UI and recovery journal.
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
    /// Links the draft to its saved artwork selection. Empty means none.
    #[serde(default)]
    pub candidate_id: String,
    /// Also plan an existing executable match even when its editable fields
    /// already agree, so saved artwork can be applied.
    #[serde(default)]
    pub update_existing: bool,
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
    #[serde(default)]
    pub candidate_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedShortcut {
    pub name: String,
    pub executable: String,
    pub reason: SkipReason,
}

/// One existing shortcut whose editable fields will be replaced while its
/// AppID and unknown fields stay untouched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedShortcutUpdate {
    pub order: String,
    pub app_id: u32,
    pub expected_name: String,
    pub name: String,
    pub executable: String,
    pub start_dir: String,
    pub launch_options: String,
    pub stored_executable: String,
    #[serde(default)]
    pub candidate_id: String,
}

/// One forced compatibility tool mapping to write into Steam's `config.vdf`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedCompatibility {
    pub app_id: u32,
    pub name: String,
    pub tool_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportPlan {
    pub target_path: String,
    pub expected_fingerprint: String,
    #[serde(default)]
    pub shortcuts: Vec<PlannedShortcut>,
    #[serde(default)]
    pub updates: Vec<PlannedShortcutUpdate>,
    #[serde(default)]
    pub skipped: Vec<SkippedShortcut>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub config_path: String,
    #[serde(default)]
    pub expected_config_fingerprint: String,
    #[serde(default)]
    pub compatibility: Vec<PlannedCompatibility>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportOutcome {
    pub backup_id: Option<String>,
    pub target_path: String,
    pub added: Vec<PlannedShortcut>,
    pub updated: Vec<PlannedShortcutUpdate>,
    pub skipped: Vec<SkippedShortcut>,
    pub warnings: Vec<String>,
    pub artwork: Vec<OfflineArtworkOutcome>,
    #[serde(default)]
    pub compatibility: Vec<PlannedCompatibility>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportBackupSummary {
    pub id: String,
    pub created_at_ms: u64,
    pub target_path: String,
    pub status: ImportStatus,
    pub has_original: bool,
    /// Whether the backup also covers Steam's root `config.vdf` compatibility
    /// mappings.
    pub includes_config: bool,
}

/// A backup directory whose journal could not be read. The UI must show this
/// as a damaged recovery record instead of omitting it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnreadableImportBackup {
    pub id: String,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportBackupList {
    pub backups: Vec<ImportBackupSummary>,
    pub unreadable: Vec<UnreadableImportBackup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ImportJournal {
    pub(super) version: u32,
    pub(super) id: String,
    pub(super) created_at_ms: u64,
    pub(super) target_path: String,
    pub(super) original_fingerprint: String,
    pub(super) expected_new_fingerprint: String,
    pub(super) backup_path: Option<String>,
    #[serde(default)]
    pub(super) config_target_path: Option<String>,
    #[serde(default)]
    pub(super) config_original_fingerprint: Option<String>,
    #[serde(default)]
    pub(super) config_expected_new_fingerprint: Option<String>,
    #[serde(default)]
    pub(super) config_backup_path: Option<String>,
    pub(super) status: ImportStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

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
                includes_config: false,
            };
            let value = serde_json::to_value(&summary).expect("serialize backup summary");
            assert_eq!(value["status"], expected);
        }
    }
}
