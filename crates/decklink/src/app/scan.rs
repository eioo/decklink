//! Scan start, polling and completion application.

use crate::app::AppState;
use crate::services::discovery::scan::{ScanJobState, ScanJobView};

impl AppState {
    pub(super) fn maybe_start_scan(&mut self) {
        if self.scan_started || self.scan.is_some() {
            return;
        }
        let Some(ctx) = self.context.clone() else {
            return;
        };
        let Some(roots) = self.roots.value() else {
            return;
        };
        if roots.is_empty() {
            return;
        }
        self.scan_started = true;
        match ctx.start_scan() {
            Ok(job) => {
                self.scan_error = None;
                self.scan_notice = Some("Scanning approved folders".to_owned());
                self.scan = Some(job);
            }
            Err(error) => self.scan_error = Some(error),
        }
    }

    pub(super) fn poll_scan(&mut self) -> bool {
        let Some(ctx) = self.context.clone() else {
            return false;
        };
        let Some(job_id) = self.scan.as_ref().map(|job| job.job_id.clone()) else {
            return false;
        };
        let Ok(job) = ctx.scan_status(job_id) else {
            return false;
        };
        let done = job.state != ScanJobState::Running;
        let outcome = job.clone();
        self.scan = Some(job);
        if done {
            self.scan = None;
            self.apply_scan_outcome(&outcome);
            self.library_load.begin(move || ctx.library());
            self.library_loading = true;
        }
        true
    }

    pub(super) fn apply_scan_outcome(&mut self, job: &ScanJobView) {
        match job.state {
            ScanJobState::Running => {}
            ScanJobState::Completed => {
                self.scan_notice = None;
                self.scan_error = None;
            }
            ScanJobState::Cancelled => {
                self.scan_notice = Some("Scan cancelled.".to_owned());
                self.scan_error = None;
            }
            ScanJobState::Failed => {
                self.scan_notice = None;
                self.scan_error = Some(
                    job.error
                        .clone()
                        .unwrap_or_else(|| "The scan failed.".to_owned()),
                );
            }
        }
    }
}
