//! SteamGridDB match search, category gallery and artwork selection.
//!
//! All network work runs on the shared async runtime. Search results are fenced
//! by a query generation so a slower earlier request cannot replace a newer
//! one; category results carry their game and category for the same reason.

use std::collections::HashMap;
use std::time::Duration;

use rune::{TextEdit, Tx};

use super::AppState;
use crate::artwork::model::{
    ArtworkAsset, ArtworkCategory, ArtworkChoice, ArtworkGame, ArtworkProvider, CandidateArtwork,
};
use crate::services::artwork::ArtworkKeyStatus;

const SEARCH_DELAY_SECONDS: f64 = 0.35;
const GALLERY_LIMIT: usize = 24;

pub struct ArtworkPicker {
    pub candidate_id: String,
    pub title: String,
    pub query: TextEdit,
    pub query_dirty: bool,
    pub auto_search: bool,
    pub search_due: Option<f64>,
    pub search_generation: u64,
    pub games: Vec<ArtworkGame>,
    pub games_loading: bool,
    pub games_error: Option<String>,
    pub game: Option<ArtworkGame>,
    pub category: ArtworkCategory,
    pub assets: HashMap<ArtworkCategory, Vec<ArtworkAsset>>,
    pub choices: HashMap<ArtworkCategory, ArtworkAsset>,
    pub category_loading: Option<ArtworkCategory>,
    pub category_errors: HashMap<ArtworkCategory, String>,
    pub images: HashMap<String, rune::Image>,
    pub images_loading: bool,
    pub key_status: Option<ArtworkKeyStatus>,
    pub key_loading: bool,
    pub key_error: Option<String>,
    pub saving: bool,
    pub save_error: Option<String>,
    pub has_existing: bool,
}

impl ArtworkPicker {
    pub fn new(
        candidate_id: String,
        title: String,
        query: String,
        game: Option<ArtworkGame>,
        choices: HashMap<ArtworkCategory, ArtworkAsset>,
        has_existing: bool,
    ) -> Self {
        let query_dirty = game.is_none();
        Self {
            candidate_id,
            title,
            query: TextEdit::new(query),
            query_dirty,
            auto_search: query_dirty,
            search_due: None,
            search_generation: 0,
            games: Vec::new(),
            games_loading: false,
            games_error: None,
            game,
            category: ArtworkCategory::Portrait,
            assets: HashMap::new(),
            choices,
            category_loading: None,
            category_errors: HashMap::new(),
            images: HashMap::new(),
            images_loading: false,
            key_status: None,
            key_loading: true,
            key_error: None,
            saving: false,
            save_error: None,
            has_existing,
        }
    }

    pub fn key_ready(&self) -> bool {
        self.key_status
            .as_ref()
            .is_some_and(|status| status.configured)
    }
}

