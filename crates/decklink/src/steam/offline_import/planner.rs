//! Validation, duplicate policy and plan construction for offline import.

use std::path::Path;

use crate::artwork::model::validate_candidate_id;
use crate::discovery::executable::ExecutableKind;
use crate::discovery::manual::{
    inspect_manual_executable, validate_launch_options, validate_title, validate_working_directory,
};
use crate::steam::binary_vdf::serialize_document;
use crate::steam::compat_config::{read_compat_tool, set_compat_tool};
use crate::steam::compatibility::validate_compatibility_tool;
use crate::steam::files::read_bounded;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::shortcut_document::NewShortcut;
use crate::steam::shortcuts::{Shortcut, read_shortcuts};
use crate::steam::targets::{SteamTargetSelection, config_path_for_target};
use crate::steam::text_vdf::parse_document;

use super::model::{
    MAX_CONFIG_BYTES, OfflineImportPlan, OfflineShortcutDraft, PlannedCompatibility,
    PlannedShortcut, PlannedShortcutUpdate, SkipReason, SkippedShortcut,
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
    let mut planned: Vec<PlannedShortcut> = Vec::new();
    let mut updates: Vec<PlannedShortcutUpdate> = Vec::new();
    let mut skipped = Vec::new();
    let warnings = Vec::new();
    let mut compatibility: Vec<PlannedCompatibility> = Vec::new();
    let mut config_source: Option<ConfigSource> = None;

    for draft in drafts {
        let (new_shortcut, compatibility_tool) = validate_draft(draft)?;
        if let Some(current) = existing.iter().find(|shortcut| {
            executable_key(shortcut.executable_path()) == executable_key(&new_shortcut.executable)
        }) {
            let name_conflict = existing.iter().any(|shortcut| {
                shortcut.order != current.order
                    && title_key(&shortcut.app_name) == title_key(&new_shortcut.name)
            });
            if name_conflict {
                skipped.push(SkippedShortcut {
                    name: new_shortcut.name,
                    executable: new_shortcut.executable,
                    reason: SkipReason::NameConflict,
                });
                continue;
            }
            let compatibility_changed = if let Some(tool_name) = compatibility_tool.as_deref() {
                let app_id = current.app_id.ok_or_else(|| {
                    format!(
                        "The existing shortcut {:?} has no AppID and cannot be updated safely.",
                        current.app_name
                    )
                })?;
                let source = ensure_config_source(&mut config_source, home, selection)?;
                read_compat_tool(&source.text, app_id)?.as_deref() != Some(tool_name)
            } else {
                false
            };
            if !update_needed(current, &new_shortcut)
                && !draft.update_existing
                && !compatibility_changed
            {
                skipped.push(SkippedShortcut {
                    name: new_shortcut.name,
                    executable: new_shortcut.executable,
                    reason: SkipReason::AlreadyInSteam,
                });
                continue;
            }
            let app_id = current.app_id.ok_or_else(|| {
                format!(
                    "The existing shortcut {:?} has no AppID and cannot be updated safely.",
                    current.app_name
                )
            })?;
            if updates.iter().any(|update| update.app_id == app_id)
                || planned.iter().any(|value| {
                    executable_key(&value.stored_executable)
                        == executable_key(&new_shortcut.stored_executable)
                        || title_key(&value.name) == title_key(&new_shortcut.name)
                })
                || updates
                    .iter()
                    .any(|update| title_key(&update.name) == title_key(&new_shortcut.name))
            {
                skipped.push(SkippedShortcut {
                    name: new_shortcut.name,
                    executable: new_shortcut.executable,
                    reason: SkipReason::DuplicateInPlan,
                });
                continue;
            }
            let name = new_shortcut.name.clone();
            updates.push(PlannedShortcutUpdate {
                order: current.order.clone(),
                app_id,
                expected_name: current.app_name.clone(),
                name: new_shortcut.name,
                executable: new_shortcut.executable,
                start_dir: new_shortcut.start_dir,
                launch_options: new_shortcut.launch_options,
                stored_executable: new_shortcut.stored_executable,
                candidate_id: draft.candidate_id.clone(),
            });
            if compatibility_changed && let Some(tool_name) = compatibility_tool {
                compatibility.push(PlannedCompatibility {
                    app_id,
                    name,
                    tool_name,
                });
            }
            continue;
        }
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
        }) || updates.iter().any(|update| {
            executable_key(&update.stored_executable)
                == executable_key(&new_shortcut.stored_executable)
                || title_key(&update.name) == title_key(&new_shortcut.name)
        }) {
            skipped.push(SkippedShortcut {
                name: new_shortcut.name,
                executable: new_shortcut.executable,
                reason: SkipReason::DuplicateInPlan,
            });
            continue;
        }
        let name = new_shortcut.name.clone();
        let app_id = new_shortcut.app_id;
        planned.push(PlannedShortcut {
            name: new_shortcut.name,
            executable: new_shortcut.executable,
            start_dir: new_shortcut.start_dir,
            launch_options: new_shortcut.launch_options,
            stored_executable: new_shortcut.stored_executable,
            app_id: new_shortcut.app_id,
            candidate_id: draft.candidate_id.clone(),
        });
        if let Some(tool_name) = compatibility_tool {
            compatibility.push(PlannedCompatibility {
                app_id,
                name,
                tool_name,
            });
        }
    }

    let (config_path, expected_config_fingerprint) = if compatibility.is_empty() {
        (String::new(), String::new())
    } else {
        let source = ensure_config_source(&mut config_source, home, selection)?;
        let mut preview = source.text.clone();
        for mapping in &compatibility {
            preview = set_compat_tool(&preview, mapping.app_id, &mapping.tool_name)?;
        }
        (source.path.clone(), fingerprint(Some(&source.bytes)))
    };

    Ok(OfflineImportPlan {
        target_path: target.path.to_string_lossy().into_owned(),
        expected_fingerprint,
        shortcuts: planned,
        updates,
        skipped,
        warnings,
        config_path,
        expected_config_fingerprint,
        compatibility,
    })
}

