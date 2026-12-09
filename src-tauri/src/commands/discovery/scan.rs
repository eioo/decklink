//! Scan job commands and in-memory job records.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::discovery::scanner::{DiscoverySnapshot, ScanProgress, scan_roots};
use crate::storage::scan_roots::{ScanRoot, validate_scan_root};

use super::{DiscoveryState, home_directory, load_roots, lock_snapshot, save_cached_snapshot};

static NEXT_SCAN_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ScanJobState {
    Running,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanJobView {
    pub job_id: String,
    pub state: ScanJobState,
    pub progress: ScanProgress,
    pub snapshot: Option<DiscoverySnapshot>,
    pub error: Option<String>,
}

pub(super) struct ScanJobRecord {
    pub(super) sequence: u64,
    cancel: Arc<AtomicBool>,
    state: ScanJobState,
    progress: ScanProgress,
    pub(super) snapshot: Option<DiscoverySnapshot>,
    error: Option<String>,
}

impl ScanJobRecord {
    fn view(&self, job_id: &str) -> ScanJobView {
        ScanJobView {
            job_id: job_id.to_owned(),
            state: self.state,
            progress: self.progress.clone(),
            snapshot: self.snapshot.clone(),
            error: self.error.clone(),
        }
    }
}

#[tauri::command]
pub fn start_scan(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    root_ids: Option<Vec<String>>,
) -> Result<ScanJobView, String> {
    let roots = {
        let _guard = state
            .roots_lock
            .lock()
            .map_err(|_| "The scan root settings lock is unavailable.".to_owned())?;
        let all_roots = load_roots(&app)?;
        select_roots(all_roots, root_ids)?
    };

    let home = home_directory();
    for root in &roots {
        let canonical = fs::canonicalize(Path::new(&root.id))
            .map_err(|error| format!("Scan root is not available ({}): {error}", root.path))?;
        let validated = validate_scan_root(&canonical, home.as_deref())
            .map_err(|error| format!("Scan root is no longer valid ({}): {error}", root.path))?;
        if validated.id != root.id {
            return Err(format!(
                "Scan root changed since it was approved: {}",
                root.path
            ));
        }
    }

    let sequence = NEXT_SCAN_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let job_id = format!("scan-{sequence}");
    let cancel = Arc::new(AtomicBool::new(false));

    let mut jobs = state
        .jobs
        .lock()
        .map_err(|_| "The scan job registry is unavailable.".to_owned())?;

    if jobs.values().any(|job| job.state == ScanJobState::Running) {
        return Err("A scan is already running. Wait for it or cancel it first.".to_owned());
    }

    jobs.retain(|_, job| {
        job.state == ScanJobState::Running || job.sequence.saturating_add(8) >= sequence
    });
    jobs.insert(
        job_id.clone(),
        ScanJobRecord {
            sequence,
            cancel: Arc::clone(&cancel),
            state: ScanJobState::Running,
            progress: ScanProgress::default(),
            snapshot: None,
            error: None,
        },
    );
    let initial = jobs
        .get(&job_id)
        .map(|job| job.view(&job_id))
        .ok_or_else(|| "Could not register the scan job.".to_owned())?;
    let registry = Arc::clone(&state.jobs);
    let cache_app = app.clone();
    let snapshot_lock = Arc::clone(&state.snapshot_lock);
    drop(jobs);

    std::thread::spawn(move || {
        let progress_registry = Arc::clone(&registry);
        let progress_job_id = job_id.clone();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            scan_roots(&roots, &cancel, move |progress| {
                if let Ok(mut jobs) = progress_registry.lock()
                    && let Some(job) = jobs.get_mut(&progress_job_id)
                    && job.state == ScanJobState::Running
                {
                    job.progress = progress.clone();
                }
            })
        }));

        let (final_state, final_progress, mut snapshot, error) = match outcome {
            Ok(snapshot) => {
                let final_state = if snapshot.cancelled {
                    ScanJobState::Cancelled
                } else {
                    ScanJobState::Completed
                };
                let final_progress = ScanProgress {
                    directories_visited: snapshot.stats.directories_visited,
                    entries_visited: snapshot.stats.entries_visited,
                    files_inspected: snapshot.stats.files_inspected,
                    candidates_found: snapshot.stats.candidates_found,
                    elapsed_ms: snapshot.stats.elapsed_ms,
                    directories_skipped: snapshot.stats.directories_skipped,
                    metadata_bytes_read: snapshot.stats.metadata_bytes_read,
                };
                (final_state, final_progress, Some(snapshot), None)
            }
            Err(payload) => (
                ScanJobState::Failed,
                ScanProgress::default(),
                None,
                Some(format!(
                    "The scan worker stopped unexpectedly: {}",
                    panic_message(payload.as_ref())
                )),
            ),
        };

        if let Some(snapshot) = snapshot.as_mut() {
            // Cache failures must not fail the scan; the in-memory snapshot is
            // still returned and the next scan retries the write. The failure
            // is appended to the warnings so the UI can surface it.
            let save_error = match lock_snapshot(&snapshot_lock) {
                Ok(_guard) => save_cached_snapshot(&cache_app, snapshot).err(),
                Err(error) => Some(error),
            };
            if let Some(error) = save_error {
                snapshot.warnings.push(format!(
                    "The scan finished, but the cached library could not be saved: {error}"
                ));
            }
        }

        if let Ok(mut jobs) = registry.lock()
            && let Some(job) = jobs.get_mut(&job_id)
        {
            job.state = final_state;
            job.progress = final_progress;
            job.snapshot = snapshot;
            job.error = error;
        }
    });

    Ok(initial)
}

