//! Browsing-cover images, their lazy request queue and bounded image cache.
//!
//! The store is deliberately independent of `AppState`: it owns only the
//! candidate-to-cover mapping, the pending batch and the decoded images. UI
//! code requests a candidate by id; the store deduplicates the request and
//! loads at most one small batch at a time.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use rune::{Image, ImageCache, Latest};

use crate::services::context::{AppContext, ArtworkBatch};

const MAX_COVERS: usize = 256;
const BATCH: usize = 4;
const COVER_SCALE: f32 = 240.0;
const COVER_DENSITY: f32 = 2.0;

#[derive(Default)]
pub(super) struct CoverStore {
    images: HashMap<String, Image>,
    urls: HashMap<String, String>,
    queue: VecDeque<(String, String)>,
    queued: HashSet<String>,
    load: Latest<ArtworkBatch>,
    image_cache: Option<ImageCache>,
    last_used: HashMap<String, u64>,
    tick: u64,
    revision: u64,
    in_flight: bool,
}

impl CoverStore {
    pub(super) fn set_waker(&mut self, waker: rune::Waker) {
        self.load.set_waker(waker.clone());
        self.image_cache = Some(ImageCache::new(waker));
    }

    pub(super) fn replace_urls(&mut self, urls: impl IntoIterator<Item = (String, String)>) {
        let next: HashMap<String, String> = urls.into_iter().collect();
        let stale: Vec<String> = self
            .urls
            .keys()
            .filter(|id| !next.contains_key(*id))
            .cloned()
            .collect();
        for id in stale {
            self.forget(&id);
        }
        for (id, url) in next {
            if self.urls.get(&id) != Some(&url) {
                self.drop_pending(&id);
                self.images.remove(&id);
                self.last_used.remove(&id);
            }
            self.urls.insert(id, url);
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn set_url(&mut self, candidate_id: &str, url: Option<String>) {
        match url {
            Some(url) => {
                if self.urls.get(candidate_id) != Some(&url) {
                    self.drop_pending(candidate_id);
                    self.images.remove(candidate_id);
                    self.last_used.remove(candidate_id);
                }
                self.urls.insert(candidate_id.to_owned(), url);
            }
            None => self.forget(candidate_id),
        }
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn remove(&mut self, candidate_id: &str) {
        self.forget(candidate_id);
        self.revision = self.revision.wrapping_add(1);
    }

    /// Queues a candidate when it has a URL and is not already loaded or queued.
    pub(super) fn request(&mut self, context: Option<&Arc<AppContext>>, candidate_id: &str) {
        if self.images.contains_key(candidate_id) || self.queued.contains(candidate_id) {
            return;
        }
        let Some(url) = self.urls.get(candidate_id).cloned() else {
            return;
        };
        self.queued.insert(candidate_id.to_owned());
        self.queue.push_back((candidate_id.to_owned(), url));
        self.start(context);
    }

    /// Replaces URLs for a set of candidates and requests each changed cover.
    pub(super) fn want_urls(
        &mut self,
        context: Option<&Arc<AppContext>>,
        urls: impl IntoIterator<Item = (String, String)>,
    ) {
        for (candidate_id, url) in urls {
            self.set_url(&candidate_id, Some(url));
            self.request(context, &candidate_id);
        }
    }

    pub(super) fn poll(&mut self, context: Option<&Arc<AppContext>>) -> bool {
        if self.load.is_pending() {
            return false;
        }
        self.in_flight = false;
        let Some(results) = self.load.take() else {
            return false;
        };
        for (candidate_id, result) in results {
            self.queued.remove(&candidate_id);
            let Ok(bytes) = result else {
                continue;
            };
            self.evict_if_needed();
            let Some(cache) = &self.image_cache else {
                continue;
            };
            let image = cache.load_scaled(bytes, COVER_SCALE, COVER_DENSITY);
            self.images.insert(candidate_id.clone(), image);
            self.touch(&candidate_id);
            self.revision = self.revision.wrapping_add(1);
        }
        self.start(context);
        true
    }

    /// Seeds a decoded image for deterministic scenes and tests.
    pub(crate) fn seed_image(&mut self, candidate_id: &str, image: Image) {
        self.evict_if_needed();
        self.images.insert(candidate_id.to_owned(), image);
        self.touch(candidate_id);
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn image(&self, candidate_id: &str) -> Option<&Image> {
        self.images.get(candidate_id)
    }

    fn start(&mut self, context: Option<&Arc<AppContext>>) {
        if self.in_flight {
            return;
        }
        let Some(context) = context.cloned() else {
            return;
        };
        let mut batch = Vec::with_capacity(BATCH);
        while batch.len() < BATCH {
            let Some((candidate_id, url)) = self.queue.pop_front() else {
                break;
            };
            if self.images.contains_key(&candidate_id) {
                self.queued.remove(&candidate_id);
                continue;
            }
            batch.push((candidate_id, url));
        }
        if batch.is_empty() {
            return;
        }
        self.in_flight = true;
        self.load.request((context, batch), |(context, urls)| {
            context.fetch_artwork(urls)
        });
    }

    fn forget(&mut self, candidate_id: &str) {
        self.urls.remove(candidate_id);
        self.images.remove(candidate_id);
        self.last_used.remove(candidate_id);
        self.drop_pending(candidate_id);
    }

    fn drop_pending(&mut self, candidate_id: &str) {
        self.queued.remove(candidate_id);
        self.queue.retain(|(queued, _)| queued != candidate_id);
    }

    fn touch(&mut self, candidate_id: &str) {
        self.tick = self.tick.wrapping_add(1);
        self.last_used.insert(candidate_id.to_owned(), self.tick);
    }

    fn evict_if_needed(&mut self) {
        while self.images.len() >= MAX_COVERS {
            let Some(oldest) = self.oldest_key() else {
                break;
            };
            self.images.remove(&oldest);
            self.last_used.remove(&oldest);
        }
    }

    fn oldest_key(&self) -> Option<String> {
        self.images
            .keys()
            .min_by_key(|id| self.last_used.get(*id).copied().unwrap_or(0))
            .cloned()
    }

    #[cfg(test)]
    pub(super) fn queued_count(&self) -> usize {
        self.queued.len()
    }

    #[cfg(test)]
    pub(super) fn image_count(&self) -> usize {
        self.images.len()
    }

    #[cfg(test)]
    pub(super) fn insert_for_test(&mut self, candidate_id: &str, image: Image) {
        self.evict_if_needed();
        self.images.insert(candidate_id.to_owned(), image);
        self.touch(candidate_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache() -> ImageCache {
        ImageCache::new(std::sync::Arc::new(|| {}))
    }

    #[test]
    fn requests_are_deduplicated_and_urls_are_replaceable() {
        let mut store = CoverStore::default();
        store.set_url("aster", Some("https://example.test/aster.png".to_owned()));
        store.request(None, "aster");
        store.request(None, "aster");
        assert_eq!(store.queued_count(), 1);

        store.set_url("aster", Some("https://example.test/aster-2.png".to_owned()));
        assert_eq!(
            store.queued_count(),
            0,
            "a changed URL drops the stale request"
        );
        store.set_url("aster", None);
        store.request(None, "aster");
        assert_eq!(store.queued_count(), 0, "a removed URL cannot be requested");
    }

    #[test]
    fn replacing_urls_drops_candidates_that_disappeared() {
        let mut store = CoverStore::default();
        store.set_url("aster", Some("https://example.test/aster.png".to_owned()));
        store.set_url("comet", Some("https://example.test/comet.png".to_owned()));
        store.replace_urls(vec![(
            "aster".to_owned(),
            "https://example.test/aster.png".to_owned(),
        )]);

        assert_eq!(store.urls.len(), 1);
        store.request(None, "comet");
        assert_eq!(store.queued_count(), 0);
    }

    #[test]
    fn polling_without_a_finished_batch_is_idle() {
        let mut store = CoverStore::default();
        assert!(!store.poll(None));
    }

    #[test]
    fn a_settled_batch_is_not_dropped_before_poll() {
        use std::time::{Duration, Instant};

        use crate::artwork::cover_cache::CoverCache;
        use crate::services::context::{AppContext, AppPaths};

        let temp = tempfile::tempdir().expect("temp directory");
        let paths = AppPaths {
            config: temp.path().join("config"),
            data: temp.path().join("data"),
            cache: temp.path().join("cache"),
        };
        let cover_cache = CoverCache::new(paths.cache.join("cover-cache"));
        let svg = include_bytes!("../../../../assets/symbols/orbit-original.svg");
        let context = Arc::new(AppContext::new(paths).expect("context"));
        let mut store = CoverStore::default();
        store.set_waker(Arc::new(|| {}));

        for index in 0..5 {
            let id = format!("game-{index}");
            let url = format!("https://example.test/{index}.svg");
            cover_cache.put(&url, svg).expect("cover cache write");
            store.set_url(&id, Some(url));
        }
        for index in 0..4 {
            store.request(Some(&context), &format!("game-{index}"));
        }

        let deadline = Instant::now() + Duration::from_secs(5);
        while store.load.is_pending() {
            assert!(Instant::now() < deadline, "first batch should land");
            std::thread::sleep(Duration::from_millis(5));
        }

        // A newly mounted card requests its cover before the next poll takes
        // the settled batch.
        store.request(Some(&context), "game-4");

        let deadline = Instant::now() + Duration::from_secs(5);
        while store.image_count() < 5 {
            assert!(Instant::now() < deadline, "all covers should load");
            store.poll(Some(&context));
            std::thread::sleep(Duration::from_millis(5));
        }
        for index in 0..5 {
            assert!(
                store.image(&format!("game-{index}")).is_some(),
                "cover {index} should be present"
            );
        }
    }

    #[test]
    fn eviction_removes_the_least_recently_used_cover() {
        let image_cache = cache();
        let mut store = CoverStore::default();
        for index in 0..MAX_COVERS {
            let image = image_cache.rgba(1, 1, vec![0, 0, 0, 0]);
            store.insert_for_test(&format!("game-{index}"), image);
        }
        let image = image_cache.rgba(1, 1, vec![0, 0, 0, 0]);
        store.insert_for_test("newest", image);

        assert_eq!(store.image_count(), MAX_COVERS);
        assert!(store.image("game-0").is_none());
        assert!(store.image("newest").is_some());
    }
}
