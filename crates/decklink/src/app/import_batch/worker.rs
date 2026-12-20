use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::discovery::candidate::ScanCandidate;
use crate::services::context::AppContext;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::live::models::{LiveShortcutDraft, LiveShortcutUpdate};
use crate::steam::offline_import::OfflineImportPlan;

pub(super) struct BatchLiveJob {
    pub(super) candidate_id: String,
    pub(super) update: Option<LiveShortcutUpdate>,
    pub(super) draft: LiveShortcutDraft,
    pub(super) has_artwork: bool,
}

#[derive(Clone)]
pub(super) struct BatchItemResult {
    pub(super) candidate_id: String,
    pub(super) updated: bool,
    pub(super) verified: bool,
    pub(super) warnings: Vec<String>,
    pub(super) error: Option<String>,
}

pub(super) struct BatchRun {
    pub(super) items: Vec<BatchItemResult>,
    pub(super) library: Option<LibrarySnapshot>,
    pub(super) warnings: Vec<String>,
}

pub(super) fn run_live_batch(
    context: Arc<AppContext>,
    jobs: Vec<BatchLiveJob>,
    progress: Arc<AtomicUsize>,
    results: Arc<Mutex<Vec<BatchItemResult>>>,
    waker: Option<rune::Waker>,
) -> Result<BatchRun, String> {
    for job in jobs {
        let updated = job.update.is_some();
        let write = if let Some(update) = job.update.clone() {
            context.update_live_shortcut(update)
        } else {
            context.create_live_shortcut(job.draft.clone())
        };
        match write {
            Ok(write) => {
                let app_id = write.app_id;
                let mut warnings = write.warnings.clone();
                if !write.verified && warnings.is_empty() {
                    warnings.push("Steam did not confirm the shortcut fields.".to_owned());
                }
                if job.has_artwork {
                    match context.apply_live_artwork(job.candidate_id.clone(), app_id) {
                        Ok(artwork) => {
                            if artwork.applied.is_empty() {
                                warnings.push("Steam did not confirm any artwork.".to_owned());
                            }
                            warnings.extend(artwork.warnings);
                            for failure in artwork.failed {
                                warnings.push(format!(
                                    "{} artwork: {}",
                                    failure.category, failure.message
                                ));
                            }
                        }
                        Err(error) => warnings.push(error),
                    }
                }
                results
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .push(BatchItemResult {
                        candidate_id: job.candidate_id,
                        updated,
                        verified: write.verified,
                        warnings,
                        error: None,
                    });
            }
            Err(error) => results
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .push(BatchItemResult {
                    candidate_id: job.candidate_id,
                    updated,
                    verified: false,
                    warnings: Vec::new(),
                    error: Some(error),
                }),
        }
        progress.fetch_add(1, Ordering::SeqCst);
        if let Some(waker) = &waker {
            waker();
        }
    }
    let library = context.library().ok();
    Ok(BatchRun {
        items: Vec::new(),
        library,
        warnings: Vec::new(),
    })
}

pub(super) fn run_offline_batch(
    context: Arc<AppContext>,
    plan: OfflineImportPlan,
) -> Result<BatchRun, String> {
    let outcome = context.apply_offline_import(plan)?;
    let mut artwork_warnings: HashMap<u32, Vec<String>> = HashMap::new();
    for artwork in &outcome.artwork {
        let mut warnings = Vec::new();
        if artwork.applied.is_empty() {
            warnings.push("Steam did not confirm any artwork.".to_owned());
        }
        warnings.extend(artwork.warnings.clone());
        for failure in &artwork.failed {
            warnings.push(format!("{} artwork: {}", failure.category, failure.message));
        }
        if !warnings.is_empty() {
            artwork_warnings.insert(artwork.app_id, warnings);
        }
    }
    let mut items = Vec::with_capacity(outcome.added.len() + outcome.updated.len());
    for shortcut in outcome.added {
        items.push(BatchItemResult {
            warnings: artwork_warnings
                .remove(&shortcut.app_id)
                .unwrap_or_default(),
            candidate_id: shortcut.candidate_id,
            updated: false,
            verified: shortcut.app_id != 0,
            error: None,
        });
    }
    for shortcut in outcome.updated {
        items.push(BatchItemResult {
            warnings: artwork_warnings
                .remove(&shortcut.app_id)
                .unwrap_or_default(),
            candidate_id: shortcut.candidate_id,
            updated: true,
            verified: shortcut.app_id != 0,
            error: None,
        });
    }
    let library = context.library().ok();
    Ok(BatchRun {
        items,
        library,
        warnings: outcome.warnings,
    })
}

pub(super) fn live_draft(candidate: &ScanCandidate) -> LiveShortcutDraft {
    LiveShortcutDraft {
        name: candidate.title.clone(),
        executable: candidate.executable.clone(),
        start_dir: candidate.working_directory.clone(),
        launch_options: candidate.launch_options.clone(),
        compatibility_tool: if candidate.kind
            == crate::discovery::executable::ExecutableKind::WindowsPe
        {
            candidate.compatibility_tool.clone().unwrap_or_default()
        } else {
            String::new()
        },
        confirm: true,
    }
}
