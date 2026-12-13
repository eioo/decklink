//! Inspector selection, draft editing, launch-target switching and saves.

use std::sync::Arc;

use rune::{Latest, PopupMenu, TextEdit, Tx};

use super::AppState;
use super::library_view::LibraryGroup;
use crate::discovery::candidate::ScanCandidate;
use crate::services::context::AppContext;
use crate::services::discovery::library::{CandidateEdit, InstallationEdit, LibrarySnapshot};
use crate::steam::compatibility::CompatibilityTool;
use crate::storage::installation_overrides::TargetAnchor;

/// Editable values in the inspector. Nothing here is applied until `Save changes`.
#[derive(Clone, Default)]
pub struct InspectorDraft {
    pub title: TextEdit,
    pub executable: TextEdit,
    pub working_directory: TextEdit,
    pub launch_options: TextEdit,
    pub compatibility_tool: String,
}

impl InspectorDraft {
    fn from_candidate(candidate: &ScanCandidate, title: &str) -> Self {
        Self {
            title: TextEdit::new(title.to_owned()),
            executable: TextEdit::new(candidate.executable.clone()),
            working_directory: TextEdit::new(candidate.working_directory.clone()),
            launch_options: TextEdit::new(candidate.launch_options.clone()),
            compatibility_tool: candidate.compatibility_tool.clone().unwrap_or_default(),
        }
    }
}

#[derive(Default)]
enum PendingSave {
    #[default]
    Candidate,
    Target(String),
}

#[derive(Default)]
pub struct InspectorState {
    pub candidate_id: Option<String>,
    pub draft: InspectorDraft,
    pub saving: bool,
    pub error: Option<String>,
    pub saved_notice: Option<String>,
    pub confirm_discard: bool,
    pub launch_open: bool,
    pub detection_open: bool,
    pub remove_open: bool,
    pub target_menu_open: bool,
    pub compatibility_menu_open: bool,
    pub tools: Option<Vec<CompatibilityTool>>,
    pub tools_loading: bool,
    pub tools_error: Option<String>,
    pub confirm_remove_manual: bool,
    pub removing_manual: bool,
    pub import_after_save: bool,
    pub name_feedback_until: Option<f64>,
    pub name_feedback_id: u64,
    pending: PendingSave,
    save: Latest<Result<LibrarySnapshot, String>>,
    tools_load: Latest<Result<Vec<CompatibilityTool>, String>>,
    remove_manual: Latest<Result<LibrarySnapshot, String>>,
}

impl InspectorState {
    pub fn is_open(&self) -> bool {
        self.candidate_id.is_some()
    }

    pub fn candidate_id(&self) -> Option<&str> {
        self.candidate_id.as_deref()
    }

    pub fn set_waker(&mut self, waker: rune::Waker) {
        self.save.set_waker(waker.clone());
        self.tools_load.set_waker(waker.clone());
        self.remove_manual.set_waker(waker);
    }

    fn open(&mut self, candidate_id: &str) {
        self.candidate_id = Some(candidate_id.to_owned());
        self.saving = false;
        self.error = None;
        self.saved_notice = None;
        self.confirm_discard = false;
        self.launch_open = false;
        self.detection_open = false;
        self.remove_open = false;
        self.target_menu_open = false;
        self.compatibility_menu_open = false;
        self.confirm_remove_manual = false;
        self.removing_manual = false;
        self.import_after_save = false;
        self.name_feedback_until = None;
        self.name_feedback_id = 0;
        self.pending = PendingSave::Candidate;
    }

    fn close(&mut self) {
        self.candidate_id = None;
        self.draft = InspectorDraft::default();
        self.saving = false;
        self.error = None;
        self.saved_notice = None;
        self.confirm_discard = false;
        self.launch_open = false;
        self.detection_open = false;
        self.remove_open = false;
        self.target_menu_open = false;
        self.compatibility_menu_open = false;
        self.confirm_remove_manual = false;
        self.removing_manual = false;
        self.import_after_save = false;
        self.name_feedback_until = None;
        self.name_feedback_id = 0;
        self.pending = PendingSave::Candidate;
    }

