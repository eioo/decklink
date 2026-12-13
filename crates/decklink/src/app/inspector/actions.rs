//! Inspector saves, launch-target switching, menus and completion polling.

use rune::{PopupMenu, Tx};

use super::{
    AppState, LibraryGroup, PendingSave, STEAM_DEFAULT_TOOL, compatibility_choices, target_label,
};
use crate::discovery::candidate::ScanCandidate;
use crate::services::discovery::library::{CandidateEdit, InstallationEdit, LibrarySnapshot};
use crate::storage::installation_overrides::TargetAnchor;

impl AppState {
    pub fn save_inspector(&mut self) {
        if self.inspector.saving {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(context) = self.context.clone() else {
            self.inspector.error =
                Some("DeckLink cannot save changes without its app context.".to_owned());
            return;
        };
        let draft = &self.inspector.draft;
        if draft.title.text.trim().is_empty() {
            self.inspector.error = Some("Enter a display name.".to_owned());
            return;
        }
        let windows = group.target.kind == crate::discovery::executable::ExecutableKind::WindowsPe;
        let edit = CandidateEdit {
            id: group.target.id.clone(),
            title: draft.title.text.trim().to_owned(),
            executable: draft.executable.text.trim().to_owned(),
            working_directory: draft.working_directory.text.trim().to_owned(),
            launch_options: draft.launch_options.text.trim().to_owned(),
            compatibility_tool: if windows {
                draft.compatibility_tool.clone()
            } else {
                String::new()
            },
        };
        self.inspector.saving = true;
        self.inspector.error = None;
        self.inspector.saved_notice = None;
        self.inspector.confirm_discard = false;
        self.inspector.pending = PendingSave::Candidate;
        self.inspector
            .save
            .request((context, edit), |(context, edit)| {
                context.update_candidate(edit)
            });
    }

    pub fn switch_launch_target(&mut self, target_id: &str) {
        if self.inspector.saving || self.artwork_ui.busy() || self.inspector_dirty() {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        if group.target.id == target_id {
            return;
        }
        let Some(target) = group
            .targets
            .iter()
            .find(|candidate| candidate.id == target_id)
            .cloned()
        else {
            return;
        };
        let Some(context) = self.context.clone() else {
            self.inspector.error =
                Some("DeckLink cannot save the launch target without its app context.".to_owned());
            return;
        };
        let Some(library) = self.library.as_ref() else {
            return;
        };
        let edit = installation_edit(library, &group, &target);
        self.inspector.saving = true;
        self.inspector.error = None;
        self.inspector.saved_notice = None;
        self.inspector.pending = PendingSave::Target(target.id.clone());
        self.inspector
            .save
            .request((context, edit), |(context, edit)| {
                context.update_installation(edit)
            });
    }

    pub fn open_launch_target_menu(&mut self, tx: &mut Tx) {
        if self.inspector.saving || self.artwork_ui.busy() || self.inspector_dirty() {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        if group.targets.len() < 2 {
            return;
        }
        let selected = group.target.id.clone();
        let choices: Vec<(String, String)> = group
            .targets
            .iter()
            .map(|candidate| (candidate.id.clone(), target_label(candidate)))
            .collect();
        self.menu.open(crate::app::menu::Menu::InspectorTarget);
        let menu = PopupMenu::picker(choices, &selected);
        tx.popup_menu(
            menu,
            "inspector-target-select",
            |s: &mut AppState, picked, _| {
                s.menu.close();
                if let Some(target_id) = picked {
                    s.switch_launch_target(target_id);
                }
            },
        );
    }

    pub fn open_compatibility_menu(&mut self, tx: &mut Tx) {
        if self.inspector.saving {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        if group.target.kind != crate::discovery::executable::ExecutableKind::WindowsPe {
            return;
        }
        let current = self.inspector.draft.compatibility_tool.clone();
        let tools = self.inspector.tools.value().cloned().unwrap_or_default();
        let choices = compatibility_choices(&tools, &current);
        let selected = if current.is_empty() {
            STEAM_DEFAULT_TOOL.to_owned()
        } else {
            current
        };
        self.menu
            .open(crate::app::menu::Menu::InspectorCompatibility);
        let menu = PopupMenu::picker(choices, &selected);
        tx.popup_menu(
            menu,
            "inspector-compatibility-select",
            |s: &mut AppState, picked, _| {
                s.menu.close();
                if let Some(tool_id) = picked {
                    s.inspector.draft.compatibility_tool = if tool_id == STEAM_DEFAULT_TOOL {
                        String::new()
                    } else {
                        tool_id.to_owned()
                    };
                }
            },
        );
    }

    pub(crate) fn poll_inspector(&mut self) -> bool {
        let mut changed = false;

        if let Some(result) = self.inspector.save.take() {
            self.inspector.saving = false;
            let pending = std::mem::take(&mut self.inspector.pending);
            match result {
                Ok(library) => {
                    self.set_library(library);
                    self.inspector.error = None;
                    self.inspector.confirm_discard = false;
                    if let PendingSave::Target(target_id) = pending {
                        self.inspector.candidate_id = Some(target_id);
                        self.inspector.saved_notice = None;
                    } else {
                        self.inspector.saved_notice = Some("Saved.".to_owned());
                    }
                    self.reset_inspector_draft();
                    if self.inspector.import_after_save {
                        self.inspector.import_after_save = false;
                        self.open_import_review();
                    }
                }
                Err(error) => {
                    self.inspector.import_after_save = false;
                    self.inspector.error = Some(error);
                }
            }
            changed = true;
        }

        changed |= self.inspector.tools.poll();

        if let Some(result) = self.inspector.remove_manual.take() {
            self.inspector.removing_manual = false;
            match result {
                Ok(library) => {
                    self.inspector.close();
                    self.reset_artwork_feedback();
                    self.set_library(library);
                }
                Err(error) => self.inspector.error = Some(error),
            }
            changed = true;
        }

        changed
    }
}

pub(super) fn installation_edit(
    library: &LibrarySnapshot,
    group: &LibraryGroup,
    target: &ScanCandidate,
) -> InstallationEdit {
    let installation = library
        .installations
        .iter()
        .find(|installation| installation.id == group.id);
    let mut alternative_target_ids = Vec::new();
    let mut ignored_target_ids = Vec::new();
    for candidate in library
        .candidates
        .iter()
        .filter(|candidate| candidate.installation_id == group.id)
    {
        if candidate.id == target.id {
            continue;
        }
        if candidate.ignored {
            ignored_target_ids.push(candidate.id.clone());
        } else if !candidate.auxiliary {
            alternative_target_ids.push(candidate.id.clone());
        }
    }

    InstallationEdit {
        id: group.id.clone(),
        title: installation.map(|installation| installation.title.clone()),
        preferred_target: Some(TargetAnchor {
            id: target.id.clone(),
            executable: target.executable.clone(),
            working_directory: target.working_directory.clone(),
            kind: target.kind,
            title: Some(target.title.clone()),
        }),
        alternative_target_ids,
        ignored_target_ids,
        app_id: installation.and_then(|installation| installation.identity.app_id),
        sgdb_game_id: installation.and_then(|installation| installation.identity.sgdb_game_id),
        sgdb_name: installation.and_then(|installation| installation.identity.sgdb_name.clone()),
        confirmed: installation.is_some_and(|installation| !installation.provisional),
    }
}
