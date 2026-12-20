use std::collections::HashSet;

use super::worker::{BatchLiveJob, live_draft, run_live_batch, run_offline_batch};
use super::{BatchRow, BatchRowState};
use crate::app::AppState;
use crate::app::import_ui::ImportMode;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::steam::identity::{executable_key, title_key};
use crate::steam::live::models::{LiveShortcutList, LiveShortcutUpdate};
use crate::steam::offline_import::{OfflineImportPlan, OfflineShortcutDraft, SkipReason};

impl AppState {
    /// Eligible games for the header bulk action. Selection mode uses the whole
    /// selection, including games hidden by the current filters; browsing uses
    /// the eligible games that are currently shown.
    pub fn review_import_targets(&self) -> Vec<ScanCandidate> {
        let Some(library) = &self.library else {
            return Vec::new();
        };
        if self.selection_mode {
            let mut targets: Vec<ScanCandidate> = library
                .candidates
                .iter()
                .filter(|candidate| {
                    candidate.status == CandidateStatus::Discovered
                        && self.selected.contains(&candidate.id)
                })
                .cloned()
                .collect();
            targets.sort_by(|left, right| {
                left.title
                    .to_lowercase()
                    .cmp(&right.title.to_lowercase())
                    .then_with(|| left.id.cmp(&right.id))
            });
            targets
        } else {
            let ids = self.visible_selectable_ids();
            let mut seen = HashSet::new();
            ids.into_iter()
                .filter(|id| seen.insert(id.clone()))
                .filter_map(|id| {
                    library
                        .candidates
                        .iter()
                        .find(|candidate| candidate.id == id)
                        .cloned()
                })
                .collect()
        }
    }

    pub fn review_import_count(&self) -> usize {
        let Some(library) = &self.library else {
            return 0;
        };
        if self.selection_mode {
            library
                .candidates
                .iter()
                .filter(|candidate| {
                    candidate.status == CandidateStatus::Discovered
                        && self.selected.contains(&candidate.id)
                })
                .count()
        } else {
            self.visible_selectable_ids().len()
        }
    }

    pub fn open_batch_import_review(&mut self) {
        if !self.can_open_overlay(crate::app::overlays::Overlay::BatchImport) {
            return;
        }
        let targets = self.review_import_targets();
        if targets.is_empty() {
            return;
        }
        self.batch.reset();
        self.batch.open = true;
        self.batch.rows = targets.into_iter().map(BatchRow::ready).collect();
        self.check_batch_import();
    }

    pub fn close_batch_import(&mut self, tx: &mut rune::Tx) {
        if !self.can_close_overlay(crate::app::overlays::Overlay::BatchImport) {
            return;
        }
        self.batch.reset();
        tx.return_focus("review-import", true);
    }

    pub fn start_batch_close_steam(&mut self) {
        if !self.batch.can_close_steam() {
            return;
        }
        let Some(context) = self.context.clone() else {
            self.batch.error =
                Some("DeckLink cannot close Steam without its app context.".to_owned());
            return;
        };
        self.batch.checking = false;
        self.batch.closing = true;
        self.batch.error = None;
        self.batch.plan = None;
        self.batch.plan_warnings.clear();
        self.batch.run_warnings.clear();
        self.batch.done = false;
        self.batch.outcome = None;
        self.batch.total = 0;
        self.batch.finished = 0;
        self.batch.applied_results = 0;
        self.batch.job.reset();
        self.batch.auto_run = false;
        self.batch.closed_steam = false;
        self.batch.reopened = false;
        self.batch.reopen_error = None;
        self.batch
            .close
            .request(context, |context| context.close_steam());
    }

