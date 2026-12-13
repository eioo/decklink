//! Picker result application, debounce and image batching.

use std::time::Duration;

use rune::Tx;

use super::AppState;
use super::picker::SEARCH_DELAY_SECONDS;

impl AppState {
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
            if self.artwork_ui.image_cache.is_none() {
                self.artwork_ui.image_cache =
                    Some(rune::ImageCache::new(std::sync::Arc::new(|| {})));
            }
            if let Some(cache) = &self.artwork_ui.image_cache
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
