use std::sync::atomic::Ordering;

use super::worker::BatchItemResult;
use super::{BatchOutcome, BatchRowState};
use crate::app::AppState;
use crate::app::import_ui::ImportMode;
use crate::steam::live::models::SteamIntegrationMode;

impl AppState {
    pub(super) fn record_batch_item(&mut self, item: BatchItemResult) {
        let title = self
            .batch
            .rows
            .iter()
            .find(|row| row.candidate.id == item.candidate_id)
            .map(|row| row.candidate.title.clone())
            .unwrap_or_else(|| item.candidate_id.clone());
        let mut warnings = item.warnings.clone();
        if !item.verified && warnings.is_empty() {
            warnings.push("Steam did not confirm the written shortcut.".to_owned());
        }
        for warning in &warnings {
            let warning = format!("{title}: {warning}");
            if !self
                .batch
                .run_warnings
                .iter()
                .any(|value| value == &warning)
            {
                self.batch.run_warnings.push(warning);
            }
        }
        if let Some(row) = self
            .batch
            .rows
            .iter_mut()
            .find(|row| row.candidate.id == item.candidate_id)
        {
            if let Some(error) = item.error {
                row.state = BatchRowState::Failed;
                row.label = None;
                row.detail = error;
                row.warned = false;
            } else {
                row.state = if item.updated {
                    BatchRowState::Updated
                } else {
                    BatchRowState::Added
                };
                row.label = None;
                row.detail.clear();
                row.warned = !warnings.is_empty();
            }
        }
        if item.verified {
            self.mark_candidate_imported(&item.candidate_id);
            self.selected.remove(&item.candidate_id);
        }
        self.batch.finished = self.batch.finished.saturating_add(1);
    }

    fn apply_batch_results(&mut self) -> bool {
        let Some(results) = self.batch.results.clone() else {
            return false;
        };
        let pending: Vec<BatchItemResult> = {
            let results = results.lock().unwrap_or_else(|error| error.into_inner());
            if results.len() <= self.batch.applied_results {
                return false;
            }
            let pending = results[self.batch.applied_results..].to_vec();
            self.batch.applied_results = results.len();
            pending
        };
        for item in pending {
            self.record_batch_item(item);
        }
        true
    }