    pub fn check_batch_import(&mut self) {
        if !self.batch.open || self.batch.busy() {
            return;
        }
        for row in &mut self.batch.rows {
            row.reset();
        }
        self.batch.mode = ImportMode::Checking;
        self.batch.checking = true;
        self.batch.running = false;
        self.batch.done = false;
        self.batch.error = None;
        self.batch.status = None;
        self.batch.plan = None;
        self.batch.plan_warnings.clear();
        self.batch.run_warnings.clear();
        self.batch.outcome = None;
        self.batch.closing = false;
        self.batch.closed_steam = false;
        self.batch.reopening = false;
        self.batch.reopened = false;
        self.batch.reopen_error = None;
        self.batch.auto_run = false;
        self.batch.job.reset();
        let Some(context) = self.context.clone() else {
            self.batch.mode = ImportMode::Unavailable;
            self.batch.checking = false;
            let error = "DeckLink cannot check Steam without its app context.".to_owned();
            self.mark_batch_rows_unavailable();
            self.batch.error = Some(error);
            return;
        };
        self.batch
            .status_load
            .request(context, |context| context.steam_live_status());
    }

    pub fn run_batch_import(&mut self) {
        if !self.batch.can_run() {
            return;
        }
        let Some(context) = self.context.clone() else {
            self.batch.error = Some(if self.batch.only_updates() {
                "DeckLink cannot update without its app context.".to_owned()
            } else {
                "DeckLink cannot import without its app context.".to_owned()
            });
            return;
        };
        self.batch.running = true;
        self.batch.error = None;
        self.batch.outcome = None;
        self.batch.done = false;
        self.batch.total = self.batch.actionable_count();
        self.batch.finished = 0;
        self.batch.run_warnings.clear();
        self.batch.applied_results = 0;
        for row in &mut self.batch.rows {
            if row.actionable() {
                row.state = BatchRowState::Running;
                row.detail.clear();
            }
        }
        match self.batch.mode {
            ImportMode::Live => {
                let jobs: Vec<BatchLiveJob> = self
                    .batch
                    .rows
                    .iter()
                    .filter(|row| row.state == BatchRowState::Running)
                    .map(|row| {
                        let draft = live_draft(&row.candidate);
                        let update = row.duplicate.as_ref().map(|shortcut| LiveShortcutUpdate {
                            app_id: shortcut.app_id,
                            expected_name: shortcut.app_name.clone(),
                            name: draft.name.clone(),
                            executable: draft.executable.clone(),
                            start_dir: draft.start_dir.clone(),
                            launch_options: draft.launch_options.clone(),
                            compatibility_tool: draft.compatibility_tool.clone(),
                            confirm: true,
                        });
                        BatchLiveJob {
                            candidate_id: row.candidate.id.clone(),
                            update,
                            draft,
                            has_artwork: self.artwork_ui.has_artwork(&row.candidate.id),
                        }
                    })
                    .collect();
                if jobs.is_empty() {
                    self.batch.running = false;
                    self.batch.error = Some(if self.batch.only_updates() {
                        "No games are ready to update.".to_owned()
                    } else {
                        "No games are ready to import.".to_owned()
                    });
                    return;
                }
                self.batch.job.begin(move |progress, results, waker| {
                    run_live_batch(context, jobs, progress, results, waker)
                });
            }
            ImportMode::Offline => {
                let Some(plan) = self.batch.plan.clone() else {
                    self.batch.running = false;
                    self.batch.error = Some(if self.batch.only_updates() {
                        "The offline update plan is missing.".to_owned()
                    } else {
                        "The offline import plan is missing.".to_owned()
                    });
                    return;
                };
                self.batch
                    .job
                    .begin(move |_, _, _| run_offline_batch(context, plan));
            }
            ImportMode::Checking | ImportMode::Unavailable => {
                self.batch.running = false;
            }
        }
    }

    pub(super) fn start_batch_shortcut_check(&mut self) -> bool {
        let Some(context) = self.context.clone() else {
            self.batch.checking = false;
            let error = "DeckLink cannot check Steam without its app context.".to_owned();
            self.mark_batch_rows_unavailable();
            self.batch.error = Some(error);
            return true;
        };
        let Some(status) = &self.batch.status else {
            return false;
        };
        if !status
            .capabilities
            .as_ref()
            .is_some_and(|capabilities| capabilities.list_shortcuts)
        {
            self.batch.checking = false;
            let error = "This Steam client cannot list shortcuts for duplicate checks.".to_owned();
            self.mark_batch_rows_unavailable();
            self.batch.error = Some(error);
            return true;
        }
        self.batch
            .shortcuts_load
            .request(context, |context| context.live_shortcuts());
        true
    }

