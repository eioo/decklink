//! Library-wide official artwork application.
//!
//! The header action applies official artwork to a chosen scope. Each game is
//! resolved in turn; saved selections are written locally and nothing is sent to
//! Steam. Games that need a Steam match can be opened in the inspector for the
//! existing match chooser.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use rune::Latest;

mod worker;

use self::worker::{BulkArtworkItem, BulkArtworkRun, run_bulk_artwork};

use super::AppState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BulkArtworkScope {
    Selected,
    #[default]
    Missing,
    All,
}

#[derive(Clone, Debug)]
pub struct BulkArtworkTarget {
    pub candidate_id: String,
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulkArtworkRowState {
    Running,
    Saved,
    NeedsMatch,
    Failed,
}

#[derive(Clone, Debug)]
pub struct BulkArtworkRow {
    pub candidate_id: String,
    pub title: String,
    pub state: BulkArtworkRowState,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BulkArtworkOutcome {
    pub saved: usize,
    pub needs_match: usize,
    pub failed: usize,
}

#[derive(Default)]
pub struct BulkArtworkState {
    pub open: bool,
    pub scope: BulkArtworkScope,
    pub rows: Vec<BulkArtworkRow>,
    pub running: bool,
    pub done: bool,
    pub error: Option<String>,
    pub outcome: Option<BulkArtworkOutcome>,
    pub total: usize,
    pub finished: usize,
    applied_results: usize,
    progress: Option<Arc<AtomicUsize>>,
    results: Option<Arc<Mutex<Vec<BulkArtworkItem>>>>,
    waker: Option<rune::Waker>,
    run: Latest<Result<BulkArtworkRun, String>>,
}

impl BulkArtworkState {
    pub fn set_waker(&mut self, waker: rune::Waker) {
        self.waker = Some(waker.clone());
        self.run.set_waker(waker);
    }

    fn reset(&mut self) {
        let waker = self.waker.clone();
        *self = Self::default();
        if let Some(waker) = waker {
            self.set_waker(waker);
        }
    }

    pub fn can_run(&self) -> bool {
        !self.running && !self.done && self.error.is_none()
    }

    pub fn needs_match_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| row.state == BulkArtworkRowState::NeedsMatch)
            .count()
    }

    pub fn saved_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| row.state == BulkArtworkRowState::Saved)
            .count()
    }

    pub fn failed_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| row.state == BulkArtworkRowState::Failed)
            .count()
    }
}

impl AppState {
    fn artwork_targets(&self) -> Vec<crate::discovery::candidate::ScanCandidate> {
        let Some(library) = &self.library else {
            return Vec::new();
        };
        let mut preferences = self.view;
        preferences.filter = crate::app::library_view::LibraryFilter::All;
        crate::app::library_view::groups(library, preferences, "")
            .into_iter()
            .map(|group| group.target)
            .collect()
    }

    pub fn bulk_artwork_scope_counts(&self) -> (usize, usize, usize) {
        let targets = self.artwork_targets();
        let selected = targets
            .iter()
            .filter(|candidate| self.selected.contains(&candidate.id))
            .count();
        let missing = targets
            .iter()
            .filter(|candidate| !self.artwork_ui.has_artwork(&candidate.id))
            .count();
        (selected, missing, targets.len())
    }

    pub fn bulk_artwork_scope_count(&self, scope: BulkArtworkScope) -> usize {
        let (selected, missing, all) = self.bulk_artwork_scope_counts();
        match scope {
            BulkArtworkScope::Selected => selected,
            BulkArtworkScope::Missing => missing,
            BulkArtworkScope::All => all,
        }
    }

