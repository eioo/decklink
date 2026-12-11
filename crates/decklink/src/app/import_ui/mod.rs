//! One-game live or offline Steam import review.
//!
//! The dialog checks the live client first. A running Steam client creates or
//! updates the shortcut through its API and then applies saved artwork; a
//! closed client plans and applies `shortcuts.vdf` with a verified backup.
//! Both paths reload the library after a successful write.

use std::sync::Arc;

use rune::Latest;

mod worker;

use self::worker::{compatibility_tool, live_draft, run_live, run_offline};

use super::AppState;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::services::context::AppContext;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::live::models::{
    LiveShortcut, LiveShortcutDraft, LiveShortcutList, LiveShortcutUpdate, SteamIntegrationMode,
    SteamLiveStatus,
};
use crate::steam::offline_import::{OfflineImportPlan, OfflineShortcutDraft};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImportMode {
    #[default]
    Checking,
    Live,
    Offline,
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportOutcome {
    pub updated: bool,
    pub app_id: u32,
    pub verified: bool,
    pub warnings: Vec<String>,
}

#[derive(Clone)]
struct LiveJob {
    candidate_id: String,
    update: Option<LiveShortcutUpdate>,
    draft: LiveShortcutDraft,
    has_artwork: bool,
}

struct ImportRun {
    outcome: ImportOutcome,
    library: Option<LibrarySnapshot>,
}

#[derive(Default)]
pub struct ImportUi {
    pub open: bool,
    pub candidate_id: Option<String>,
    pub mode: ImportMode,
    pub status: Option<SteamLiveStatus>,
    pub checking: bool,
    pub error: Option<String>,
    pub duplicate: Option<LiveShortcut>,
    pub name_conflict: Option<LiveShortcut>,
    pub plan: Option<OfflineImportPlan>,
    pub plan_warnings: Vec<String>,
    pub running: bool,
    pub outcome: Option<ImportOutcome>,
    waker: Option<rune::Waker>,
    status_load: Latest<Result<SteamLiveStatus, String>>,
    shortcuts_load: Latest<Result<LiveShortcutList, String>>,
    plan_load: Latest<Result<OfflineImportPlan, String>>,
    run: Latest<Result<ImportRun, String>>,
}

impl ImportUi {
    pub fn set_waker(&mut self, waker: rune::Waker) {
        self.waker = Some(waker.clone());
        self.status_load.set_waker(waker.clone());
        self.shortcuts_load.set_waker(waker.clone());
        self.plan_load.set_waker(waker.clone());
        self.run.set_waker(waker);
    }

    fn reset(&mut self) {
        let waker = self.waker.clone();
        *self = Self::default();
        if let Some(waker) = waker {
            self.set_waker(waker);
        }
    }

    pub fn can_run(&self) -> bool {
        if !self.open || self.running || self.checking || self.error.is_some() {
            return false;
        }
        match self.mode {
            ImportMode::Live => {
                if self.name_conflict.is_some() {
                    return false;
                }
                let capabilities = self
                    .status
                    .as_ref()
                    .and_then(|status| status.capabilities.as_ref());
                if self.duplicate.is_some() {
                    capabilities.is_some_and(|capabilities| capabilities.update_shortcut)
                } else {
                    capabilities.is_some_and(|capabilities| capabilities.add_shortcut)
                }
            }
            ImportMode::Offline => self
                .plan
                .as_ref()
                .is_some_and(|plan| !plan.shortcuts.is_empty() || !plan.updates.is_empty()),
            ImportMode::Checking | ImportMode::Unavailable => false,
        }
    }

    pub fn updates_existing(&self) -> bool {
        self.duplicate.is_some()
            || self
                .plan
                .as_ref()
                .is_some_and(|plan| !plan.updates.is_empty())
    }
}

impl AppState {
    pub fn open_import_review(&mut self) {
        if self.import.open || self.inspector.saving || self.inspector_dirty() {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        if group.target.status == CandidateStatus::Unavailable {
            return;
        }
        if self.context.is_none() {
            self.inspector.error =
                Some("DeckLink cannot import without its app context.".to_owned());
            return;
        }
        self.import.reset();
        self.import.open = true;
        self.import.candidate_id = Some(group.target.id.clone());
        self.import.checking = true;
        self.check_import_status();
    }

    pub fn close_import_review(&mut self, tx: &mut rune::Tx) {
        if self.import.running {
            return;
        }
        self.import.reset();
        tx.return_focus("inspector-primary", true);
    }

    pub fn check_import_status(&mut self) {
        let Some(context) = self.context.clone() else {
            self.import.error =
                Some("DeckLink cannot check Steam without its app context.".to_owned());
            self.import.checking = false;
            return;
        };
        self.import.mode = ImportMode::Checking;
        self.import.checking = true;
        self.import.error = None;
        self.import.status = None;
        self.import.duplicate = None;
        self.import.name_conflict = None;
        self.import.plan = None;
        self.import.plan_warnings.clear();
        self.import.outcome = None;
        self.import
            .status_load
            .request(context, |context| context.steam_live_status());
    }

    pub fn run_import(&mut self) {
        if !self.import.can_run() {
            return;
        }
        let Some(candidate_id) = self.import.candidate_id.clone() else {
            return;
        };
        let Some(candidate) = self.candidate(&candidate_id) else {
            self.import.error = Some("This game is no longer in the library.".to_owned());
            return;
        };
        let Some(context) = self.context.clone() else {
            self.import.error = Some("DeckLink cannot import without its app context.".to_owned());
            return;
        };
        self.import.running = true;
        self.import.error = None;
        self.import.outcome = None;
        match self.import.mode {
            ImportMode::Live => self.start_live_import(context, &candidate),
            ImportMode::Offline => self.start_offline_import(context),
            ImportMode::Checking | ImportMode::Unavailable => {
                self.import.running = false;
            }
        }
    }

    fn start_live_import(&mut self, context: Arc<AppContext>, candidate: &ScanCandidate) {
        let draft = live_draft(candidate);
        let duplicate = self.import.duplicate.clone();
        let update = duplicate.map(|shortcut| LiveShortcutUpdate {
            app_id: shortcut.app_id,
            expected_name: shortcut.app_name,
            name: draft.name.clone(),
            executable: draft.executable.clone(),
            start_dir: draft.start_dir.clone(),
            launch_options: draft.launch_options.clone(),
            compatibility_tool: draft.compatibility_tool.clone(),
            confirm: true,
        });
        let job = LiveJob {
            candidate_id: candidate.id.clone(),
            update,
            draft,
            has_artwork: self.artwork_ui.has_artwork(&candidate.id),
        };
        self.import
            .run
            .request((context, job), |(context, job)| run_live(context, job));
    }

    fn start_offline_import(&mut self, context: Arc<AppContext>) {
        let Some(plan) = self.import.plan.clone() else {
            self.import.running = false;
            return;
        };
        self.import.run.request((context, plan), |(context, plan)| {
            run_offline(context, plan)
        });
    }

    fn candidate(&self, candidate_id: &str) -> Option<ScanCandidate> {
        self.library
            .as_ref()?
            .candidates
            .iter()
            .find(|candidate| candidate.id == candidate_id)
            .cloned()
    }

    fn mark_imported_candidate(&mut self) {
        let Some(candidate_id) = self.import.candidate_id.clone() else {
            return;
        };
        let Some(library) = self.library.as_mut() else {
            return;
        };
        let Some(candidate) = library
            .candidates
            .iter_mut()
            .find(|candidate| candidate.id == candidate_id)
        else {
            return;
        };
        if candidate.status != CandidateStatus::InSteam {
            candidate.status = CandidateStatus::InSteam;
            self.library_revision = self.library_revision.wrapping_add(1);
            *self.groups_cache.borrow_mut() = None;
        }
    }

    fn start_live_shortcut_check(&mut self) -> bool {
        let Some(context) = self.context.clone() else {
            self.import.checking = false;
            self.import.error =
                Some("DeckLink cannot check Steam without its app context.".to_owned());
            return true;
        };
        let Some(status) = &self.import.status else {
            return false;
        };
        let capabilities = status.capabilities.as_ref();
        if !capabilities.is_some_and(|capabilities| capabilities.list_shortcuts) {
            self.import.checking = false;
            self.import.error =
                Some("This Steam client cannot list shortcuts for duplicate checks.".to_owned());
            return true;
        }
        self.import
            .shortcuts_load
            .request(context, |context| context.live_shortcuts());
        true
    }

    fn start_offline_plan(&mut self) -> bool {
        let Some(candidate) = self
            .import
            .candidate_id
            .as_ref()
            .and_then(|candidate_id| self.candidate(candidate_id))
        else {
            self.import.checking = false;
            self.import.error = Some("This game is no longer in the library.".to_owned());
            return true;
        };
        let Some(context) = self.context.clone() else {
            self.import.checking = false;
            self.import.error =
                Some("DeckLink cannot plan an offline import without its app context.".to_owned());
            return true;
        };
        let draft = OfflineShortcutDraft {
            name: candidate.title.clone(),
            executable: candidate.executable.clone(),
            start_dir: candidate.working_directory.clone(),
            launch_options: candidate.launch_options.clone(),
            compatibility_tool: compatibility_tool(&candidate),
            candidate_id: candidate.id.clone(),
            update_existing: self.artwork_ui.has_artwork(&candidate.id),
        };
        self.import
            .plan_load
            .request((context, vec![draft]), |(context, drafts)| {
                context.plan_offline_import(drafts)
            });
        true
    }

    pub(super) fn poll_import(&mut self) -> bool {
        let mut changed = false;

        if let Some(result) = self.import.status_load.take() {
            self.import.checking = false;
            match result {
                Ok(status) => {
                    self.import.status = Some(status.clone());
                    match status.mode {
                        SteamIntegrationMode::Live => {
                            if status.capabilities.as_ref().is_some_and(|capabilities| {
                                capabilities.add_shortcut || capabilities.update_shortcut
                            }) {
                                self.import.mode = ImportMode::Live;
                                self.import.checking = true;
                                self.start_live_shortcut_check();
                            } else {
                                self.import.mode = ImportMode::Unavailable;
                                self.import.error = Some(
                                    "This Steam client does not expose shortcut creation."
                                        .to_owned(),
                                );
                            }
                        }
                        SteamIntegrationMode::Offline => {
                            self.import.mode = ImportMode::Offline;
                            self.import.checking = true;
                            self.start_offline_plan();
                        }
                        SteamIntegrationMode::RunningDisconnected
                        | SteamIntegrationMode::Incompatible => {
                            self.import.mode = ImportMode::Unavailable;
                            self.import.error = Some(status.message.clone());
                        }
                    }
                }
                Err(error) => {
                    self.import.mode = ImportMode::Unavailable;
                    self.import.error = Some(error);
                }
            }
            changed = true;
        }

        if let Some(result) = self.import.shortcuts_load.take() {
            self.import.checking = false;
            match result {
                Ok(list) => {
                    let candidate = self
                        .import
                        .candidate_id
                        .as_ref()
                        .and_then(|candidate_id| self.candidate(candidate_id));
                    if let Some(candidate) = candidate {
                        let executable = executable_key(&candidate.executable);
                        self.import.duplicate = list
                            .shortcuts
                            .iter()
                            .find(|shortcut| executable_key(&shortcut.executable) == executable)
                            .cloned();
                        if self.import.duplicate.is_some() {
                            self.import.name_conflict = None;
                        } else {
                            let title = title_key(&candidate.title);
                            self.import.name_conflict = list
                                .shortcuts
                                .iter()
                                .find(|shortcut| title_key(&shortcut.app_name) == title)
                                .cloned();
                        }
                        if let Some(conflict) = &self.import.name_conflict {
                            self.import.error = Some(format!(
                                "Steam already has a different shortcut named {}. Rename this game in DeckLink or Steam first.",
                                conflict.app_name
                            ));
                        } else if let Some(capabilities) = self
                            .import
                            .status
                            .as_ref()
                            .and_then(|status| status.capabilities.as_ref())
                        {
                            if self.import.duplicate.is_some() && !capabilities.update_shortcut {
                                self.import.error = Some(
                                    "This Steam client cannot update an existing shortcut."
                                        .to_owned(),
                                );
                            } else if self.import.duplicate.is_none() && !capabilities.add_shortcut
                            {
                                self.import.error =
                                    Some("This Steam client cannot add a new shortcut.".to_owned());
                            }
                        }
                    }
                }
                Err(error) => self.import.error = Some(error),
            }
            changed = true;
        }

        if let Some(result) = self.import.plan_load.take() {
            self.import.checking = false;
            match result {
                Ok(plan) => {
                    self.import.plan_warnings = plan.warnings.clone();
                    self.import.plan = Some(plan);
                }
                Err(error) => self.import.error = Some(error),
            }
            changed = true;
        }

        if let Some(result) = self.import.run.take() {
            self.import.running = false;
            match result {
                Ok(run) => {
                    if let Some(library) = run.library {
                        self.set_library(library);
                    }
                    if run.outcome.verified {
                        self.mark_imported_candidate();
                    }
                    self.import.outcome = Some(run.outcome);
                }
                Err(error) => self.import.error = Some(error),
            }
            changed = true;
        }

        changed
    }
}

#[cfg(test)]
mod tests;