struct ConfigSource {
    path: String,
    bytes: Vec<u8>,
    text: String,
}

fn ensure_config_source<'a>(
    slot: &'a mut Option<ConfigSource>,
    home: &Path,
    selection: &SteamTargetSelection,
) -> Result<&'a ConfigSource, String> {
    if slot.is_none() {
        *slot = Some(read_config_source(home, selection)?);
    }
    Ok(slot.as_ref().expect("config source was just loaded"))
}

fn read_config_source(
    home: &Path,
    selection: &SteamTargetSelection,
) -> Result<ConfigSource, String> {
    let path = config_path_for_target(home, selection)?;
    let bytes = read_bounded(&path, MAX_CONFIG_BYTES).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            format!(
                "Steam config.vdf is missing at {}. Start Steam once to create it, then plan the import again.",
                path.display()
            )
        } else {
            format!(
                "Could not read Steam config.vdf at {}: {error}",
                path.display()
            )
        }
    })?;
    let text = String::from_utf8(bytes.clone())
        .map_err(|_| format!("Steam config.vdf at {} is not valid UTF-8.", path.display()))?;
    parse_document(&text).map_err(|error| format!("Steam config.vdf is corrupt: {error}"))?;
    Ok(ConfigSource {
        path: path.to_string_lossy().into_owned(),
        bytes,
        text,
    })
}