    pub fn bulk_artwork_targets(&self) -> Vec<BulkArtworkTarget> {
        self.artwork_targets()
            .into_iter()
            .filter(|candidate| match self.bulk_artwork.scope {
                BulkArtworkScope::Selected => self.selected.contains(&candidate.id),
                BulkArtworkScope::Missing => !self.artwork_ui.has_artwork(&candidate.id),
                BulkArtworkScope::All => true,
            })
            .map(|candidate| BulkArtworkTarget {
                candidate_id: candidate.id,
                title: candidate.title,
            })
            .collect()
    }

    pub fn open_bulk_artwork(&mut self) {
        if self.bulk_artwork.open
            || self.batch.open
            || self.import.open
            || self.report.open
            || self.inspector.saving
            || self.artwork_ui.busy()
        {
            return;
        }
        let selected = self.bulk_artwork_scope_count(BulkArtworkScope::Selected);
        self.bulk_artwork.reset();
        self.bulk_artwork.open = true;
        self.bulk_artwork.scope = if selected > 0 {
            BulkArtworkScope::Selected
        } else {
            BulkArtworkScope::Missing
        };
    }

    pub fn close_bulk_artwork(&mut self, tx: &mut rune::Tx) {
        if self.bulk_artwork.running {
            return;
        }
        self.bulk_artwork.reset();
        tx.return_focus("apply-official-artwork", true);
    }

    pub fn set_bulk_artwork_scope(&mut self, scope: BulkArtworkScope) {
        if self.bulk_artwork.running || self.bulk_artwork.done {
            return;
        }
        self.bulk_artwork.scope = scope;
        self.bulk_artwork.error = None;
    }

    pub fn run_bulk_artwork(&mut self) {
        if !self.bulk_artwork.can_run() {
            return;
        }
        let targets = self.bulk_artwork_targets();
        if targets.is_empty() {
            self.bulk_artwork.error = Some("No games are in this scope.".to_owned());
            return;
        }
        let Some(context) = self.context.clone() else {
            self.bulk_artwork.error =
                Some("DeckLink cannot fetch artwork without its app context.".to_owned());
            return;
        };
        self.bulk_artwork.running = true;
        self.bulk_artwork.done = false;
        self.bulk_artwork.error = None;
        self.bulk_artwork.outcome = None;
        self.bulk_artwork.total = targets.len();
        self.bulk_artwork.finished = 0;
        self.bulk_artwork.applied_results = 0;
        self.bulk_artwork.rows = targets
            .into_iter()
            .map(|target| BulkArtworkRow {
                candidate_id: target.candidate_id,
                title: target.title,
                state: BulkArtworkRowState::Running,
                detail: String::new(),
            })
            .collect();
        let progress = Arc::new(AtomicUsize::new(0));
        let results = Arc::new(Mutex::new(Vec::new()));
        self.bulk_artwork.progress = Some(progress.clone());
        self.bulk_artwork.results = Some(results.clone());
        let jobs = self
            .bulk_artwork
            .rows
            .iter()
            .map(|row| (row.candidate_id.clone(), row.title.clone()))
            .collect();
        let waker = self.bulk_artwork.waker.clone();
        self.bulk_artwork.run.request(
            (context, jobs, progress, results, waker),
            |(context, jobs, progress, results, waker)| {
                run_bulk_artwork(context, jobs, progress, results, waker)
            },
        );
    }

    pub fn review_bulk_artwork_match(&mut self, candidate_id: &str) {
        if self.bulk_artwork.running {
            return;
        }
        self.bulk_artwork.reset();
        self.selection_mode = false;
        self.selected.clear();
        self.open_inspector(candidate_id);
        if self.inspector.is_open() {
            self.use_official_artwork();
        }
    }