    fn ensure_tools(&mut self, context: Option<&Arc<AppContext>>, windows: bool) {
        if !windows || self.tools.is_some() || self.tools_loading {
            return;
        }
        let Some(context) = context else {
            return;
        };
        self.tools_loading = true;
        self.tools_error = None;
        self.tools_load
            .request(context.clone(), |context| context.compatibility_tools());
    }
}

impl AppState {
    pub fn open_inspector(&mut self, candidate_id: &str) {
        if self.selection_mode {
            return;
        }
        let exists = self.library.as_ref().is_some_and(|library| {
            library
                .candidates
                .iter()
                .any(|candidate| candidate.id == candidate_id)
        });
        if !exists {
            return;
        }
        self.inspector.open(candidate_id);
        self.reset_artwork_feedback();
        self.reset_inspector_draft();
        self.request_artwork(candidate_id);
    }

    /// Force-closes the inspector, discarding any draft. Used by scenes and after
    /// navigation; the close control asks through [`Self::request_close_inspector`].
    pub fn close_inspector(&mut self) {
        self.inspector.close();
        self.reset_artwork_feedback();
    }

    pub fn request_close_inspector(&mut self) {
        if self.inspector.saving
            || self.inspector.removing_manual
            || self.import.running
            || self.artwork_ui.busy()
        {
            return;
        }
        if self.inspector_dirty() {
            self.inspector.confirm_discard = true;
        } else {
            self.inspector.close();
            self.reset_artwork_feedback();
        }
    }

    pub fn discard_and_close_inspector(&mut self) {
        self.inspector.close();
        self.reset_artwork_feedback();
    }

    pub fn keep_editing_inspector(&mut self) {
        self.inspector.confirm_discard = false;
    }

    pub fn inspector_dirty(&self) -> bool {
        let Some(group) = self.inspected_group() else {
            return false;
        };
        let draft = &self.inspector.draft;
        let target = &group.target;
        draft.title.text.trim() != group.title.trim()
            || draft.executable.text.trim() != target.executable.trim()
            || draft.working_directory.text.trim() != target.working_directory.trim()
            || draft.launch_options.text.trim() != target.launch_options.trim()
            || draft.compatibility_tool != target.compatibility_tool.clone().unwrap_or_default()
    }

    pub fn cancel_inspector_edit(&mut self) {
        self.reset_inspector_draft();
        self.inspector.error = None;
        self.inspector.confirm_discard = false;
        self.inspector.saved_notice = None;
        self.inspector.confirm_remove_manual = false;
    }