impl AppState {
    pub fn open_artwork_picker(&mut self, tx: &mut Tx) {
        if self.artwork_ui.picker.is_some() || self.artwork_ui.official_busy {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(context) = self.context.clone() else {
            self.artwork_ui.error =
                Some("DeckLink cannot search SteamGridDB without its app context.".to_owned());
            return;
        };
        let candidate_id = group.target.id.clone();
        let title = group.title.clone();
        let existing = self
            .artwork_ui
            .selections
            .get(&candidate_id)
            .filter(|artwork| artwork.provider == ArtworkProvider::SteamGridDb)
            .cloned();
        let has_existing = self.artwork_ui.has_artwork(&candidate_id);
        let game = existing.as_ref().map(|artwork| artwork.game.clone());
        let choices = existing
            .as_ref()
            .map(|artwork| {
                artwork
                    .choices
                    .iter()
                    .map(|choice| (choice.category, choice.asset.clone()))
                    .collect::<HashMap<_, _>>()
            })
            .unwrap_or_default();
        let query = game
            .as_ref()
            .map(|game| game.name.clone())
            .unwrap_or_else(|| {
                let draft = self.inspector.draft.title.text.trim();
                if draft.is_empty() {
                    title.clone()
                } else {
                    draft.to_owned()
                }
            });

        self.artwork_ui.picker = Some(ArtworkPicker::new(
            candidate_id,
            title,
            query,
            game,
            choices,
            has_existing,
        ));
        self.artwork_ui.saved_dialog_open = false;
        self.artwork_ui.match_dialog = None;
        self.artwork_ui.error = None;
        self.artwork_ui.notice = None;
        self.artwork_ui.pending_picker_search = None;
        self.artwork_ui
            .picker_key
            .request(context, |context| context.artwork_key_status());
        tx.focus_when_shown("artwork-picker-query", tx.focus_visible());
    }

    pub fn close_artwork_picker(&mut self, tx: &mut Tx) {
        if self
            .artwork_ui
            .picker
            .as_ref()
            .is_none_or(|picker| picker.saving)
            || self.artwork_ui.delete_busy
        {
            return;
        }
        self.artwork_ui.picker = None;
        self.artwork_ui.pending_picker_search = None;
        tx.return_focus("artwork-griddb", true);
    }

    pub fn search_artwork_games(&mut self) {
        let Some(picker) = self.artwork_ui.picker.as_ref() else {
            return;
        };
        if picker.saving || picker.games_loading {
            return;
        }
        let query = picker.query.text.trim().to_owned();
        if query.chars().count() < 2 {
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.games_error =
                    Some("Enter at least 2 characters to search SteamGridDB.".to_owned());
                picker.auto_search = false;
            }
            return;
        }
        if !picker.key_ready() {
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.games_error =
                    Some("Add a SteamGridDB API key in Settings first.".to_owned());
                picker.auto_search = false;
            }
            return;
        }
        let Some(context) = self.context.clone() else {
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.games_error =
                    Some("DeckLink cannot search SteamGridDB without its app context.".to_owned());
                picker.auto_search = false;
            }
            return;
        };
        let generation = picker.search_generation;
        if let Some(picker) = &mut self.artwork_ui.picker {
            picker.games_loading = true;
            picker.games_error = None;
            picker.auto_search = false;
            picker.search_due = None;
        }
        self.artwork_ui.pending_picker_search = Some(generation);
        self.artwork_ui
            .picker_search
            .request((context, query), |(context, query)| {
                context.search_artwork_games(query)
            });
    }

    pub fn choose_artwork_game(&mut self, game: ArtworkGame) {
        if self
            .artwork_ui
            .picker
            .as_ref()
            .is_none_or(|picker| picker.saving || picker.game.as_ref() == Some(&game))
        {
            return;
        }
        if let Some(picker) = &mut self.artwork_ui.picker {
            picker.game = Some(game);
            picker.category = ArtworkCategory::Portrait;
            picker.choices.clear();
            picker.assets.clear();
            picker.category_loading = None;
            picker.category_errors.clear();
            picker.images.clear();
            picker.games.clear();
            picker.games_loading = false;
            picker.games_error = None;
            picker.query_dirty = false;
            picker.auto_search = false;
            picker.search_due = None;
            picker.save_error = None;
            picker.search_generation = picker.search_generation.wrapping_add(1);
        }
        self.ensure_picker_category();
    }

    pub fn clear_artwork_match(&mut self) {
        if self
            .artwork_ui
            .picker
            .as_ref()
            .is_none_or(|picker| picker.saving)
        {
            return;
        }
        if let Some(picker) = &mut self.artwork_ui.picker {
            picker.game = None;
            picker.choices.clear();
            picker.assets.clear();
            picker.category_loading = None;
            picker.category_errors.clear();
            picker.images.clear();
            picker.games.clear();
            picker.games_loading = false;
            picker.games_error = None;
            picker.query_dirty = true;
            picker.auto_search = true;
            picker.search_due = None;
            picker.save_error = None;
            picker.search_generation = picker.search_generation.wrapping_add(1);
        }
    }

    pub fn set_artwork_category(&mut self, category: ArtworkCategory) {
        if self
            .artwork_ui
            .picker
            .as_ref()
            .is_none_or(|picker| picker.saving || picker.category == category)
        {
            return;
        }
        if let Some(picker) = &mut self.artwork_ui.picker {
            picker.category = category;
        }
        self.ensure_picker_category();
    }

    pub fn toggle_artwork_choice(&mut self, category: ArtworkCategory, asset: ArtworkAsset) {
        let Some(picker) = &mut self.artwork_ui.picker else {
            return;
        };
        if picker.saving {
            return;
        }
        if picker
            .choices
            .get(&category)
            .is_some_and(|choice| choice.id == asset.id)
        {
            picker.choices.remove(&category);
        } else {
            picker.choices.insert(category, asset);
        }
        picker.save_error = None;
    }

    pub fn retry_artwork_category(&mut self) {
        let Some(picker) = &mut self.artwork_ui.picker else {
            return;
        };
        picker.category_errors.remove(&picker.category);
        self.ensure_picker_category();
    }

    pub fn save_artwork_picker(&mut self) {
        let Some(picker) = self.artwork_ui.picker.as_ref() else {
            return;
        };
        if picker.saving {
            return;
        }
        let Some(game) = picker.game.clone() else {
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.save_error = Some("Choose a SteamGridDB match first.".to_owned());
            }
            return;
        };
        let choices = ArtworkCategory::ALL
            .iter()
            .filter_map(|category| {
                picker.choices.get(category).map(|asset| ArtworkChoice {
                    category: *category,
                    asset: asset.clone(),
                })
            })
            .collect::<Vec<_>>();
        if choices.is_empty() {
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.save_error =
                    Some("Choose at least one image, or clear the artwork.".to_owned());
            }
            return;
        }
        let Some(context) = self.context.clone() else {
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.save_error =
                    Some("DeckLink cannot save artwork without its app context.".to_owned());
            }
            return;
        };
        let artwork = CandidateArtwork {
            candidate_id: picker.candidate_id.clone(),
            provider: ArtworkProvider::SteamGridDb,
            game,
            choices,
        };
        if let Some(picker) = &mut self.artwork_ui.picker {
            picker.saving = true;
            picker.save_error = None;
        }
        self.artwork_ui
            .picker_save
            .request((context, artwork), |(context, artwork)| {
                context.save_candidate_artwork(artwork)
            });
    }

    pub fn clear_artwork_from_picker(&mut self) {
        if self
            .artwork_ui
            .picker
            .as_ref()
            .is_none_or(|picker| picker.saving)
            || self.artwork_ui.delete_busy
        {
            return;
        }
        self.delete_artwork();
    }

    fn ensure_picker_category(&mut self) {
        let Some(context) = self.context.clone() else {
            return;
        };
        let Some((game_id, category, cached, loading)) = self
            .artwork_ui
            .picker
            .as_ref()
            .filter(|picker| picker.key_ready() && !picker.saving)
            .and_then(|picker| {
                Some((
                    picker.game.as_ref()?.id,
                    picker.category,
                    picker.assets.contains_key(&picker.category),
                    picker.category_loading == Some(picker.category),
                ))
            })
        else {
            return;
        };
        if cached {
            self.fetch_picker_images();
            return;
        }
        if loading {
            return;
        }
        if let Some(picker) = &mut self.artwork_ui.picker {
            picker.category_loading = Some(category);
            picker.category_errors.remove(&category);
        }
        self.artwork_ui.picker_assets.request(
            (context, game_id, category),
            |(context, game_id, category)| {
                let result = context.list_artwork(game_id, category);
                (game_id, category, result)
            },
        );
    }

    fn fetch_picker_images(&mut self) {
        let Some(context) = self.context.clone() else {
            return;
        };
        let Some(picker) = &mut self.artwork_ui.picker else {
            return;
        };
        let Some(assets) = picker.assets.get(&picker.category) else {
            picker.images_loading = false;
            return;
        };
        let mut requests = Vec::new();
        for asset in assets.iter().take(GALLERY_LIMIT) {
            if picker.images.contains_key(&asset.thumb_url)
                || requests.iter().any(|(url, _)| url == &asset.thumb_url)
            {
                continue;
            }
            requests.push((asset.thumb_url.clone(), asset.thumb_url.clone()));
        }
        if requests.is_empty() {
            picker.images_loading = false;
            return;
        }
        picker.images_loading = true;
        self.artwork_ui
            .picker_images
            .request((context, requests), |(context, requests)| {
                context.fetch_artwork(requests)
            });
    }

    pub(super) fn poll_artwork_picker(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = false;

        if let Some(result) = self.artwork_ui.picker_key.take() {
            let mut ensure = false;
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.key_loading = false;
                match result {
                    Ok(status) => {
                        ensure = status.configured && picker.game.is_some();
                        picker.key_status = Some(status);
                        picker.key_error = None;
                    }
                    Err(error) => {
                        picker.key_status = None;
                        picker.key_error = Some(error);
                    }
                }
            }
            if ensure {
                self.ensure_picker_category();
            }
            changed = true;
        }

        if let Some(result) = self.artwork_ui.picker_search.take() {
            let pending = self.artwork_ui.pending_picker_search.take();
            if let Some(picker) = &mut self.artwork_ui.picker
                && pending == Some(picker.search_generation)
            {
                picker.games_loading = false;
                match result {
                    Ok(games) => {
                        picker.games = games;
                        picker.games_error = None;
                    }
                    Err(error) => {
                        picker.games.clear();
                        picker.games_error = Some(error);
                    }
                }
            }
            changed = true;
        }

        if let Some((game_id, category, result)) = self.artwork_ui.picker_assets.take() {
            let mut fetch_images = false;
            if let Some(picker) = &mut self.artwork_ui.picker
                && picker.game.as_ref().is_none_or(|game| game.id == game_id)
            {
                if picker.category_loading == Some(category) {
                    picker.category_loading = None;
                }
                match result {
                    Ok(assets) => {
                        picker.assets.insert(category, assets);
                        picker.category_errors.remove(&category);
                        fetch_images = picker.category == category;
                    }
                    Err(error) => {
                        picker.category_errors.insert(category, error);
                    }
                }
            }
            if fetch_images {
                self.fetch_picker_images();
            }
            changed = true;
        }

        if let Some(results) = self.artwork_ui.picker_images.take() {
            if self.image_cache.is_none() {
                self.image_cache = Some(rune::ImageCache::new(std::sync::Arc::new(|| {})));
            }
            if let Some(cache) = &self.image_cache
                && let Some(picker) = &mut self.artwork_ui.picker
            {
                for (url, result) in results {
                    let Ok(bytes) = result else {
                        continue;
                    };
                    if picker.images.len() >= 160 {
                        picker.images.clear();
                    }
                    let image = cache.load_scaled(bytes, 480.0, 2.0);
                    picker.images.insert(url, image);
                }
                picker.images_loading = false;
            }
            changed = true;
        }

        if let Some(result) = self.artwork_ui.picker_save.take() {
            let mut saved = None;
            if let Some(picker) = &mut self.artwork_ui.picker {
                picker.saving = false;
                match result {
                    Ok(values) => saved = Some(values),
                    Err(error) => picker.save_error = Some(error),
                }
            }
            if let Some(values) = saved {
                self.set_artwork_selected(values);
                self.artwork_ui.notice = Some("Artwork saved.".to_owned());
                self.artwork_ui.error = None;
                self.artwork_ui.picker = None;
                self.artwork_ui.pending_picker_search = None;
                tx.return_focus("artwork-griddb", true);
            }
            changed = true;
        }

        let mut wake = None;
        let mut start = false;
        if let Some(picker) = &mut self.artwork_ui.picker
            && picker.key_ready()
            && picker.auto_search
            && !picker.games_loading
        {
            if picker.query.text.trim().chars().count() >= 2 {
                match picker.search_due {
                    Some(due) if now >= due => start = true,
                    Some(due) => wake = Some(due),
                    None => {
                        let due = now + SEARCH_DELAY_SECONDS;
                        picker.search_due = Some(due);
                        wake = Some(due);
                    }
                }
            } else {
                picker.search_due = None;
            }
        }
        if let Some(due) = wake {
            tx.wake_after(Duration::from_secs_f64((due - now).max(0.0)));
        }
        if start {
            self.search_artwork_games();
            changed = true;
        }

        changed
    }
}