    fn record_bulk_artwork_item(&mut self, item: BulkArtworkItem) {
        let Some(row) = self
            .bulk_artwork
            .rows
            .iter_mut()
            .find(|row| row.candidate_id == item.candidate_id)
        else {
            self.bulk_artwork.finished = self.bulk_artwork.finished.saturating_add(1);
            return;
        };
        match item.state {
            worker::BulkArtworkItemState::Saved => {
                row.state = BulkArtworkRowState::Saved;
                row.detail.clear();
            }
            worker::BulkArtworkItemState::NeedsMatch { error } => {
                row.state = BulkArtworkRowState::NeedsMatch;
                row.detail = error.unwrap_or_else(|| {
                    "Steam needs a confirmed match before artwork can be applied.".to_owned()
                });
            }
            worker::BulkArtworkItemState::Failed { error } => {
                row.state = BulkArtworkRowState::Failed;
                row.detail = error;
            }
        }
        self.bulk_artwork.finished = self.bulk_artwork.finished.saturating_add(1);
    }

    fn apply_bulk_artwork_results(&mut self) -> bool {
        let Some(results) = self.bulk_artwork.results.clone() else {
            return false;
        };
        let pending: Vec<BulkArtworkItem> = {
            let results = results.lock().unwrap_or_else(|error| error.into_inner());
            if results.len() <= self.bulk_artwork.applied_results {
                return false;
            }
            let pending = results[self.bulk_artwork.applied_results..].to_vec();
            self.bulk_artwork.applied_results = results.len();
            pending
        };
        for item in pending {
            self.record_bulk_artwork_item(item);
        }
        true
    }

    fn refresh_bulk_artwork_covers(&mut self) {
        let Some(context) = self.context.clone() else {
            return;
        };
        let ids: Vec<&str> = self
            .bulk_artwork
            .rows
            .iter()
            .filter(|row| row.state == BulkArtworkRowState::Saved)
            .map(|row| row.candidate_id.as_str())
            .collect();
        let urls: Vec<(String, String)> = ids
            .into_iter()
            .filter_map(|id| {
                self.artwork_ui
                    .for_candidate(id)
                    .and_then(|artwork| {
                        artwork
                            .choices
                            .iter()
                            .find(|choice| {
                                choice.category == crate::artwork::model::ArtworkCategory::Portrait
                            })
                            .map(|choice| choice.asset.url.clone())
                    })
                    .map(|url| (id.to_owned(), url))
            })
            .collect();
        if !urls.is_empty() {
            self.artwork_load
                .request((context, urls), |(context, urls)| {
                    context.fetch_artwork(urls)
                });
        }
    }

    pub(super) fn poll_bulk_artwork(&mut self) -> bool {
        let mut changed = false;
        changed |= self.apply_bulk_artwork_results();

        if let Some(result) = self.bulk_artwork.run.take() {
            self.bulk_artwork.running = false;
            match result {
                Ok(run) => {
                    self.apply_bulk_artwork_results();
                    if !run.artworks.is_empty() {
                        self.set_artwork_selected(run.artworks);
                    }
                    self.refresh_bulk_artwork_covers();
                    self.bulk_artwork.done = true;
                    self.bulk_artwork.outcome = Some(BulkArtworkOutcome {
                        saved: self.bulk_artwork.saved_count(),
                        needs_match: self.bulk_artwork.needs_match_count(),
                        failed: self.bulk_artwork.failed_count(),
                    });
                    self.bulk_artwork.progress = None;
                    self.bulk_artwork.results = None;
                }
                Err(error) => {
                    for row in &mut self.bulk_artwork.rows {
                        if row.state == BulkArtworkRowState::Running {
                            row.state = BulkArtworkRowState::Failed;
                            row.detail = "Artwork did not finish.".to_owned();
                        }
                    }
                    self.bulk_artwork.error = Some(error);
                    self.bulk_artwork.progress = None;
                    self.bulk_artwork.results = None;
                }
            }
            changed = true;
        }

        if let Some(progress) = &self.bulk_artwork.progress {
            let progress = progress.load(Ordering::SeqCst);
            if progress != self.bulk_artwork.finished && self.apply_bulk_artwork_results() {
                changed = true;
            }
        }

        changed
    }
}

#[cfg(test)]
mod tests;