    pub fn request_remove_manual_selection(&mut self) {
        if self.inspector.saving || self.inspector.removing_manual || self.inspector_dirty() {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        if !group.target.manual {
            return;
        }
        if !self.inspector.confirm_remove_manual {
            self.inspector.confirm_remove_manual = true;
            return;
        }
        let Some(context) = self.context.clone() else {
            self.inspector.error =
                Some("DeckLink cannot remove this selection without its app context.".to_owned());
            return;
        };
        self.inspector.removing_manual = true;
        self.inspector.confirm_remove_manual = false;
        self.inspector.error = None;
        self.inspector
            .remove_manual
            .request((context, group.target.id.clone()), |(context, id)| {
                context.remove_manual_candidate(id)
            });
    }

    pub fn keep_manual_selection(&mut self) {
        self.inspector.confirm_remove_manual = false;
    }

    pub(super) fn poll_name_feedback(&mut self, now: f64) -> bool {
        let Some(until) = self.inspector.name_feedback_until else {
            return false;
        };
        if now >= until {
            self.inspector.name_feedback_until = None;
            true
        } else {
            false
        }
    }

    pub fn request_import_review(&mut self) {
        if self.inspector.saving || self.inspector.removing_manual || self.artwork_ui.busy() {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        if group.target.status == crate::discovery::candidate::CandidateStatus::Unavailable {
            return;
        }
        if self.inspector_dirty() {
            let can_save_first = matches!(
                group.target.status,
                crate::discovery::candidate::CandidateStatus::Discovered
                    | crate::discovery::candidate::CandidateStatus::InSteam
            );
            if can_save_first {
                self.inspector.import_after_save = true;
                self.save_inspector();
                if !self.inspector.saving {
                    self.inspector.import_after_save = false;
                }
            }
            return;
        }
        self.open_import_review();
    }

    fn reset_inspector_draft(&mut self) {
        let Some(group) = self.inspected_group() else {
            self.inspector.candidate_id = None;
            self.inspector.draft = InspectorDraft::default();
            return;
        };
        // The display name belongs to the installation, matching the library
        // card and the inspector title even when one target has its own title.
        self.inspector.draft = InspectorDraft::from_candidate(&group.target, &group.title);
        let windows = group.target.kind == crate::discovery::executable::ExecutableKind::WindowsPe;
        self.inspector.ensure_tools(self.context.as_ref(), windows);
    }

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
        self.inspector.target_menu_open = true;
        let menu = PopupMenu::picker(choices, &selected);
        tx.popup_menu(
            menu,
            "inspector-target-select",
            |s: &mut AppState, picked, _| {
                s.inspector.target_menu_open = false;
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
        let tools = self.inspector.tools.clone().unwrap_or_default();
        let choices = compatibility_choices(&tools, &current);
        let selected = if current.is_empty() {
            STEAM_DEFAULT_TOOL.to_owned()
        } else {
            current
        };
        self.inspector.compatibility_menu_open = true;
        let menu = PopupMenu::picker(choices, &selected);
        tx.popup_menu(
            menu,
            "inspector-compatibility-select",
            |s: &mut AppState, picked, _| {
                s.inspector.compatibility_menu_open = false;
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

    pub fn inspected_group(&self) -> Option<LibraryGroup> {
        let library = self.library.as_ref()?;
        let candidate_id = self.inspector.candidate_id()?;
        group_for_candidate(library, candidate_id)
    }

    pub(super) fn poll_inspector(&mut self) -> bool {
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

        if let Some(result) = self.inspector.tools_load.take() {
            self.inspector.tools_loading = false;
            match result {
                Ok(tools) => {
                    self.inspector.tools = Some(tools);
                    self.inspector.tools_error = None;
                }
                Err(error) => self.inspector.tools_error = Some(error),
            }
            changed = true;
        }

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

pub fn group_for_candidate(library: &LibrarySnapshot, candidate_id: &str) -> Option<LibraryGroup> {
    let target = library
        .candidates
        .iter()
        .find(|candidate| candidate.id == candidate_id)?;
    let installation = library
        .installations
        .iter()
        .find(|installation| installation.id == target.installation_id);
    let targets: Vec<_> = library
        .candidates
        .iter()
        .filter(|candidate| {
            candidate.installation_id == target.installation_id
                && !candidate.auxiliary
                && !candidate.ignored
        })
        .cloned()
        .collect();
    Some(LibraryGroup {
        id: target.installation_id.clone(),
        title: installation
            .map(|installation| installation.title.clone())
            .unwrap_or_else(|| target.title.clone()),
        root: installation
            .map(|installation| installation.root.clone())
            .unwrap_or_else(|| target.installation_root.clone()),
        target: target.clone(),
        targets,
    })
}

fn installation_edit(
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

pub const STEAM_DEFAULT_TOOL: &str = "__decklink_steam_default";

pub fn compatibility_choices(tools: &[CompatibilityTool], saved: &str) -> Vec<(String, String)> {
    let mut choices = vec![(STEAM_DEFAULT_TOOL.to_owned(), "Steam default".to_owned())];
    if !saved.is_empty() && !tools.iter().any(|tool| tool.id == saved) {
        choices.push((saved.to_owned(), format!("Saved ({saved})")));
    }
    choices.extend(
        tools
            .iter()
            .map(|tool| (tool.id.clone(), tool.label.clone())),
    );
    choices
}

pub fn target_label(candidate: &ScanCandidate) -> String {
    let executable = candidate.executable.rsplit(['/', '\\']).next();
    match executable {
        Some(executable) if !executable.is_empty() && executable != candidate.title => {
            format!("{} — {executable}", candidate.title)
        }
        _ => candidate.title.clone(),
    }
}

#[cfg(test)]
mod tests;
