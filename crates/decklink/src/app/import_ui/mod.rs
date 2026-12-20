//! One-game live or offline Steam import review.
//!
//! The dialog checks the live client first. A running Steam client creates or
//! updates the shortcut through its API and then applies saved artwork; a
//! closed client plans and applies `shortcuts.vdf` and compatibility mappings
//! with verified backups. Both paths reload the library after a successful write.

use std::sync::Arc;

use rune::Latest;

mod close;
mod poll;
mod worker;

use self::worker::{compatibility_tool, live_draft, run_live, run_offline};

use super::AppState;
use crate::app::stream_job::StreamJob;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::services::context::AppContext;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::lifecycle::SteamLifecycleOutcome;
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
    pub closing: bool,
    pub reopening: bool,
    pub reopened: bool,
    pub reopen_error: Option<String>,
    closed_steam: bool,
    auto_run: bool,
    job: StreamJob<ImportRun, ()>,
    status_load: Latest<Result<SteamLiveStatus, String>>,
    shortcuts_load: Latest<Result<LiveShortcutList, String>>,
    plan_load: Latest<Result<OfflineImportPlan, String>>,
    close: Latest<Result<SteamLifecycleOutcome, String>>,
    reopen: Latest<Result<(), String>>,
}

impl ImportUi {
    pub fn set_waker(&mut self, waker: rune::Waker) {
        self.job.set_waker(waker.clone());
        self.status_load.set_waker(waker.clone());
        self.shortcuts_load.set_waker(waker.clone());
        self.plan_load.set_waker(waker.clone());
        self.close.set_waker(waker.clone());
        self.reopen.set_waker(waker);
    }

    fn reset(&mut self) {
        let waker = self.job.waker();
        *self = Self::default();
        if let Some(waker) = waker {
            self.set_waker(waker);
        }
    }

    pub fn busy(&self) -> bool {
        self.running || self.closing || self.reopening || self.closed_steam || self.auto_run
    }

    pub fn can_close_steam(&self) -> bool {
        self.open
            && !self.busy()
            && !self.checking
            && self.outcome.is_none()
            && self.mode == ImportMode::Unavailable
            && self
                .status
                .as_ref()
                .is_some_and(|status| status.steam_running)
    }

    pub fn can_run(&self) -> bool {
        if !self.open
            || self.running
            || self.closing
            || self.reopening
            || self.checking
            || self.error.is_some()
        {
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
        if !self.can_open_overlay(crate::app::overlays::Overlay::Import) {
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
        if !self.can_close_overlay(crate::app::overlays::Overlay::Import) {
            return;
        }
        self.import.reset();
        tx.return_focus("inspector-primary", true);
    }

    pub fn check_import_status(&mut self) {
        if self.import.busy() {
            return;
        }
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
        self.import.closing = false;
        self.import.closed_steam = false;
        self.import.reopening = false;
        self.import.reopened = false;
        self.import.reopen_error = None;
        self.import.auto_run = false;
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
            self.import.error = Some(if self.import.updates_existing() {
                "DeckLink cannot update without its app context.".to_owned()
            } else {
                "DeckLink cannot import without its app context.".to_owned()
            });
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
        self.import.job.begin(move |_, _, _| run_live(context, job));
    }

    fn start_offline_import(&mut self, context: Arc<AppContext>) {
        let Some(plan) = self.import.plan.clone() else {
            self.import.running = false;
            return;
        };
        self.import
            .job
            .begin(move |_, _, _| run_offline(context, plan));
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
        self.mark_candidate_imported(&candidate_id);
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
            self.import.error = Some(if self.import.updates_existing() {
                "DeckLink cannot plan an offline update without its app context.".to_owned()
            } else {
                "DeckLink cannot plan an offline import without its app context.".to_owned()
            });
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
}

#[cfg(test)]
mod tests;