fn validate_draft(draft: &OfflineShortcutDraft) -> Result<(NewShortcut, Option<String>), String> {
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
    let compatibility_tool = if executable.kind == ExecutableKind::WindowsPe {
        validate_compatibility_tool(&draft.compatibility_tool)?
    } else {
        None
    };
    Ok((
        NewShortcut::build(name, executable.executable, start_dir, launch_options)?,
        compatibility_tool,
    ))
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

pub(super) fn validate_planned_update(
    update: &PlannedShortcutUpdate,
) -> Result<NewShortcut, String> {
    let name = validate_title(&update.name)?;
    if !update.candidate_id.is_empty() {
        validate_candidate_id(&update.candidate_id)?;
    }
    if update.app_id == 0 {
        return Err("The shortcut update has no AppID.".to_owned());
    }
    let executable = inspect_manual_executable(Path::new(update.executable.trim()))?;
    if update.start_dir.trim().is_empty() {
        return Err("The shortcut update has no working directory.".to_owned());
    }
    let start_dir = validate_working_directory(Path::new(update.start_dir.trim()))?;
    let launch_options = validate_launch_options(&update.launch_options)?;
    let validated = NewShortcut::build(name, executable.executable, start_dir, launch_options)?;
    if validated.name != update.name
        || validated.executable != update.executable
        || validated.start_dir != update.start_dir
        || validated.launch_options != update.launch_options
        || validated.stored_executable != update.stored_executable
    {
        return Err("The import plan contains inconsistent shortcut update data.".to_owned());
    }
    Ok(validated)
}

fn update_needed(current: &Shortcut, new_shortcut: &NewShortcut) -> bool {
    title_key(&current.app_name) != title_key(&new_shortcut.name)
        || executable_key(current.executable_path()) != executable_key(&new_shortcut.executable)
        || current.start_dir.trim() != new_shortcut.start_dir.trim()
        || current.launch_options.trim() != new_shortcut.launch_options.trim()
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
    use std::fs;

    use super::*;
    use crate::steam::binary_vdf::VdfObject;
    use crate::steam::offline_import::test_support::setup;
    use crate::steam::offline_import::{apply_offline_import, plan_offline_import};
    use crate::steam::shortcuts::read_shortcuts;

    fn shortcuts_path(home: &Path) -> std::path::PathBuf {
        home.join(".local/share/Steam/userdata/1/config/shortcuts.vdf")
    }

    #[test]
    fn renames_an_existing_shortcut_instead_of_skipping_it() {
        let (home, backups, selection, _games, draft) = setup();
        let first =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        apply_offline_import(home.path(), &selection, &first, true, false, backups.path())
            .expect("first import");
        let before = read_shortcuts(&fs::read(shortcuts_path(home.path())).expect("bytes"))
            .expect("shortcuts")
            .into_iter()
            .find(|shortcut| shortcut.app_name == draft.name)
            .expect("imported shortcut");

        let mut rename = draft.clone();
        rename.name = "Offline Game Renamed".to_owned();
        rename.launch_options = "--renamed".to_owned();
        let plan = plan_offline_import(
            home.path(),
            &selection,
            std::slice::from_ref(&rename),
            false,
        )
        .expect("rename plan");
        assert!(plan.shortcuts.is_empty());
        assert_eq!(plan.updates.len(), 1);
        assert_eq!(plan.updates[0].expected_name, draft.name);
        assert_eq!(plan.updates[0].app_id, before.app_id.expect("app id"));

        let outcome =
            apply_offline_import(home.path(), &selection, &plan, true, false, backups.path())
                .expect("rename apply");
        assert_eq!(outcome.updated.len(), 1);
        assert!(outcome.backup_id.is_some());

        let after = read_shortcuts(&fs::read(shortcuts_path(home.path())).expect("bytes"))
            .expect("shortcuts")
            .into_iter()
            .find(|shortcut| shortcut.app_id == before.app_id)
            .expect("renamed shortcut");
        assert_eq!(after.app_name, "Offline Game Renamed");
        assert_eq!(after.launch_options, "--renamed");
        assert_eq!(after.tags, before.tags);
    }

    #[test]
    fn update_existing_plans_an_unchanged_shortcut_for_artwork() {
        let (home, backups, selection, _games, draft) = setup();
        let first =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        apply_offline_import(home.path(), &selection, &first, true, false, backups.path())
            .expect("first import");

        let mut artwork_only = draft.clone();
        artwork_only.update_existing = true;
        let plan = plan_offline_import(
            home.path(),
            &selection,
            std::slice::from_ref(&artwork_only),
            false,
        )
        .expect("artwork plan");
        assert!(plan.shortcuts.is_empty());
        assert_eq!(plan.updates.len(), 1);
        assert_eq!(plan.updates[0].name, draft.name);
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
    fn missing_config_is_an_error_only_when_compatibility_is_applied() {
        let (home, _backups, selection, _games, mut draft) = setup();
        let config_path = config_path_for_target(home.path(), &selection).expect("config path");
        fs::remove_file(&config_path).expect("remove config");

        let plain =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plain plan");
        assert!(plain.compatibility.is_empty());
        assert!(plain.config_path.is_empty());

        draft.compatibility_tool = "proton_hotfix".to_owned();
        let error =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect_err("missing config");
        assert!(error.contains("config.vdf is missing"), "{error}");
    }

    #[test]
    fn unchanged_compatibility_tool_does_not_rewrite_config_on_field_update() {
        let (home, backups, selection, _games, mut draft) = setup();
        draft.compatibility_tool = "proton_hotfix".to_owned();
        let first =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("plan");
        apply_offline_import(home.path(), &selection, &first, true, false, backups.path())
            .expect("first apply");

        draft.launch_options = "-fullscreen".to_owned();
        let plan =
            plan_offline_import(home.path(), &selection, std::slice::from_ref(&draft), false)
                .expect("update plan");
        assert_eq!(plan.updates.len(), 1);
        assert!(plan.compatibility.is_empty());
        assert!(plan.config_path.is_empty());
        assert!(plan.expected_config_fingerprint.is_empty());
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
