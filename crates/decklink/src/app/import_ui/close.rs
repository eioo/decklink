//! Graceful Steam close/reopen around a single offline import.

use super::{AppState, ImportMode};

impl AppState {
    pub fn begin_import_close_steam(&mut self) {
        if self.import.can_close_steam() {
            self.import.close_confirm = true;
        }
    }

    pub fn cancel_import_close_steam(&mut self) {
        self.import.close_confirm = false;
    }

    pub fn start_import_close_steam(&mut self) {
        if !self.import.close_confirm {
            return;
        }
        self.import.close_confirm = false;
        let Some(context) = self.context.clone() else {
            self.import.error =
                Some("DeckLink cannot close Steam without its app context.".to_owned());
            return;
        };
        self.import.checking = false;
        self.import.closing = true;
        self.import.error = None;
        self.import.plan = None;
        self.import.plan_warnings.clear();
        self.import.outcome = None;
        self.import.auto_run = false;
        self.import.closed_steam = false;
        self.import.reopened = false;
        self.import.reopen_error = None;
        self.import
            .close
            .request(context, |context| context.close_steam());
    }

    pub(super) fn reopen_import_steam_after_import(&mut self) {
        if !self.import.closed_steam || self.import.reopening || self.import.reopened {
            return;
        }
        self.import.closed_steam = false;
        let Some(context) = self.context.clone() else {
            self.import.reopen_error =
                Some("DeckLink cannot reopen Steam without its app context.".to_owned());
            return;
        };
        self.import.reopening = true;
        self.import.reopen_error = None;
        self.import
            .reopen
            .request(context, |context| context.launch_steam());
    }

    pub(super) fn finish_offline_close(&mut self) {
        self.import.mode = ImportMode::Offline;
        self.import.status = None;
        self.import.error = None;
        self.import.checking = true;
        self.import.auto_run = true;
        let started = self.start_offline_plan();
        if !started || self.import.error.is_some() {
            self.import.auto_run = false;
            self.import.checking = false;
            self.reopen_import_steam_after_import();
        }
    }
}