    pub(super) fn start_batch_offline_plan(&mut self) -> bool {
        let Some(context) = self.context.clone() else {
            self.batch.checking = false;
            let error = if self.batch.only_updates() {
                "DeckLink cannot plan an offline update without its app context.".to_owned()
            } else {
                "DeckLink cannot plan an offline import without its app context.".to_owned()
            };
            self.mark_batch_rows_unavailable();
            self.batch.error = Some(error);
            return true;
        };
        let drafts: Vec<OfflineShortcutDraft> = self
            .batch
            .rows
            .iter()
            .map(|row| OfflineShortcutDraft {
                name: row.candidate.title.clone(),
                executable: row.candidate.executable.clone(),
                start_dir: row.candidate.working_directory.clone(),
                launch_options: row.candidate.launch_options.clone(),
                compatibility_tool: compatibility_tool(&row.candidate),
                candidate_id: row.candidate.id.clone(),
                update_existing: self.artwork_ui.has_artwork(&row.candidate.id),
            })
            .collect();
        if drafts.is_empty() {
            self.batch.checking = false;
            let error = "No games are ready to plan.".to_owned();
            self.mark_batch_rows_unavailable();
            self.batch.error = Some(error);
            return true;
        }
        self.batch
            .plan_load
            .request((context, drafts), |(context, drafts)| {
                context.plan_offline_import(drafts)
            });
        true
    }

    pub(super) fn mark_batch_rows_unavailable(&mut self) {
        for row in &mut self.batch.rows {
            row.state = BatchRowState::Conflict;
            row.label = Some("Not ready".to_owned());
            row.detail.clear();
        }
    }

    pub(super) fn reopen_steam_after_import(&mut self) {
        if !self.batch.closed_steam || self.batch.reopening || self.batch.reopened {
            return;
        }
        self.batch.closed_steam = false;
        let Some(context) = self.context.clone() else {
            self.batch.reopen_error =
                Some("DeckLink cannot reopen Steam without its app context.".to_owned());
            return;
        };
        self.batch.reopening = true;
        self.batch.reopen_error = None;
        self.batch
            .reopen
            .request(context, |context| context.launch_steam());
    }

    pub(super) fn apply_live_shortcuts(&mut self, list: &LiveShortcutList) {
        let capabilities = self
            .batch
            .status
            .as_ref()
            .and_then(|status| status.capabilities.as_ref());
        let can_add = capabilities.is_some_and(|capabilities| capabilities.add_shortcut);
        let can_update = capabilities.is_some_and(|capabilities| capabilities.update_shortcut);
        let mut seen_executables = HashSet::new();
        let mut seen_titles = HashSet::new();
        for row in &mut self.batch.rows {
            row.reset();
            let executable = executable_key(&row.candidate.executable);
            let title = title_key(&row.candidate.title);
            if !seen_executables.insert(executable.clone()) {
                row.state = BatchRowState::Conflict;
                row.label = Some("Shortcut conflict".to_owned());
                row.detail = "Another game in this batch uses the same executable.".to_owned();
                continue;
            }
            if !seen_titles.insert(title.clone()) {
                row.state = BatchRowState::Conflict;
                row.label = Some("Shortcut conflict".to_owned());
                row.detail = "Another game in this batch uses the same name.".to_owned();
                continue;
            }
            if let Some(shortcut) = list
                .shortcuts
                .iter()
                .find(|shortcut| executable_key(&shortcut.executable) == executable)
            {
                row.duplicate = Some(shortcut.clone());
                if can_update {
                    row.state = BatchRowState::Update;
                } else {
                    row.state = BatchRowState::Conflict;
                    row.label = Some("Not ready".to_owned());
                    row.detail = "This Steam client cannot update an existing shortcut.".to_owned();
                }
                continue;
            }
            if let Some(conflict) = list
                .shortcuts
                .iter()
                .find(|shortcut| title_key(&shortcut.app_name) == title)
            {
                row.state = BatchRowState::Conflict;
                row.label = Some("Name already in Steam".to_owned());
                row.detail = format!(
                    "Steam already has a different shortcut named {}.",
                    conflict.app_name
                );
            } else if can_add {
                row.state = BatchRowState::Ready;
            } else {
                row.state = BatchRowState::Conflict;
                row.label = Some("Not ready".to_owned());
                row.detail = "This Steam client cannot add a new shortcut.".to_owned();
            }
        }
    }