    pub(crate) fn poll_batch_import(&mut self) -> bool {
        let mut changed = false;
        changed |= self.apply_batch_results();

        if let Some(result) = self.batch.close.take() {
            self.batch.closing = false;
            match result {
                Ok(outcome) => {
                    self.batch.closed_steam = outcome.was_running;
                    self.refresh_steam_live();
                    self.batch.mode = ImportMode::Offline;
                    self.batch.status = None;
                    self.batch.error = None;
                    self.batch.checking = true;
                    self.batch.auto_run = true;
                    let started = self.start_batch_offline_plan();
                    if !started || self.batch.error.is_some() {
                        self.batch.auto_run = false;
                        self.batch.checking = false;
                        self.reopen_steam_after_import();
                    }
                }
                Err(error) => {
                    self.batch.mode = ImportMode::Unavailable;
                    self.mark_batch_rows_unavailable(&error);
                    self.batch.error = Some(error);
                }
            }
            changed = true;
        }

        if let Some(result) = self.batch.reopen.take() {
            self.batch.reopening = false;
            match result {
                Ok(()) => {
                    self.batch.reopened = true;
                    self.batch.reopen_error = None;
                    self.refresh_steam_live();
                }
                Err(error) => self.batch.reopen_error = Some(error),
            }
            changed = true;
        }

        if let Some(result) = self.batch.status_load.take() {
            self.batch.checking = false;
            match result {
                Ok(status) => {
                    self.batch.status = Some(status.clone());
                    match status.mode {
                        SteamIntegrationMode::Live => {
                            let capabilities = status.capabilities.as_ref();
                            if capabilities.is_some_and(|capabilities| {
                                capabilities.list_shortcuts
                                    && (capabilities.add_shortcut || capabilities.update_shortcut)
                            }) {
                                self.batch.mode = ImportMode::Live;
                                self.batch.checking = true;
                                self.start_batch_shortcut_check();
                            } else {
                                self.batch.mode = ImportMode::Unavailable;
                                let error = "This Steam client does not expose shortcut creation."
                                    .to_owned();
                                self.mark_batch_rows_unavailable(&error);
                                self.batch.error = Some(error);
                            }
                        }
                        SteamIntegrationMode::Offline => {
                            self.batch.mode = ImportMode::Offline;
                            self.batch.checking = true;
                            self.start_batch_offline_plan();
                        }
                        SteamIntegrationMode::RunningDisconnected
                        | SteamIntegrationMode::Incompatible => {
                            self.batch.mode = ImportMode::Unavailable;
                            self.mark_batch_rows_unavailable(&status.message);
                            self.batch.error = Some(status.message.clone());
                        }
                    }
                }
                Err(error) => {
                    self.batch.mode = ImportMode::Unavailable;
                    self.mark_batch_rows_unavailable(&error);
                    self.batch.error = Some(error);
                }
            }
            changed = true;
        }

        if let Some(result) = self.batch.shortcuts_load.take() {
            self.batch.checking = false;
            match result {
                Ok(list) => self.apply_live_shortcuts(&list),
                Err(error) => {
                    self.mark_batch_rows_unavailable(&error);
                    self.batch.error = Some(error);
                }
            }
            changed = true;
        }

        if let Some(result) = self.batch.plan_load.take() {
            self.batch.checking = false;
            match result {
                Ok(plan) => {
                    self.apply_offline_plan(plan);
                    if self.batch.auto_run {
                        self.batch.auto_run = false;
                        if self.batch.can_run() {
                            self.run_batch_import();
                        } else {
                            self.reopen_steam_after_import();
                        }
                    }
                }
                Err(error) => {
                    self.mark_batch_rows_unavailable(&error);
                    self.batch.error = Some(error);
                    self.batch.auto_run = false;
                    self.reopen_steam_after_import();
                }
            }
            changed = true;
        }

        if let Some(result) = self.batch.run.take() {
            self.batch.running = false;
            match result {
                Ok(run) => {
                    self.apply_batch_results();
                    if let Some(library) = run.library {
                        self.set_library(library);
                    }
                    for item in run.items {
                        self.record_batch_item(item);
                    }
                    for row in &mut self.batch.rows {
                        if row.state == BatchRowState::Running {
                            row.state = BatchRowState::Failed;
                            row.label = None;
                            row.detail = "Steam did not confirm this shortcut.".to_owned();
                        }
                    }
                    let mut warnings = self.batch.plan_warnings.clone();
                    for warning in self.batch.run_warnings.clone() {
                        if !warnings.contains(&warning) {
                            warnings.push(warning);
                        }
                    }
                    for warning in run.warnings {
                        if !warnings.contains(&warning) {
                            warnings.push(warning);
                        }
                    }
                    let outcome = BatchOutcome {
                        added: self
                            .batch
                            .rows
                            .iter()
                            .filter(|row| row.state == BatchRowState::Added)
                            .count(),
                        updated: self
                            .batch
                            .rows
                            .iter()
                            .filter(|row| row.state == BatchRowState::Updated)
                            .count(),
                        failed: self.batch.failed_count(),
                        skipped: self
                            .batch
                            .rows
                            .iter()
                            .filter(|row| {
                                matches!(
                                    row.state,
                                    BatchRowState::Skipped | BatchRowState::Conflict
                                )
                            })
                            .count(),
                        warnings,
                    };
                    self.batch.done = true;
                    self.batch.outcome = Some(outcome);
                    self.batch.progress = None;
                    self.batch.results = None;
                    self.reopen_steam_after_import();
                }
                Err(error) => {
                    for row in &mut self.batch.rows {
                        if row.state == BatchRowState::Running {
                            row.state = BatchRowState::Failed;
                            row.label = None;
                            row.detail = "Import did not start.".to_owned();
                        }
                    }
                    self.batch.error = Some(error);
                    self.batch.progress = None;
                    self.batch.results = None;
                    self.batch.run_warnings.clear();
                    self.reopen_steam_after_import();
                }
            }
            changed = true;
        }

        if let Some(progress) = &self.batch.progress {
            let progress = progress.load(Ordering::SeqCst);
            if progress != self.batch.finished && self.apply_batch_results() {
                changed = true;
            }
        }

        changed
    }
}
