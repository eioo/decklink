//! Validation, duplicate policy and plan construction for offline import.

use std::path::Path;

use crate::artwork::model::validate_candidate_id;
use crate::discovery::manual::{
    inspect_manual_executable, validate_launch_options, validate_title, validate_working_directory,
};
use crate::steam::binary_vdf::serialize_document;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::shortcut_document::NewShortcut;
use crate::steam::shortcuts::{Shortcut, read_shortcuts};
use crate::steam::targets::SteamTargetSelection;

use super::model::{
    OfflineImportPlan, OfflineShortcutDraft, PlannedShortcut, SkipReason, SkippedShortcut,
};
use super::transaction::{ensure_steam_closed, fingerprint, read_target};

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
            candidate_id: draft.candidate_id.clone(),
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

fn validate_draft(
    draft: &OfflineShortcutDraft,
    warnings: &mut Vec<String>,
) -> Result<NewShortcut, String> {
    let name = validate_title(&draft.name)?;
    if !draft.candidate_id.is_empty() {
        validate_candidate_id(&draft.candidate_id)?;
    }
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

pub(super) fn validate_planned(planned: &PlannedShortcut) -> Result<NewShortcut, String> {
    let name = validate_title(&planned.name)?;
    if !planned.candidate_id.is_empty() {
        validate_candidate_id(&planned.candidate_id)?;
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steam::binary_vdf::VdfObject;
    use crate::steam::offline_import::test_support::setup;
    use crate::steam::offline_import::{apply_offline_import, plan_offline_import};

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
    fn refuses_to_write_while_steam_is_running() {
        let (home, _backups, selection, _games, draft) = setup();

        assert!(
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), true)
                .expect_err("steam running")
                .contains("Steam is running")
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
            fields: VdfObject::default(),
        };
        let planned = NewShortcut {
            name: "New Game".to_owned(),
            executable: "/games/New/game".to_owned(),
            start_dir: "/games/New".to_owned(),
            launch_options: String::new(),
            stored_executable: "\"/games/New/game\"".to_owned(),
            app_id: 42,
            icon: String::new(),
        };

        assert_eq!(
            duplicate_reason(&[existing], &planned),
            Some(SkipReason::AppIdCollision)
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
}
