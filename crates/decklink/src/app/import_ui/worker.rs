use std::sync::Arc;

use super::{ImportOutcome, ImportRun, LiveJob};
use crate::discovery::candidate::ScanCandidate;
use crate::services::context::AppContext;
use crate::steam::live::models::LiveShortcutDraft;
use crate::steam::offline_import::{OfflineImportOutcome, OfflineImportPlan};

pub(super) fn run_live(context: Arc<AppContext>, job: LiveJob) -> Result<ImportRun, String> {
    let updated = job.update.is_some();
    let write = if let Some(update) = job.update.clone() {
        context.update_live_shortcut(update)?
    } else {
        context.create_live_shortcut(job.draft.clone())?
    };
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
                    warnings.push(format!("{} artwork: {}", failure.category, failure.message));
                }
            }
            Err(error) => warnings.push(error),
        }
    }
    let library = context.library().ok();
    Ok(ImportRun {
        outcome: ImportOutcome {
            updated,
            app_id,
            verified: write.verified,
            warnings,
        },
        library,
    })
}

pub(super) fn run_offline(
    context: Arc<AppContext>,
    plan: OfflineImportPlan,
) -> Result<ImportRun, String> {
    let outcome: OfflineImportOutcome = context.apply_offline_import(plan)?;
    let updated = !outcome.updated.is_empty();
    let app_id = outcome
        .added
        .first()
        .map(|shortcut| shortcut.app_id)
        .or_else(|| outcome.updated.first().map(|shortcut| shortcut.app_id))
        .unwrap_or(0);
    let verified = app_id != 0;
    let mut warnings = outcome.warnings.clone();
    for artwork in &outcome.artwork {
        if artwork.applied.is_empty() {
            warnings.push("Steam did not confirm any artwork.".to_owned());
        }
        warnings.extend(artwork.warnings.clone());
        for failure in &artwork.failed {
            warnings.push(format!("{} artwork: {}", failure.category, failure.message));
        }
    }
    let library = context.library().ok();
    Ok(ImportRun {
        outcome: ImportOutcome {
            updated,
            app_id,
            verified,
            warnings,
        },
        library,
    })
}

pub(super) fn live_draft(candidate: &ScanCandidate) -> LiveShortcutDraft {
    LiveShortcutDraft {
        name: candidate.title.clone(),
        executable: candidate.executable.clone(),
        start_dir: candidate.working_directory.clone(),
        launch_options: candidate.launch_options.clone(),
        compatibility_tool: compatibility_tool(candidate),
        confirm: true,
    }
}

pub(super) fn compatibility_tool(candidate: &ScanCandidate) -> String {
    if candidate.kind == crate::discovery::executable::ExecutableKind::WindowsPe {
        candidate.compatibility_tool.clone().unwrap_or_default()
    } else {
        String::new()
    }
}
