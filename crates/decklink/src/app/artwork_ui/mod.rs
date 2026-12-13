//! Saved-artwork status, official Steam artwork and artwork dialogs.
//!
//! Artwork applications and selections run on the shared async runtime. This
//! module owns view state and selection persistence; the official-match and
//! saved-gallery workflows live in child modules.

use std::collections::HashMap;
use std::sync::Arc;

use rune::{Latest, TextEdit};

use super::AppState;
use crate::artwork::model::{
    ArtworkAsset, ArtworkCategory, ArtworkGame, ArtworkProvider, CandidateArtwork,
};
use crate::catalog::matcher::SteamCandidate;
use crate::services::artwork::{ArtworkKeyStatus, OfficialArtworkOutcome};
use crate::services::context::{AppContext, ArtworkBatch};
use crate::services::discovery::library::LibrarySnapshot;

mod gallery;
mod official;
mod picker;
#[cfg(test)]
mod tests;

pub use picker::ArtworkPicker;

pub(crate) type PickerAssetResult = (u64, ArtworkCategory, Result<Vec<ArtworkAsset>, String>);

#[derive(Clone)]
enum OfficialRequest {
    Panel,
    MatchSearch,
    MatchConfirm {
        matched: SteamCandidate,
        update_name: bool,
    },
}

#[derive(Clone)]
struct PendingOfficial {
    candidate_id: String,
    title: String,
    request: OfficialRequest,
}

struct PendingRename {
    candidate_id: String,
    title: String,
}

pub struct SteamMatchDialog {
    pub query: TextEdit,
    pub candidates: Vec<SteamCandidate>,
    pub update_name: bool,
    pub error: Option<String>,
}

pub struct ArtworkUi {
    pub selections: HashMap<String, CandidateArtwork>,
    pub selections_loading: bool,
    pub selections_error: Option<String>,
    selections_load: Latest<Result<Vec<CandidateArtwork>, String>>,

    pub panel_open: bool,
    pub official_busy: bool,
    pub delete_busy: bool,
    pub error: Option<String>,
    pub notice: Option<String>,
    official: Latest<Result<OfficialArtworkOutcome, String>>,
    pending_official: Option<PendingOfficial>,

    pub match_dialog: Option<SteamMatchDialog>,
    pub match_busy: bool,

    pub picker: Option<ArtworkPicker>,
    picker_key: Latest<Result<ArtworkKeyStatus, String>>,
    picker_search: Latest<Result<Vec<ArtworkGame>, String>>,
    picker_assets: Latest<PickerAssetResult>,
    picker_images: Latest<ArtworkBatch>,
    picker_save: Latest<Result<Vec<CandidateArtwork>, String>>,
    pending_picker_search: Option<u64>,

    pub saved_dialog_open: bool,
    pub images: HashMap<String, rune::Image>,
    pub images_loading: bool,
    pub images_error: Option<String>,
    image_load: Latest<ArtworkBatch>,

    pub rename_busy: bool,
    rename: Latest<Result<LibrarySnapshot, String>>,
    pending_rename: Option<PendingRename>,

    clear: Latest<Result<Vec<CandidateArtwork>, String>>,
    pending_delete: Option<String>,
}

impl Default for ArtworkUi {
    fn default() -> Self {
        Self {
            selections: HashMap::new(),
            selections_loading: false,
            selections_error: None,
            selections_load: Latest::default(),
            panel_open: true,
            official_busy: false,
            delete_busy: false,
            error: None,
            notice: None,
            official: Latest::default(),
            pending_official: None,
            match_dialog: None,
            match_busy: false,
            picker: None,
            picker_key: Latest::default(),
            picker_search: Latest::default(),
            picker_assets: Latest::default(),
            picker_images: Latest::default(),
            picker_save: Latest::default(),
            pending_picker_search: None,
            saved_dialog_open: false,
            images: HashMap::new(),
            images_loading: false,
            images_error: None,
            image_load: Latest::default(),
            rename_busy: false,
            rename: Latest::default(),
            pending_rename: None,
            clear: Latest::default(),
            pending_delete: None,
        }
    }
}

