//! Saved-artwork deletion and the bounded gallery image set.

use super::AppState;

impl AppState {
    pub fn delete_artwork(&mut self) {
        if self.artwork_ui.delete_busy {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(context) = self.context.clone() else {
            self.artwork_ui.error =
                Some("DeckLink cannot delete artwork without its app context.".to_owned());
            return;
        };
        let candidate_id = group.target.id.clone();
        if !self.artwork_ui.has_artwork(&candidate_id) {
            return;
        }
        self.artwork_ui.delete_busy = true;
        self.artwork_ui.error = None;
        self.artwork_ui.notice = None;
        self.artwork_ui.pending_delete = Some(candidate_id.clone());
        self.artwork_ui
            .clear
            .request((context, candidate_id), |(context, candidate_id)| {
                context.clear_candidate_artwork(candidate_id)
            });
    }

    pub fn open_saved_artwork(&mut self) {
        let Some(group) = self.inspected_group() else {
            return;
        };
        if !self.artwork_ui.has_artwork(&group.target.id) {
            return;
        }
        self.artwork_ui.saved_dialog_open = true;
        self.artwork_ui.images_error = None;
        self.fetch_saved_artwork_images();
    }

    pub fn close_saved_artwork(&mut self, tx: &mut rune::Tx) {
        self.artwork_ui.saved_dialog_open = false;
        tx.return_focus("artwork-view-saved", true);
    }

    fn fetch_saved_artwork_images(&mut self) {
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(artwork) = self.artwork_ui.for_candidate(&group.target.id) else {
            return;
        };
        let mut urls = Vec::new();
        for choice in &artwork.choices {
            if self.artwork_ui.images.contains_key(&choice.asset.url) {
                continue;
            }
            if !urls.iter().any(|url| url == &choice.asset.url) {
                urls.push(choice.asset.url.clone());
            }
        }
        if urls.is_empty() {
            return;
        }
        let Some(context) = self.context.clone() else {
            self.artwork_ui.images_error =
                Some("DeckLink cannot load artwork images without its app context.".to_owned());
            return;
        };
        self.artwork_ui.images_loading = true;
        self.artwork_ui.images_error = None;
        let requests = urls
            .into_iter()
            .map(|url| (url.clone(), url))
            .collect::<Vec<_>>();
        self.artwork_ui
            .image_load
            .request((context, requests), |(context, requests)| {
                context.fetch_artwork(requests)
            });
    }

    pub(super) fn poll_artwork_images(&mut self) -> bool {
        let Some(results) = self.artwork_ui.image_load.take() else {
            return false;
        };
        let mut loaded = 0usize;
        let mut failed = false;
        if self.artwork_ui.image_cache.is_none() {
            self.artwork_ui.image_cache = Some(rune::ImageCache::new(std::sync::Arc::new(|| {})));
        }
        if let Some(cache) = &self.artwork_ui.image_cache {
            for (url, result) in results {
                let Ok(bytes) = result else {
                    failed = true;
                    continue;
                };
                if self.artwork_ui.images.len() >= 128 {
                    self.artwork_ui.images.clear();
                }
                let image = cache.load_scaled(bytes, 960.0, 2.0);
                self.artwork_ui.images.insert(url, image);
                loaded += 1;
            }
        }
        self.artwork_ui.images_loading = false;
        self.artwork_ui.images_error = if loaded == 0 && failed {
            Some("The saved artwork images could not be loaded.".to_owned())
        } else {
            None
        };
        true
    }

    pub(super) fn poll_artwork_clear(&mut self, tx: &mut rune::Tx) -> bool {
        let Some(result) = self.artwork_ui.clear.take() else {
            return false;
        };
        self.artwork_ui.delete_busy = false;
        let deleted = self.artwork_ui.pending_delete.take();
        match result {
            Ok(values) => {
                self.set_selections(values);
                if let Some(candidate_id) = deleted {
                    self.covers.remove(&candidate_id);
                }
                self.artwork_ui.saved_dialog_open = false;
                self.artwork_ui.error = None;
                self.artwork_ui.notice = Some("Artwork removed.".to_owned());
                if self.artwork_ui.picker.is_some() {
                    self.artwork_ui.picker = None;
                    self.artwork_ui.pending_picker_search = None;
                    tx.return_focus("artwork-griddb", true);
                }
            }
            Err(error) => {
                if let Some(picker) = &mut self.artwork_ui.picker {
                    picker.save_error = Some(error.clone());
                }
                self.artwork_ui.error = Some(error);
            }
        }
        true
    }
}
