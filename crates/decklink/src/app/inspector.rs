//! Inspector selection, draft editing, launch-target switching and saves.

use std::sync::Arc;

use rune::{Latest, TextEdit};

use super::AppState;
use super::library_view::LibraryGroup;
use crate::app::load::Load;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::model::LocalIdentity;
use crate::services::context::AppContext;
use crate::services::discovery::identity::SteamIdentityValidation;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::compatibility::CompatibilityTool;

/// Editable values in the inspector. Nothing here is applied until `Save changes`.
#[derive(Clone, Default)]
pub struct InspectorDraft {
    pub title: TextEdit,
    pub executable: TextEdit,
    pub working_directory: TextEdit,
    pub launch_options: TextEdit,
    pub compatibility_tool: String,
    pub app_id: TextEdit,
    pub sgdb_id: TextEdit,
    pub sgdb_name: TextEdit,
}

impl InspectorDraft {
    fn from_candidate(
        candidate: &ScanCandidate,
        title: &str,
        identity: Option<&LocalIdentity>,
    ) -> Self {
        Self {
            title: TextEdit::new(title.to_owned()),
            executable: TextEdit::new(candidate.executable.clone()),
            working_directory: TextEdit::new(candidate.working_directory.clone()),
            launch_options: TextEdit::new(candidate.launch_options.clone()),
            compatibility_tool: candidate.compatibility_tool.clone().unwrap_or_default(),
            app_id: TextEdit::new(
                identity
                    .and_then(|identity| identity.app_id)
                    .map(|id| id.to_string())
                    .unwrap_or_default(),
            ),
            sgdb_id: TextEdit::new(
                identity
                    .and_then(|identity| identity.sgdb_game_id)
                    .map(|id| id.to_string())
                    .unwrap_or_default(),
            ),
            sgdb_name: TextEdit::new(
                identity
                    .and_then(|identity| identity.sgdb_name.clone())
                    .unwrap_or_default(),
            ),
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
    pub validating: bool,
    pub identity_notice: Option<String>,
    pub identity_error: Option<String>,
    pub remove_open: bool,
    pub tools: Load<Vec<CompatibilityTool>>,
    pub confirm_remove_manual: bool,
    pub removing_manual: bool,
    pub import_after_save: bool,
    pub name_feedback_until: Option<f64>,
    pub name_feedback_id: u64,
    pending: PendingSave,
    save: Latest<Result<LibrarySnapshot, String>>,
    validate: Latest<Result<Vec<SteamIdentityValidation>, String>>,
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
        self.validate.set_waker(waker.clone());
        self.tools.set_waker(waker.clone());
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
        self.validating = false;
        self.identity_notice = None;
        self.identity_error = None;
        self.remove_open = false;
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
        self.validating = false;
        self.identity_notice = None;
        self.identity_error = None;
        self.remove_open = false;
        self.confirm_remove_manual = false;
        self.removing_manual = false;
        self.import_after_save = false;
        self.name_feedback_until = None;
        self.name_feedback_id = 0;
        self.pending = PendingSave::Candidate;
    }

    fn ensure_tools(&mut self, context: Option<&Arc<AppContext>>, windows: bool) {
        if !windows || self.tools.value().is_some() || self.tools.loading() {
            return;
        }
        let Some(context) = context.cloned() else {
            return;
        };
        self.tools.begin(move || context.compatibility_tools());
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
        if !self.can_close_overlay(crate::app::overlays::Overlay::Inspector) {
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
        let identity = self
            .inspected_installation()
            .map(|installation| &installation.identity);
        draft.title.text.trim() != group.title.trim()
            || draft.executable.text.trim() != target.executable.trim()
            || draft.working_directory.text.trim() != target.working_directory.trim()
            || draft.launch_options.text.trim() != target.launch_options.trim()
            || draft.compatibility_tool != target.compatibility_tool.clone().unwrap_or_default()
            || draft.app_id.text.trim()
                != identity_text(identity.and_then(|identity| identity.app_id))
            || draft.sgdb_id.text.trim()
                != identity_text(identity.and_then(|identity| identity.sgdb_game_id))
            || draft.sgdb_name.text.trim()
                != identity
                    .and_then(|identity| identity.sgdb_name.as_deref())
                    .unwrap_or("")
    }

    pub fn inspector_identity_dirty(&self) -> bool {
        let Some(installation) = self.inspected_installation() else {
            return false;
        };
        let draft = &self.inspector.draft;
        let identity = &installation.identity;
        draft.app_id.text.trim() != identity_text(identity.app_id)
            || draft.sgdb_id.text.trim() != identity_text(identity.sgdb_game_id)
            || draft.sgdb_name.text.trim() != identity.sgdb_name.as_deref().unwrap_or("")
    }

    pub fn cancel_inspector_edit(&mut self) {
        self.reset_inspector_draft();
        self.inspector.error = None;
        self.inspector.confirm_discard = false;
        self.inspector.saved_notice = None;
        self.inspector.identity_notice = None;
        self.inspector.identity_error = None;
        self.inspector.confirm_remove_manual = false;
    }

    pub fn request_remove_manual_selection(&mut self) {
        if self.inspector.saving
            || self.inspector.validating
            || self.inspector.removing_manual
            || self.inspector_dirty()
        {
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
        if self.inspector.saving
            || self.inspector.validating
            || self.inspector.removing_manual
            || self.artwork_ui.busy()
        {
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
        let identity = self
            .inspected_installation()
            .map(|installation| installation.identity.clone());
        // The display name belongs to the installation, matching the library
        // card and the inspector title even when one target has its own title.
        self.inspector.draft =
            InspectorDraft::from_candidate(&group.target, &group.title, identity.as_ref());
        let windows = group.target.kind == crate::discovery::executable::ExecutableKind::WindowsPe;
        self.inspector.ensure_tools(self.context.as_ref(), windows);
    }

    pub fn inspected_group(&self) -> Option<LibraryGroup> {
        let library = self.library.as_ref()?;
        let candidate_id = self.inspector.candidate_id()?;
        group_for_candidate(library, candidate_id)
    }

    fn inspected_installation(&self) -> Option<&crate::discovery::model::Installation> {
        let library = self.library.as_ref()?;
        let group = self.inspected_group()?;
        library
            .installations
            .iter()
            .find(|installation| installation.id == group.id)
    }
}

fn identity_text(value: Option<u64>) -> String {
    value.map(|id| id.to_string()).unwrap_or_default()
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

mod actions;
#[cfg(test)]
mod tests;
