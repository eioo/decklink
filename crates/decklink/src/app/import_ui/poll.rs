use super::*;

impl AppState {
    pub(crate) fn poll_import(&mut self) -> bool {
        let mut changed = false;

        if let Some(result) = self.import.close.take() {
            self.import.closing = false;
            match result {
                Ok(outcome) => {
                    self.import.closed_steam = outcome.was_running;
                    self.refresh_steam_live();
                    self.finish_offline_close();
                }
                Err(error) => {
                    self.import.mode = ImportMode::Unavailable;
                    self.import.error = Some(error);
                }
            }
            changed = true;
        }

        if let Some(result) = self.import.reopen.take() {
            self.import.reopening = false;
            match result {
                Ok(()) => {
                    self.import.reopened = true;
                    self.import.reopen_error = None;
                    self.refresh_steam_live();
                }
                Err(error) => self.import.reopen_error = Some(error),
            }
            changed = true;
        }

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
                    if self.import.auto_run {
                        self.import.auto_run = false;
                        if self.import.can_run() {
                            self.run_import();
                        } else {
                            self.reopen_import_steam_after_import();
                        }
                    }
                }
                Err(error) => {
                    self.import.error = Some(error);
                    self.import.auto_run = false;
                    self.reopen_import_steam_after_import();
                }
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
                    self.reopen_import_steam_after_import();
                }
                Err(error) => {
                    self.import.error = Some(error);
                    self.reopen_import_steam_after_import();
                }
            }
            changed = true;
        }

        changed
    }
}