#[tauri::command]
pub fn get_scan_status(
    state: State<'_, DiscoveryState>,
    job_id: String,
) -> Result<ScanJobView, String> {
    let jobs = state
        .jobs
        .lock()
        .map_err(|_| "The scan job registry is unavailable.".to_owned())?;
    jobs.get(&job_id)
        .map(|job| job.view(&job_id))
        .ok_or_else(|| "The scan job is no longer available.".to_owned())
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, DiscoveryState>, job_id: String) -> Result<(), String> {
    let jobs = state
        .jobs
        .lock()
        .map_err(|_| "The scan job registry is unavailable.".to_owned())?;

    if let Some(job) = jobs.get(&job_id)
        && job.state == ScanJobState::Running
    {
        job.cancel.store(true, Ordering::Relaxed);
    }

    Ok(())
}

fn select_roots(
    all_roots: Vec<ScanRoot>,
    root_ids: Option<Vec<String>>,
) -> Result<Vec<ScanRoot>, String> {
    let Some(ids) = root_ids else {
        if all_roots.is_empty() {
            return Err("Add and approve a folder before scanning.".to_owned());
        }
        return Ok(all_roots);
    };

    let mut selected = Vec::new();
    for id in ids {
        let root = all_roots
            .iter()
            .find(|root| root.id == id)
            .cloned()
            .ok_or_else(|| "A requested scan root is no longer approved.".to_owned())?;
        if !selected
            .iter()
            .any(|existing: &ScanRoot| existing.id == root.id)
        {
            selected.push(root);
        }
    }

    if selected.is_empty() {
        return Err("Add and approve a folder before scanning.".to_owned());
    }

    Ok(selected)
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown panic payload".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(id: &str, path: &str) -> ScanRoot {
        ScanRoot {
            id: id.to_owned(),
            path: path.to_owned(),
        }
    }

    #[test]
    fn selects_requested_roots_and_rejects_unknown_ones() {
        let roots = vec![root("/games/a", "/games/a"), root("/games/b", "/games/b")];

        let selected = select_roots(
            roots.clone(),
            Some(vec!["/games/b".to_owned(), "/games/b".to_owned()]),
        )
        .expect("selected");
        assert_eq!(selected, vec![root("/games/b", "/games/b")]);

        assert!(select_roots(roots, Some(vec!["/missing".to_owned()])).is_err());
        assert!(select_roots(Vec::new(), None).is_err());
    }
}
