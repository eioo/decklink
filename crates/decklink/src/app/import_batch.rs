//! Multi-game live or offline Steam import review.
//!
//! The header action reviews every eligible game in one dialog. Live imports
//! list shortcuts once, then create or update each shortcut through Steam and
//! apply saved artwork; offline imports plan every draft and apply one verified
//! transaction covering `shortcuts.vdf` and any compatibility mappings.

use rune::Latest;

mod poll;
mod review;
mod worker;

use self::worker::{BatchItemResult, BatchRun};

use super::import_ui::ImportMode;
use crate::app::stream_job::StreamJob;
use crate::discovery::candidate::ScanCandidate;
use crate::steam::lifecycle::SteamLifecycleOutcome;
use crate::steam::live::models::{LiveShortcut, LiveShortcutList, SteamLiveStatus};
use crate::steam::offline_import::OfflineImportPlan;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchRowState {
    Ready,
    Update,
    Conflict,
    Skipped,
    Running,
    Added,
    Updated,
    Failed,
}

#[derive(Clone, Debug)]
pub struct BatchRow {
    pub candidate: ScanCandidate,
    pub state: BatchRowState,
    pub label: Option<String>,
    pub detail: String,
    pub warned: bool,
    pub duplicate: Option<LiveShortcut>,
}

impl BatchRow {
    fn ready(candidate: ScanCandidate) -> Self {
        Self {
            candidate,
            state: BatchRowState::Ready,
            label: None,
            detail: String::new(),
            warned: false,
            duplicate: None,
        }
    }

    fn reset(&mut self) {
        self.state = BatchRowState::Ready;
        self.label = None;
        self.detail.clear();
        self.warned = false;
        self.duplicate = None;
    }

    pub fn actionable(&self) -> bool {
        matches!(self.state, BatchRowState::Ready | BatchRowState::Update)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BatchOutcome {
    pub added: usize,
    pub updated: usize,
    pub failed: usize,
    pub skipped: usize,
    pub warnings: Vec<String>,
}

#[derive(Default)]
pub struct BatchImportState {
    pub open: bool,
    pub mode: ImportMode,
    pub status: Option<SteamLiveStatus>,
    pub checking: bool,
    pub rows: Vec<BatchRow>,
    pub plan: Option<OfflineImportPlan>,
    pub plan_warnings: Vec<String>,
    pub running: bool,
    pub done: bool,
    pub error: Option<String>,
    pub outcome: Option<BatchOutcome>,
    pub total: usize,
    pub finished: usize,
    pub closing: bool,
    pub reopening: bool,
    pub reopened: bool,
    pub reopen_error: Option<String>,
    closed_steam: bool,
    auto_run: bool,
    run_warnings: Vec<String>,
    applied_results: usize,
    job: StreamJob<BatchRun, BatchItemResult>,
    status_load: Latest<Result<SteamLiveStatus, String>>,
    shortcuts_load: Latest<Result<LiveShortcutList, String>>,
    plan_load: Latest<Result<OfflineImportPlan, String>>,
    close: Latest<Result<SteamLifecycleOutcome, String>>,
    reopen: Latest<Result<(), String>>,
}

impl BatchImportState {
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

    pub fn additions(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| row.state == BatchRowState::Ready)
            .count()
    }

    pub fn updates(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| row.state == BatchRowState::Update)
            .count()
    }

    pub fn actionable_count(&self) -> usize {
        self.rows.iter().filter(|row| row.actionable()).count()
    }

    pub fn updates_existing(&self) -> bool {
        self.updates() > 0
    }

    pub fn only_updates(&self) -> bool {
        if let Some(outcome) = &self.outcome {
            return outcome.added == 0 && outcome.updated > 0;
        }
        if let Some(plan) = &self.plan {
            return plan.shortcuts.is_empty() && !plan.updates.is_empty();
        }
        let has_update = self.rows.iter().any(|row| {
            row.duplicate.is_some()
                || matches!(row.state, BatchRowState::Update | BatchRowState::Updated)
        });
        let has_addition = self.rows.iter().any(|row| {
            row.duplicate.is_none()
                && !matches!(row.state, BatchRowState::Update | BatchRowState::Updated)
        });
        has_update && !has_addition
    }

    pub fn busy(&self) -> bool {
        self.running || self.closing || self.reopening || self.closed_steam || self.auto_run
    }

    pub fn can_run(&self) -> bool {
        if !self.open
            || self.running
            || self.closing
            || self.reopening
            || self.checking
            || self.done
            || self.error.is_some()
        {
            return false;
        }
        self.actionable_count() > 0 && matches!(self.mode, ImportMode::Live | ImportMode::Offline)
    }

    pub fn can_close_steam(&self) -> bool {
        self.open
            && !self.busy()
            && !self.checking
            && !self.done
            && self.mode == ImportMode::Unavailable
            && self
                .status
                .as_ref()
                .is_some_and(|status| status.steam_running)
    }

    pub fn failed_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| row.state == BatchRowState::Failed)
            .count()
    }
}

#[cfg(test)]
mod tests;
