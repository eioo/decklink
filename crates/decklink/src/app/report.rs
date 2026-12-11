//! Discovery report visibility and evidence disclosure state.

use rune::Tx;

use crate::app::AppState;

impl AppState {
    pub fn toggle_report(&mut self, tx: &mut Tx) {
        if self.report_open {
            self.close_report(tx);
        } else {
            self.open_report(tx);
        }
    }

    pub fn open_report(&mut self, tx: &mut Tx) {
        if self.inspector.is_open() {
            if self.inspector_dirty() {
                self.inspector.confirm_discard = true;
                return;
            }
            self.close_inspector();
        }
        self.report_open = true;
        tx.scroll_to_instant("library-shelf", 0.0, 0.0);
        tx.focus("report-close", true);
    }

    pub fn close_report(&mut self, tx: &mut Tx) {
        self.report_open = false;
        tx.return_focus("library-report", true);
    }

    pub fn toggle_report_evidence(&mut self, installation_id: &str) {
        if !self.report_evidence.remove(installation_id) {
            self.report_evidence.insert(installation_id.to_owned());
        }
    }
}