impl ArtworkUi {
    pub fn set_waker(&mut self, waker: rune::Waker) {
        self.selections_load.set_waker(waker.clone());
        self.official.set_waker(waker.clone());
        self.picker_key.set_waker(waker.clone());
        self.picker_search.set_waker(waker.clone());
        self.picker_assets.set_waker(waker.clone());
        self.picker_images.set_waker(waker.clone());
        self.picker_save.set_waker(waker.clone());
        self.image_load.set_waker(waker.clone());
        self.rename.set_waker(waker.clone());
        self.clear.set_waker(waker);
    }

    pub fn busy(&self) -> bool {
        self.official_busy
            || self.delete_busy
            || self.match_busy
            || self.rename_busy
            || self.picker.as_ref().is_some_and(|picker| picker.saving)
    }

    pub fn for_candidate(&self, candidate_id: &str) -> Option<&CandidateArtwork> {
        self.selections.get(candidate_id)
    }

    pub fn has_artwork(&self, candidate_id: &str) -> bool {
        self.for_candidate(candidate_id)
            .is_some_and(|artwork| !artwork.choices.is_empty())
    }

    fn reset_feedback(&mut self) {
        self.panel_open = true;
        self.error = None;
        self.notice = None;
        self.saved_dialog_open = false;
        self.picker = None;
        self.pending_picker_search = None;
        self.images_error = None;
        self.selections_error = None;
    }
}

impl AppState {
    pub(super) fn reset_artwork_feedback(&mut self) {
        self.artwork_ui.reset_feedback();
        self.artwork_ui.match_dialog = None;
    }

    pub fn load_artwork_selections(&mut self, context: Arc<AppContext>) {
        self.artwork_ui.selections_loading = true;
        self.artwork_ui.selections_error = None;
        self.artwork_ui
            .selections_load
            .request(context, |context| context.candidate_artwork());
    }

    pub(super) fn set_selections(&mut self, values: Vec<CandidateArtwork>) {
        self.artwork_ui.selections = values
            .into_iter()
            .map(|artwork| (artwork.candidate_id.clone(), artwork))
            .collect();
        // The missing-artwork filter is evaluated while groups are built.
        *self.groups_cache.borrow_mut() = None;
    }

    pub(super) fn set_artwork_selected(&mut self, artworks: Vec<CandidateArtwork>) {
        self.set_selections(artworks);
        let candidate_id = self.inspector.candidate_id().map(str::to_owned);
        if let Some(candidate_id) = candidate_id {
            self.refresh_cover(&candidate_id);
        }
    }

    fn refresh_cover(&mut self, candidate_id: &str) {
        let portrait = self
            .artwork_ui
            .selections
            .get(candidate_id)
            .and_then(|artwork| {
                artwork
                    .choices
                    .iter()
                    .find(|choice| choice.category == ArtworkCategory::Portrait)
                    .map(|choice| choice.asset.url.clone())
            });
        let Some(url) = portrait else {
            self.artwork.remove(candidate_id);
            self.artwork_urls.remove(candidate_id);
            return;
        };
        self.artwork_urls
            .insert(candidate_id.to_owned(), url.clone());
        let Some(context) = self.context.clone() else {
            return;
        };
        self.artwork_load.request(
            (context, vec![(candidate_id.to_owned(), url)]),
            |(context, urls)| context.fetch_artwork(urls),
        );
    }

    pub(super) fn poll_artwork(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let mut changed = self.poll_artwork_selections();
        changed |= self.poll_artwork_images();
        changed |= self.poll_artwork_clear(tx);
        changed |= self.poll_official_artwork(now, tx);
        changed |= self.poll_artwork_picker(now, tx);
        changed
    }

    fn poll_artwork_selections(&mut self) -> bool {
        let Some(result) = self.artwork_ui.selections_load.take() else {
            return false;
        };
        self.artwork_ui.selections_loading = false;
        match result {
            Ok(values) => {
                self.set_selections(values);
                self.artwork_ui.selections_error = None;
            }
            Err(error) => self.artwork_ui.selections_error = Some(error),
        }
        true
    }
}

pub fn provider_label(provider: ArtworkProvider) -> &'static str {
    match provider {
        ArtworkProvider::SteamGridDb => "SteamGridDB",
        ArtworkProvider::SteamStore => "Steam Store",
    }
}
