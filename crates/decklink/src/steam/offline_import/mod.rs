//! Validated offline import into one account's `shortcuts.vdf` and Steam's
//! root `config.vdf` compatibility mappings.
//!
//! Offline writes are allowed only while Steam is closed. A plan records the
//! original file fingerprints. Applying the plan re-reads each file, rejects a
//! stale plan, backs up the originals, journals the transaction, writes
//! temporary files and atomically renames them.
//!
//! The module is split by responsibility: wire and journal types live in
//! `model`, plan validation in `planner`, the write/verify/rollback path in
//! `transaction`, and backup persistence and restore in `journal`.

mod journal;
mod model;
mod planner;
mod transaction;

#[cfg(test)]
mod test_support;

pub use journal::{list_import_backups, restore_import_backup};
pub use model::{
    ImportBackupList, ImportBackupSummary, ImportStatus, OfflineImportOutcome, OfflineImportPlan,
    OfflineShortcutDraft, PlannedCompatibility, PlannedShortcut, PlannedShortcutUpdate, SkipReason,
    SkippedShortcut, UnreadableImportBackup,
};
pub(crate) use planner::duplicate_reason;
pub use planner::plan_offline_import;
pub use transaction::{apply_offline_import, apply_offline_import_with_artwork};
