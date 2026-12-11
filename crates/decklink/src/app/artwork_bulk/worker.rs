use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::artwork::model::CandidateArtwork;
use crate::services::artwork::OfficialArtworkOutcome;
use crate::services::context::AppContext;

#[derive(Clone)]
pub(super) enum BulkArtworkItemState {
    Saved,
    NeedsMatch { error: Option<String> },
    Failed { error: String },
}

#[derive(Clone)]
pub(super) struct BulkArtworkItem {
    pub(super) candidate_id: String,
    pub(super) state: BulkArtworkItemState,
}

pub(super) struct BulkArtworkRun {
    pub(super) artworks: Vec<CandidateArtwork>,
}

pub(super) fn run_bulk_artwork(
    context: Arc<AppContext>,
    jobs: Vec<(String, String)>,
    progress: Arc<AtomicUsize>,
    results: Arc<Mutex<Vec<BulkArtworkItem>>>,
    waker: Option<rune::Waker>,
) -> Result<BulkArtworkRun, String> {
    let mut artworks = Vec::new();
    for (candidate_id, title) in jobs {
        let state = match context.apply_official_artwork(candidate_id.clone(), title, None, None) {
            Ok(OfficialArtworkOutcome::Applied { artworks: saved }) => {
                artworks = saved;
                BulkArtworkItemState::Saved
            }
            Ok(OfficialArtworkOutcome::NeedsMatch { error, .. }) => {
                BulkArtworkItemState::NeedsMatch { error }
            }
            Err(error) => BulkArtworkItemState::Failed { error },
        };
        results
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push(BulkArtworkItem {
                candidate_id,
                state,
            });
        progress.fetch_add(1, Ordering::SeqCst);
        if let Some(waker) = &waker {
            waker();
        }
    }
    Ok(BulkArtworkRun { artworks })
}