    pub(super) fn apply_offline_plan(&mut self, plan: OfflineImportPlan) {
        let updating = plan.shortcuts.is_empty() && !plan.updates.is_empty();
        for row in &mut self.batch.rows {
            row.reset();
            row.state = BatchRowState::Skipped;
            row.label = Some("Not included in the plan".to_owned());
            row.detail = "Not included in the offline plan.".to_owned();
        }
        for shortcut in &plan.shortcuts {
            if let Some(row) = find_plan_row(
                &mut self.batch.rows,
                shortcut.candidate_id.as_str(),
                &shortcut.executable,
                &shortcut.name,
            ) {
                row.state = BatchRowState::Ready;
                row.label = None;
                row.detail.clear();
            }
        }
        for update in &plan.updates {
            if let Some(row) = find_plan_row(
                &mut self.batch.rows,
                update.candidate_id.as_str(),
                &update.executable,
                &update.name,
            ) {
                row.state = BatchRowState::Update;
                row.label = None;
                row.detail.clear();
            }
        }
        for skipped in &plan.skipped {
            if let Some(row) =
                find_plan_row(&mut self.batch.rows, "", &skipped.executable, &skipped.name)
            {
                row.state = BatchRowState::Skipped;
                row.label = Some(skip_label(skipped.reason).to_owned());
                row.detail = skip_explanation(skipped.reason, updating).to_owned();
            }
        }
        self.batch.plan_warnings = plan.warnings.clone();
        self.batch.plan = Some(plan);
        if self.batch.actionable_count() == 0 && self.batch.error.is_none() {
            self.batch.error = Some(if self.batch.only_updates() {
                "No games can be updated with the current shortcuts file.".to_owned()
            } else {
                "No games can be imported with the current shortcuts file.".to_owned()
            });
        }
    }
}

fn find_plan_row<'a>(
    rows: &'a mut [BatchRow],
    candidate_id: &str,
    executable: &str,
    name: &str,
) -> Option<&'a mut BatchRow> {
    let executable = executable_key(executable);
    let name = title_key(name);
    rows.iter_mut().find(|row| {
        (!candidate_id.is_empty() && row.candidate.id == candidate_id)
            || executable_key(&row.candidate.executable) == executable
            || title_key(&row.candidate.title) == name
    })
}

fn compatibility_tool(candidate: &ScanCandidate) -> String {
    if candidate.kind == crate::discovery::executable::ExecutableKind::WindowsPe {
        candidate.compatibility_tool.clone().unwrap_or_default()
    } else {
        String::new()
    }
}

pub fn skip_label(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::AlreadyInSteam => "Already in Steam",
        SkipReason::NameConflict => "Name already in Steam",
        SkipReason::AppIdCollision => "Shortcut conflict",
        SkipReason::DuplicateInPlan => "Duplicate in plan",
    }
}

fn skip_explanation(reason: SkipReason, updating: bool) -> &'static str {
    match reason {
        SkipReason::AlreadyInSteam => {
            "An existing shortcut with the same executable is queued for update."
        }
        SkipReason::NameConflict => "Another Steam shortcut already uses this name.",
        SkipReason::AppIdCollision => "Steam assigned a conflicting App ID.",
        SkipReason::DuplicateInPlan => {
            if updating {
                "Another item in this update uses the same target."
            } else {
                "Another item in this import uses the same target."
            }
        }
    }
}
