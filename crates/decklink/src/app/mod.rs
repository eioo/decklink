pub(crate) mod artwork_bulk;
pub(crate) mod artwork_ui;
pub(crate) mod import_batch;
pub(crate) mod import_ui;
pub(crate) mod inspector;
pub(crate) mod library_view;
mod report;
mod sample;
pub(crate) mod settings;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use rune::{Cx, El, Latest, PopupMenuRequest, TextEdit, col, row};

use self::library_view::{
    LibraryDensity, LibraryFilter, LibraryGroup, LibrarySort, LibraryView, LibraryViewPreferences,
};
pub use self::sample::{
    sample_artwork_assets, sample_artwork_games, sample_artwork_picker, sample_batch_import,
    sample_batch_import_close, sample_batch_import_live, sample_batch_import_results,
    sample_batch_import_running, sample_bulk_artwork, sample_bulk_artwork_results,
    sample_bulk_artwork_running, sample_candidate_artwork, sample_catalog_status,
    sample_compatibility_tools, sample_empty_library, sample_import_backups, sample_import_close,
    sample_import_review, sample_library, sample_roots, sample_scan_job, sample_steam_live_status,
    sample_steam_matches, sample_steam_overview, sample_steam_status,
};
use crate::services::context::{AppContext, AppPaths, ArtworkBatch};
use crate::services::discovery::library::LibrarySnapshot;
use crate::services::discovery::scan::{ScanJobState, ScanJobView};
use crate::steam::live::models::SteamLiveStatus;
use crate::storage::scan_roots::ScanRoot;
use crate::ui;
use crate::ui::theme::{HEADER, Theme};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Library,
    Settings,
}

struct CachedGroups {
    revision: u64,
    query: String,
    filter: LibraryFilter,
    sort: LibrarySort,
    missing_artwork: bool,
    groups: Rc<Vec<LibraryGroup>>,
}

pub struct AppState {
    pub screen: Screen,
    pub context: Option<Arc<AppContext>>,
    pub startup_error: Option<String>,

    pub library: Option<LibrarySnapshot>,
    pub library_loading: bool,
    pub library_error: Option<String>,
    library_load: Latest<Result<LibrarySnapshot, String>>,

    pub roots: Option<Vec<ScanRoot>>,
    pub roots_error: Option<String>,
    roots_load: Latest<Result<Vec<ScanRoot>, String>>,

    pub steam: Option<SteamLiveStatus>,
    pub steam_error: Option<String>,
    steam_load: Latest<Result<SteamLiveStatus, String>>,

    pub settings: settings::SettingsState,

    pub query: TextEdit,
    library_revision: u64,
    groups_cache: RefCell<Option<CachedGroups>>,
    pub artwork: HashMap<String, rune::Image>,
    pub artwork_urls: HashMap<String, String>,
    artwork_queue: VecDeque<(String, String)>,
    artwork_queued: HashSet<String>,
    image_cache: Option<rune::ImageCache>,
    artwork_load: Latest<ArtworkBatch>,
    cover_load: Latest<ArtworkBatch>,
    pub view: LibraryViewPreferences,
    pub selection_mode: bool,
    pub selected: HashSet<String>,
    pub report: report::ReportState,
    pub inspector: inspector::InspectorState,
    pub artwork_ui: artwork_ui::ArtworkUi,
    pub bulk_artwork: artwork_bulk::BulkArtworkState,
    pub import: import_ui::ImportUi,
    pub batch: import_batch::BatchImportState,
    pub scan: Option<ScanJobView>,
    pub scan_notice: Option<String>,
    pub scan_error: Option<String>,
    pub skip_link_visible: bool,
    pub popup_menu: Option<PopupMenuRequest>,
    last_scan_poll: f64,
    last_steam_poll: f64,
    scan_started: bool,
}

impl Default for AppState {
    fn default() -> Self {
        let (context, startup_error) = match AppPaths::discover().and_then(AppContext::new) {
            Ok(context) => (Some(Arc::new(context)), None),
            Err(error) => (None, Some(error)),
        };
        let view = context
            .as_ref()
            .map(|context| LibraryViewPreferences::load(&context.paths.config))
            .unwrap_or_default();
        Self {
            screen: Screen::Library,
            context,
            startup_error,
            library: None,
            library_loading: true,
            library_error: None,
            library_load: Latest::default(),
            roots: None,
            roots_error: None,
            roots_load: Latest::default(),
            steam: None,
            steam_error: None,
            steam_load: Latest::default(),
            settings: settings::SettingsState::default(),
            query: TextEdit::default(),
            library_revision: 0,
            groups_cache: RefCell::new(None),
            artwork: HashMap::new(),
            artwork_urls: HashMap::new(),
            artwork_queue: VecDeque::new(),
            artwork_queued: HashSet::new(),
            image_cache: None,
            artwork_load: Latest::default(),
            cover_load: Latest::default(),
            view,
            selection_mode: false,
            selected: HashSet::new(),
            report: report::ReportState::default(),
            inspector: inspector::InspectorState::default(),
            artwork_ui: artwork_ui::ArtworkUi::default(),
            bulk_artwork: artwork_bulk::BulkArtworkState::default(),
            import: import_ui::ImportUi::default(),
            batch: import_batch::BatchImportState::default(),
            scan: None,
            scan_notice: None,
            scan_error: None,
            skip_link_visible: false,
            popup_menu: None,
            last_scan_poll: 0.0,
            last_steam_poll: 0.0,
            scan_started: false,
        }
    }
}

impl AppState {
    pub fn attach_waker(&mut self, waker: rune::Waker) {
        self.library_load.set_waker(waker.clone());
        self.roots_load.set_waker(waker.clone());
        self.steam_load.set_waker(waker.clone());
        self.artwork_load.set_waker(waker.clone());
        self.cover_load.set_waker(waker.clone());
        self.inspector.set_waker(waker.clone());
        self.artwork_ui.set_waker(waker.clone());
        self.bulk_artwork.set_waker(waker.clone());
        self.import.set_waker(waker.clone());
        self.batch.set_waker(waker.clone());
        self.report.attach_waker(waker.clone());
        self.settings.attach_waker(waker.clone());
        self.image_cache = Some(rune::ImageCache::new(waker));
    }

    pub fn begin_startup(&mut self) {
        let Some(ctx) = self.context.clone() else {
            self.library_loading = false;
            return;
        };
        self.library_loading = true;
        self.library_load.request(ctx.clone(), |ctx| ctx.library());
        self.load_artwork_selections(ctx.clone());
        self.roots_load.request(ctx.clone(), |ctx| ctx.scan_roots());
        self.steam_load
            .request(ctx.clone(), |ctx| ctx.steam_live_status());
        settings::bootstrap_catalog(self);
        match ctx.saved_artwork_urls() {
            Ok(urls) => {
                self.artwork_urls = urls.into_iter().collect();
            }
            Err(error) => self.library_error = Some(error),
        }
    }

    pub fn refresh_steam_live(&mut self) {
        if self.steam_load.is_pending() {
            return;
        }
        let Some(context) = self.context.clone() else {
            return;
        };
        self.steam_load
            .request(context, |context| context.steam_live_status());
    }

    pub fn poll(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let mut changed = false;

        if let Some(result) = self.library_load.take() {
            self.library_loading = false;
            match result {
                Ok(library) => {
                    self.set_library(library);
                    self.library_error = None;
                }
                Err(error) => self.library_error = Some(error),
            }
            changed = true;
        }

        changed |= self.poll_inspector();
        changed |= self.poll_artwork(now, tx);
        changed |= self.poll_bulk_artwork();
        changed |= self.poll_import();
        changed |= self.poll_batch_import();
        changed |= self.poll_report();
        changed |= self.poll_name_feedback(now);

        if let Some(result) = self.roots_load.take() {
            match result {
                Ok(roots) => {
                    self.roots = Some(roots);
                    self.roots_error = None;
                }
                Err(error) => self.roots_error = Some(error),
            }
            changed = true;
        }

        if let Some(result) = self.steam_load.take() {
            match result {
                Ok(status) => {
                    self.steam = Some(status);
                    self.steam_error = None;
                }
                Err(error) => self.steam_error = Some(error),
            }
            changed = true;
        }

        if let Some(results) = self.artwork_load.take() {
            if let Some(cache) = &self.image_cache {
                for (candidate_id, result) in results {
                    let Ok(bytes) = result else { continue };
                    if self.artwork.len() >= 256 {
                        self.artwork.clear();
                    }
                    let image = cache.load_scaled(bytes, 240.0, 2.0);
                    self.artwork.insert(candidate_id, image);
                }
            }
            changed = true;
        }

        if let Some(results) = self.cover_load.take() {
            for (candidate_id, result) in results {
                self.artwork_queued.remove(&candidate_id);
                let Ok(bytes) = result else { continue };
                let Some(cache) = &self.image_cache else {
                    continue;
                };
                if self.artwork.len() >= 256 {
                    self.artwork.clear();
                }
                let image = cache.load_scaled(bytes, 240.0, 2.0);
                self.artwork.insert(candidate_id, image);
            }
            changed = true;
            self.start_cover_load();
        }

        changed |= settings::poll(self, now);
        self.maybe_start_scan();
        if self.scan.is_some() && now - self.last_scan_poll >= 0.25 {
            self.last_scan_poll = now;
            changed |= self.poll_scan();
        }

        if steam_refresh_due(now, self.last_steam_poll, self.steam_load.is_pending()) {
            self.last_steam_poll = now;
            self.refresh_steam_live();
            changed = true;
        }

        if changed {
            tx.instant();
        }
        changed
    }

    fn maybe_start_scan(&mut self) {
        if self.scan_started || self.scan.is_some() {
            return;
        }
        let Some(ctx) = self.context.clone() else {
            return;
        };
        let Some(roots) = self.roots.as_ref() else {
            return;
        };
        if roots.is_empty() {
            return;
        }
        self.scan_started = true;
        match ctx.start_scan() {
            Ok(job) => {
                self.scan_error = None;
                self.scan_notice = Some("Scanning approved folders".to_owned());
                self.scan = Some(job);
            }
            Err(error) => self.scan_error = Some(error),
        }
    }

    fn poll_scan(&mut self) -> bool {
        let Some(ctx) = self.context.clone() else {
            return false;
        };
        let Some(job_id) = self.scan.as_ref().map(|job| job.job_id.clone()) else {
            return false;
        };
        let Ok(job) = ctx.scan_status(job_id) else {
            return false;
        };
        let done = job.state != ScanJobState::Running;
        let outcome = job.clone();
        self.scan = Some(job);
        if done {
            self.scan = None;
            self.apply_scan_outcome(&outcome);
            self.library_load.request(ctx, |ctx| ctx.library());
            self.library_loading = true;
        }
        true
    }

    fn apply_scan_outcome(&mut self, job: &ScanJobView) {
        match job.state {
            ScanJobState::Running => {}
            ScanJobState::Completed => {
                self.scan_notice = None;
                self.scan_error = None;
            }
            ScanJobState::Cancelled => {
                self.scan_notice = Some("Scan cancelled.".to_owned());
                self.scan_error = None;
            }
            ScanJobState::Failed => {
                self.scan_notice = None;
                self.scan_error = Some(
                    job.error
                        .clone()
                        .unwrap_or_else(|| "The scan failed.".to_owned()),
                );
            }
        }
    }

    pub fn refresh_library(&mut self) {
        let Some(ctx) = self.context.clone() else {
            return;
        };
        self.library_loading = true;
        self.library_load.request(ctx, |ctx| ctx.library());
    }

    pub fn refresh_roots(&mut self) {
        let Some(context) = self.context.clone() else {
            return;
        };
        self.roots_load
            .request(context, |context| context.scan_roots());
    }

    pub fn rescan(&mut self) {
        if self.scan.is_some() {
            return;
        }
        self.scan_started = false;
        self.scan_notice = None;
        self.scan_error = None;
        self.maybe_start_scan();
    }

    pub fn cancel_scan(&mut self) {
        let Some(ctx) = self.context.clone() else {
            return;
        };
        let Some(job_id) = self.scan.as_ref().map(|job| job.job_id.clone()) else {
            return;
        };
        let _ = ctx.cancel_scan(job_id);
        self.scan_notice = Some("Cancelling scan".to_owned());
    }

    pub fn open_settings(&mut self) {
        self.screen = Screen::Settings;
        settings::open(self);
    }

    pub fn request_artwork(&mut self, candidate_id: &str) {
        if self.artwork.contains_key(candidate_id) || self.artwork_queued.contains(candidate_id) {
            return;
        }
        let Some(url) = self.artwork_urls.get(candidate_id).cloned() else {
            return;
        };
        self.artwork_queued.insert(candidate_id.to_owned());
        self.artwork_queue.push_back((candidate_id.to_owned(), url));
        self.start_cover_load();
    }

    fn start_cover_load(&mut self) {
        if self.cover_load.is_pending() {
            return;
        }
        let Some(context) = self.context.clone() else {
            return;
        };
        let mut batch = Vec::new();
        while batch.len() < 4 {
            let Some((candidate_id, url)) = self.artwork_queue.pop_front() else {
                break;
            };
            if self.artwork.contains_key(&candidate_id) {
                self.artwork_queued.remove(&candidate_id);
                continue;
            }
            batch.push((candidate_id, url));
        }
        if batch.is_empty() {
            return;
        }
        self.cover_load
            .request((context, batch), |(context, batch)| {
                context.fetch_artwork(batch)
            });
    }

    pub fn artwork_for(&self, candidate_id: &str) -> Option<&rune::Image> {
        self.artwork.get(candidate_id)
    }

    pub(super) fn mark_candidate_imported(&mut self, candidate_id: &str) {
        let Some(library) = self.library.as_mut() else {
            return;
        };
        let Some(candidate) = library
            .candidates
            .iter_mut()
            .find(|candidate| candidate.id == candidate_id)
        else {
            return;
        };
        if candidate.status != crate::discovery::candidate::CandidateStatus::InSteam {
            candidate.status = crate::discovery::candidate::CandidateStatus::InSteam;
            self.library_revision = self.library_revision.wrapping_add(1);
            *self.groups_cache.borrow_mut() = None;
            self.reset_unavailable_filter();
        }
    }

    pub fn groups(&self) -> Rc<Vec<LibraryGroup>> {
        let Some(library) = &self.library else {
            return Rc::new(Vec::new());
        };
        let query = self.query.text.clone();
        let missing_artwork = self.view.missing_artwork;
        {
            let cache = self.groups_cache.borrow();
            if let Some(cached) = cache.as_ref()
                && cached.revision == self.library_revision
                && cached.query == query
                && cached.filter == self.view.filter
                && cached.sort == self.view.sort
                && cached.missing_artwork == missing_artwork
            {
                return Rc::clone(&cached.groups);
            }
        }
        let mut groups = library_view::groups(library, self.view, &query);
        if missing_artwork {
            groups.retain(|group| !self.artwork_ui.has_artwork(&group.target.id));
        }
        let groups = Rc::new(groups);
        *self.groups_cache.borrow_mut() = Some(CachedGroups {
            revision: self.library_revision,
            query,
            filter: self.view.filter,
            sort: self.view.sort,
            missing_artwork,
            groups: Rc::clone(&groups),
        });
        groups
    }

    pub fn has_status_group(&self, status: crate::discovery::candidate::CandidateStatus) -> bool {
        let Some(library) = &self.library else {
            return false;
        };
        let preferences = LibraryViewPreferences {
            filter: LibraryFilter::All,
            ..self.view
        };
        library_view::groups(library, preferences, "")
            .iter()
            .any(|group| group.target.status == status)
    }

    fn reset_unavailable_filter(&mut self) {
        if self.view.filter == LibraryFilter::Conflict
            && !self.has_status_group(crate::discovery::candidate::CandidateStatus::Conflict)
        {
            self.view.filter = LibraryFilter::All;
            self.save_view();
        }
    }

    pub fn total_group_count(&self) -> usize {
        let Some(library) = &self.library else {
            return 0;
        };
        library
            .candidates
            .iter()
            .filter(|candidate| !candidate.auxiliary && !candidate.ignored)
            .map(|candidate| candidate.installation_id.as_str())
            .collect::<HashSet<_>>()
            .len()
    }

    fn set_library(&mut self, library: LibrarySnapshot) {
        if !self.selected.is_empty() {
            let available: HashSet<&str> = library
                .candidates
                .iter()
                .filter(|candidate| !candidate.auxiliary && !candidate.ignored)
                .map(|candidate| candidate.id.as_str())
                .collect();
            self.selected.retain(|id| available.contains(id.as_str()));
        }
        self.library = Some(library);
        self.library_revision = self.library_revision.wrapping_add(1);
        *self.groups_cache.borrow_mut() = None;
        self.reset_unavailable_filter();
        if self.report.open
            && let Some(library) = &self.library
        {
            self.report.sync(library);
        }
    }

    pub fn set_filter(&mut self, filter: LibraryFilter) {
        if self.view.filter != filter {
            self.view.filter = filter;
            self.save_view();
        }
    }

    pub fn toggle_missing_artwork(&mut self) {
        self.view.missing_artwork = !self.view.missing_artwork;
        *self.groups_cache.borrow_mut() = None;
        self.save_view();
    }

    pub fn missing_artwork(&self) -> bool {
        self.view.missing_artwork
    }

    pub fn cycle_sort(&mut self) {
        self.view.sort = self.view.sort.next();
        self.save_view();
    }

    pub fn toggle_view(&mut self) {
        self.view.view = match self.view.view {
            LibraryView::Grid => LibraryView::List,
            LibraryView::List => LibraryView::Grid,
        };
        self.save_view();
    }

    pub fn cycle_density(&mut self) {
        self.view.density = self.view.density.next();
        self.save_view();
    }

    fn save_view(&self) {
        if let Some(context) = &self.context {
            let _ = self.view.save(&context.paths.config);
        }
    }

    pub fn toggle_selection_mode(&mut self, tx: &mut rune::Tx) {
        self.selection_mode = !self.selection_mode;
        if !self.selection_mode {
            self.selected.clear();
            tx.return_focus("selection-toggle", true);
        }
    }

    pub fn toggle_selection(&mut self, id: &str) {
        if !self.selection_mode {
            return;
        }
        let selectable = self.library.as_ref().is_some_and(|library| {
            library.candidates.iter().any(|candidate| {
                candidate.id == id
                    && candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
        });
        if !selectable {
            return;
        }
        if !self.selected.insert(id.to_owned()) {
            self.selected.remove(id);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    pub fn visible_selectable_ids(&self) -> Vec<String> {
        let groups = self.groups();
        groups
            .iter()
            .flat_map(|group| group.targets.iter())
            .filter(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
            .map(|candidate| candidate.id.clone())
            .collect()
    }

    pub fn all_visible_selected(&self) -> bool {
        let ids = self.visible_selectable_ids();
        !ids.is_empty() && ids.iter().all(|id| self.selected.contains(id))
    }

    pub fn toggle_visible_selection(&mut self) {
        if !self.selection_mode {
            return;
        }
        let ids = self.visible_selectable_ids();
        if ids.is_empty() {
            return;
        }
        if self.all_visible_selected() {
            for id in ids {
                self.selected.remove(&id);
            }
        } else {
            self.selected.extend(ids);
        }
    }

    pub fn hidden_selected_count(&self) -> usize {
        if self.selected.is_empty() {
            return 0;
        }
        let groups = self.groups();
        let visible: HashSet<&str> = groups
            .iter()
            .flat_map(|group| {
                std::iter::once(group.id.as_str())
                    .chain(group.targets.iter().map(|target| target.id.as_str()))
            })
            .collect();
        self.selected
            .iter()
            .filter(|id| !visible.contains(id.as_str()))
            .count()
    }

    pub fn show_all_selected(&mut self) {
        self.query = TextEdit::new("");
        self.set_filter(LibraryFilter::All);
    }

    pub fn sort(&self) -> LibrarySort {
        self.view.sort
    }

    pub fn density(&self) -> LibraryDensity {
        self.view.density
    }

    pub fn view_mode(&self) -> LibraryView {
        self.view.view
    }

    pub fn filter(&self) -> LibraryFilter {
        self.view.filter
    }
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    static THEME: OnceLock<Theme> = OnceLock::new();
    let t = *THEME.get_or_init(Theme::dark);
    let (width, height) = cx.window_size();
    let compact = width < 768.0;
    let narrow = width < 1100.0;

    let body = match s.screen {
        Screen::Library => ui::library::view(s, &t, narrow, width),
        Screen::Settings => ui::settings::view(s, &t, narrow, width),
    };

    let mut root = col()
        .key("app")
        .w_full()
        .h_full()
        .radius(12.0)
        .clip_rounded(12.0)
        .fill(t.window)
        .child(ui::skip_link(s, &t))
        .child(ui::header::view(s, cx, &t, compact))
        .child(if compact {
            ui::nav::mobile(s, &t)
        } else {
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(ui::nav::rail(s, &t))
                .child(ui::content(body))
        });

    if s.screen == Screen::Library
        && let Some(group) = s.inspected_group()
    {
        root = root.child(
            rune::el()
                .key("inspector-scrim")
                .pin(Some(0.0), Some(HEADER), Some(0.0), Some(0.0))
                .fill(rune::Color::BLACK.alpha(0.45))
                .on_press(|s: &mut AppState| s.request_close_inspector()),
        );
        root = root.child(ui::inspector::view(
            s,
            &t,
            &group,
            compact,
            cx.is_reduced_motion(),
        ));
    }
    for dialog in ui::artwork::dialogs(s, &t, height) {
        root = root.child(dialog);
    }
    if let Some(dialog) = ui::import::dialog(s, &t, height) {
        root = root.child(dialog);
    }
    if let Some(dialog) = ui::import::batch_dialog(s, &t, height) {
        root = root.child(dialog);
    }
    if let Some(dialog) = ui::artwork::bulk_dialog(s, &t, height) {
        root = root.child(dialog);
    }
    for layer in ui::popup_menu::layers(s, &t, width, height) {
        root = root.child(layer);
    }
    root
}

fn steam_refresh_due(now: f64, last: f64, pending: bool) -> bool {
    !pending && now - last >= 45.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    fn sample_state() -> AppState {
        AppState {
            context: None,
            library: Some(sample_library()),
            roots: Some(sample_roots()),
            library_loading: false,
            view: Default::default(),
            ..AppState::default()
        }
    }

    #[test]
    fn selection_only_accepts_discovered_candidates_and_toggles() {
        let mut state = sample_state();
        state.selection_mode = true;
        let discovered = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
            .unwrap()
            .id
            .clone();
        let in_steam = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::InSteam
            })
            .unwrap()
            .id
            .clone();

        state.toggle_selection(&discovered);
        assert!(state.selected.contains(&discovered));
        state.toggle_selection(&discovered);
        assert!(state.selected.is_empty());
        state.toggle_selection(&in_steam);
        assert!(state.selected.is_empty());
    }

    #[test]
    fn exiting_selection_from_the_footer_restores_toggle_focus() {
        let mut state = sample_state();
        let discovered = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
            .unwrap()
            .id
            .clone();
        state.selection_mode = true;
        state.selected.insert(discovered);
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("selection-footer").is_some());
        runtime.click("exit-selection");
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| {
            assert!(!s.selection_mode);
            assert!(s.selected.is_empty());
        });
        assert_eq!(runtime.presented_focus_key(), Some("selection-toggle"));
    }

    #[test]
    fn navigation_opens_settings_and_returns_to_the_library() {
        let state = sample_state();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        runtime.click("nav-settings");
        runtime.frame(1.0);
        assert!(runtime.find("settings-screen").is_some());
        runtime.click("nav-library");
        runtime.frame(2.0);
        assert!(runtime.find("library-screen").is_some());
    }

    #[test]
    fn empty_library_opens_settings_from_its_action() {
        let mut library = sample_library();
        library.candidates.clear();
        library.installations.clear();
        let state = AppState {
            context: None,
            library: Some(library),
            roots: Some(Vec::new()),
            library_loading: false,
            view: Default::default(),
            ..AppState::default()
        };
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("open-settings").is_some());
        runtime.click("open-settings");
        runtime.frame(1.0);
        assert!(runtime.find("settings-screen").is_some());
    }

    #[test]
    fn catalog_status_appears_only_while_working() {
        let mut state = sample_state();
        state.settings.catalog = Some(sample_catalog_status());
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("library-catalog").is_none());

        runtime.update(|s: &mut AppState, _| {
            let status = s.settings.catalog.as_mut().unwrap();
            status.ready = false;
            status.refreshing = true;
            status.phase = "downloading";
            status.downloaded_bytes = 47_000_000;
            status.total_bytes = Some(112_000_000);
        });
        runtime.frame(1.0);
        assert!(runtime.find("library-catalog").is_some());
        assert!(runtime.find("catalog-retry").is_none());

        let toolbar_y = runtime.find("library-toolbar").unwrap().1;
        runtime.update(|s: &mut AppState, _| {
            let status = s.settings.catalog.as_mut().unwrap();
            status.refreshing = false;
            status.phase = "error";
            status.last_error = Some("The catalog manifest could not be downloaded.".to_owned());
        });
        runtime.frame(2.0);
        assert!(runtime.find("catalog-retry").is_some());
        assert_eq!(runtime.find("library-toolbar").unwrap().1, toolbar_y);
    }

    #[test]
    fn failed_catalog_update_offers_retry() {
        let mut state = sample_state();
        let mut status = sample_catalog_status();
        status.ready = false;
        status.refreshing = false;
        status.phase = "error";
        status.last_error = Some("The catalog manifest could not be downloaded.".to_owned());
        state.settings.catalog = Some(status);
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("library-catalog").is_some());
        assert!(runtime.find("catalog-retry").is_some());
    }

    #[test]
    fn settings_scene_renders_steam_targets_roots_and_catalog() {
        let mut state = sample_state();
        state.screen = Screen::Settings;
        state.settings.steam = Some(sample_steam_overview());
        state.settings.catalog = Some(sample_catalog_status());
        state.settings.artwork_status = Some(crate::services::artwork::ArtworkKeyStatus {
            configured: true,
            storage: "keyring",
        });
        state.settings.artwork_status_loading = false;
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("settings-screen").is_some());
        assert!(
            runtime
                .find("steam-install-/home/player/.steam/steam")
                .is_some()
        );
        assert!(runtime.find("use-steam-account-987654321").is_some());
        assert!(
            runtime
                .find("remove-scan-root-/home/player/Games")
                .is_some()
        );
        assert!(runtime.find("settings-add-folder").is_some());
        assert!(runtime.find("catalog-refresh").is_some());
        assert!(runtime.find("settings-catalog").is_some());
        assert!(runtime.find("settings-artwork-source").is_some());
        assert!(runtime.find("settings-artwork-test").is_some());
        assert!(runtime.find("settings-artwork-clear").is_some());
    }

    fn artwork_picker_state() -> AppState {
        let mut state = sample_state();
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        state
            .artwork_ui
            .selections
            .insert(id.clone(), sample_candidate_artwork(&id, "Celeste"));
        state.artwork_ui.picker = Some(sample_artwork_picker(&id, "Celeste"));
        state
    }

    fn inspector_artwork_state() -> AppState {
        let mut state = sample_state();
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        state
            .artwork_ui
            .selections
            .insert(id.clone(), sample_candidate_artwork(&id, "Celeste"));
        state
    }

    #[test]
    fn name_change_highlight_expires_and_respects_reduced_motion() {
        let mut runtime = Runtime::new(
            inspector_artwork_state(),
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.update(|s: &mut AppState, _| {
            s.inspector.name_feedback_until = Some(7.0);
            s.inspector.name_feedback_id = 7;
        });
        runtime.frame(0.0);
        assert!(runtime.find("inspector-name-highlight-7").is_some());

        runtime.set_system_reduced_motion(true);
        runtime.frame(1.0);
        assert!(runtime.find("inspector-name-highlight-7").is_none());

        runtime.set_system_reduced_motion(false);
        runtime.frame(2.0);
        assert!(runtime.find("inspector-name-highlight-7").is_some());

        runtime.update(|s: &mut AppState, _| {
            assert!(!s.poll_name_feedback(6.0));
            assert!(s.poll_name_feedback(8.0));
            assert!(s.inspector.name_feedback_until.is_none());
        });
    }

    #[test]
    fn saved_artwork_and_match_dialog_return_focus() {
        let mut runtime = Runtime::new(
            inspector_artwork_state(),
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        runtime.click("artwork-view-saved");
        runtime.frame(1.0);
        assert!(runtime.find("saved-artwork-dialog").is_some());
        runtime.click("saved-artwork-close");
        runtime.frame(2.0);
        assert!(runtime.find("saved-artwork-dialog").is_none());
        assert_eq!(runtime.presented_focus_key(), Some("artwork-view-saved"));

        runtime.update(|s: &mut AppState, _| {
            s.artwork_ui.match_dialog = Some(crate::app::artwork_ui::SteamMatchDialog {
                query: TextEdit::new("Celeste"),
                candidates: sample_steam_matches(),
                update_name: true,
                error: None,
            });
        });
        runtime.frame(3.0);
        assert!(runtime.find("steam-match-dialog").is_some());
        runtime.click("steam-match-close");
        runtime.frame(4.0);
        assert!(runtime.find("steam-match-dialog").is_none());
        assert_eq!(runtime.presented_focus_key(), Some("artwork-official"));
    }

    #[test]
    fn artwork_picker_fits_both_target_sizes_and_switches_categories() {
        for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
            let mut runtime = Runtime::new(
                artwork_picker_state(),
                view,
                (width, height),
                Env {
                    system_dark: true,
                    scale: 1.0,
                },
            );
            runtime.frame(0.0);
            assert!(runtime.find("artwork-picker").is_some());
            assert!(runtime.find("artwork-picker-query").is_some());
            assert!(runtime.find("artwork-picker-search").is_some());
            assert!(runtime.find("artwork-picker-save").is_some());
            assert!(runtime.find("artwork-picker-clear").is_some());
            assert!(runtime.find("artwork-picker-match").is_some());
            assert!(runtime.find("artwork-category-portrait").is_some());
            assert!(runtime.find("artwork-asset-100").is_some());

            for (index, (category, asset)) in [
                ("portrait", "artwork-asset-100"),
                ("landscape", "artwork-asset-200"),
                ("hero", "artwork-asset-300"),
                ("logo", "artwork-asset-400"),
                ("icon", "artwork-asset-500"),
            ]
            .into_iter()
            .enumerate()
            {
                runtime.click(&format!("artwork-category-{category}"));
                runtime.frame(1.0 + index as f64);
                assert!(runtime.find(asset).is_some(), "category {category}");
            }

            runtime.click("artwork-category-landscape");
            runtime.frame(6.0);
            assert!(runtime.find("artwork-asset-200").is_some());
            assert!(runtime.find("artwork-asset-100").is_none());

            runtime.click("artwork-asset-200");
            runtime.frame(7.0);
            runtime.update(|s: &mut AppState, _| {
                let picker = s.artwork_ui.picker.as_ref().expect("picker");
                assert!(
                    picker
                        .choices
                        .contains_key(&crate::artwork::model::ArtworkCategory::Landscape)
                );
                assert_eq!(picker.choices.len(), 3);
            });

            runtime.click("artwork-picker-save");
            runtime.frame(8.0);
            runtime.update(|s: &mut AppState, _| {
                let picker = s.artwork_ui.picker.as_ref().expect("picker");
                assert!(
                    picker
                        .save_error
                        .as_deref()
                        .is_some_and(|error| error.contains("app context"))
                );
            });

            runtime.click("artwork-picker-close");
            runtime.frame(9.0);
            assert!(runtime.find("artwork-picker").is_none());
        }
    }

    #[test]
    fn artwork_picker_lists_matches_without_auto_selecting() {
        let mut state = artwork_picker_state();
        let picker = state.artwork_ui.picker.as_mut().expect("picker");
        picker.query_dirty = true;
        picker.auto_search = false;
        picker.games = sample_artwork_games();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("artwork-picker-game-5678").is_some());
        runtime.update(|s: &mut AppState, _| {
            let picker = s.artwork_ui.picker.as_ref().expect("picker");
            assert_eq!(picker.game.as_ref().map(|game| game.id), Some(1234));
        });

        runtime.click("artwork-picker-game-5678");
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| {
            let picker = s.artwork_ui.picker.as_ref().expect("picker");
            assert_eq!(picker.game.as_ref().map(|game| game.id), Some(5678));
            assert!(picker.choices.is_empty());
            assert!(!picker.query_dirty);
        });
    }

    #[test]
    fn artwork_picker_without_a_key_hides_search_and_gallery() {
        let mut state = artwork_picker_state();
        let picker = state.artwork_ui.picker.as_mut().expect("picker");
        picker.key_status = Some(crate::services::artwork::ArtworkKeyStatus {
            configured: false,
            storage: "session",
        });
        picker.key_loading = false;
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("artwork-picker").is_some());
        assert!(runtime.find("artwork-picker-query").is_none());
        assert!(runtime.find("artwork-category-portrait").is_none());
        assert!(runtime.find("artwork-picker-clear").is_some());
    }

    #[test]
    fn report_keeps_the_shelf_scrollable() {
        let mut state = sample_state();
        state.report.open = true;
        state.report.sync(state.library.as_ref().unwrap());
        let last = state.groups().last().unwrap().id.clone();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        runtime.update(|_, tx| tx.scroll_to_bottom_instant("library-shelf"));
        runtime.frame(1.0);
        assert!(runtime.find(&format!("game-{last}")).is_some());
    }

    #[test]
    fn toolbar_report_toggle_opens_and_closes_the_report() {
        let state = sample_state();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        runtime.click("library-report");
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| assert!(s.report.open));
        assert!(runtime.find("library-report-section").is_some());
        assert!(runtime.find("report-close").is_some());
        assert_eq!(runtime.presented_focus_key(), Some("report-close"));
        runtime.click("library-report");
        runtime.frame(2.0);
        runtime.update(|s: &mut AppState, _| assert!(!s.report.open));
        assert_eq!(runtime.presented_focus_key(), Some("library-report"));
    }

    #[test]
    fn report_opens_from_the_inspector_and_returns_focus_to_the_toolbar() {
        let mut state = sample_state();
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        state.inspector.detection_open = true;
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("inspector-detection-report").is_some());
        runtime.update(|_, tx| tx.scroll_to_bottom_instant("inspector-body"));
        runtime.frame(0.5);
        runtime.click("inspector-detection-report");
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| {
            assert!(s.report.open);
            assert!(!s.inspector.is_open());
        });
        assert!(runtime.find("library-report-section").is_some());
        assert!(runtime.find("report-close").is_some());

        let installation = runtime
            .state
            .library
            .as_ref()
            .unwrap()
            .installations
            .first()
            .unwrap()
            .id
            .clone();
        runtime.click(&format!("report-evidence-{installation}"));
        runtime.frame(2.0);
        runtime.update(|s: &mut AppState, _| {
            assert!(s.report.evidence.contains(&installation));
        });

        runtime.click("report-close");
        runtime.frame(3.0);
        runtime.update(|s: &mut AppState, _| assert!(!s.report.open));
        assert_eq!(runtime.presented_focus_key(), Some("library-report"));
    }

    #[test]
    fn report_decisions_edit_locally_and_report_missing_context() {
        let mut state = sample_state();
        state.report.open = true;
        state.report.sync(state.library.as_ref().unwrap());
        let installation = state
            .library
            .as_ref()
            .unwrap()
            .installations
            .first()
            .unwrap()
            .clone();
        let targets: Vec<String> = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .filter(|candidate| candidate.installation_id == installation.id)
            .map(|candidate| candidate.id.clone())
            .collect();
        let first = targets.first().unwrap().clone();
        let second = targets.get(1).cloned().unwrap_or_else(|| first.clone());
        state.set_report_preferred(&installation.id, &second);
        assert_eq!(
            state.report.drafts[&installation.id].preferred.as_deref(),
            Some(second.as_str())
        );
        let alternative = state.report.drafts[&installation.id]
            .alternative
            .contains(&first);
        state.toggle_report_alternative(&installation.id, &first);
        assert_eq!(
            state.report.drafts[&installation.id]
                .alternative
                .contains(&first),
            !alternative
        );
        let ignored = state.report.drafts[&installation.id]
            .ignored
            .contains(&first);
        state.toggle_report_ignored(&installation.id, &first);
        assert_eq!(
            state.report.drafts[&installation.id]
                .ignored
                .contains(&first),
            !ignored
        );
        let confirmed = state.report.drafts[&installation.id].confirmed;
        state.toggle_report_confirmed(&installation.id);
        assert_eq!(state.report.drafts[&installation.id].confirmed, !confirmed);

        let draft = state.report.drafts.get_mut(&installation.id).unwrap();
        draft.title = rune::TextEdit::new("Celeste Prime");
        draft.app_id = rune::TextEdit::new("123");
        draft.sgdb_id = rune::TextEdit::new("456");
        draft.sgdb_name = rune::TextEdit::new("Celeste SGDB");
        let edit = state.report_edit(&installation.id).unwrap();
        assert_eq!(edit.title.as_deref(), Some("Celeste Prime"));
        assert_eq!(edit.app_id, Some(123));
        assert_eq!(edit.sgdb_game_id, Some(456));
        assert_eq!(edit.sgdb_name.as_deref(), Some("Celeste SGDB"));
        assert_eq!(
            edit.preferred_target
                .as_ref()
                .map(|target| target.id.as_str()),
            Some(second.as_str())
        );
        assert_eq!(edit.confirmed, !confirmed);

        state.save_report_installation(&installation.id);
        assert!(
            state
                .report
                .error
                .as_ref()
                .is_some_and(|error| error.text.contains("app context"))
        );
        state.validate_report_installation(&installation.id);
        assert!(
            state
                .report
                .error
                .as_ref()
                .is_some_and(|error| error.text.contains("app context"))
        );

        state
            .report
            .drafts
            .get_mut(&installation.id)
            .unwrap()
            .app_id = rune::TextEdit::new("not-a-number");
        state.save_report_installation(&installation.id);
        assert!(
            state
                .report
                .error
                .as_ref()
                .is_some_and(|error| error.text.contains("numeric local App ID"))
        );
    }

    #[test]
    fn report_form_renders_decision_controls_and_toggles_targets() {
        let mut state = sample_state();
        state.report.open = true;
        state.report.sync(state.library.as_ref().unwrap());
        let installation = state
            .library
            .as_ref()
            .unwrap()
            .installations
            .first()
            .unwrap()
            .id
            .clone();
        let target = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.installation_id == installation)
            .unwrap()
            .id
            .clone();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(
            runtime
                .find(&format!("report-decisions-{installation}"))
                .is_some()
        );
        assert!(
            runtime
                .find(&format!("report-title-{installation}"))
                .is_some()
        );
        assert!(
            runtime
                .find(&format!("report-save-{installation}"))
                .is_some()
        );
        assert!(
            runtime
                .find(&format!("report-validate-{installation}"))
                .is_some()
        );
        assert!(
            runtime
                .find(&format!("report-confirmed-{installation}"))
                .is_some()
        );
        let alternative = runtime
            .state
            .report
            .drafts
            .get(&installation)
            .unwrap()
            .alternative
            .contains(&target);
        runtime.click(&format!("report-alternative-{target}"));
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| {
            assert_eq!(
                s.report.drafts[&installation].alternative.contains(&target),
                !alternative
            );
        });
        runtime.click(&format!("report-save-{installation}"));
        runtime.frame(2.0);
        assert!(
            runtime
                .find(&format!("report-error-{installation}"))
                .is_some()
        );
    }

    #[test]
    fn status_rail_keeps_warnings_beside_notices_and_splits_scan_counts() {
        let mut state = sample_state();
        if let Some(library) = state.library.as_mut() {
            library.warnings = vec!["One installation needs review".to_owned()];
        }
        state.scan_notice = Some("Scan finished".to_owned());
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        let text = |runtime: &Runtime<AppState>, key: &str| {
            runtime
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some(key))
                .and_then(|element| element.text)
        };
        assert_eq!(
            text(&runtime, "library-status-message").as_deref(),
            Some("Scan finished")
        );
        assert_eq!(
            text(&runtime, "library-status-warning").as_deref(),
            Some("One installation needs review")
        );

        runtime.update(|s: &mut AppState, _| {
            s.scan = Some(ScanJobView {
                job_id: "scan-1".to_owned(),
                state: ScanJobState::Running,
                progress: crate::discovery::scanner::ScanProgress::default(),
                snapshot: None,
                error: None,
            });
            s.scan_notice = None;
        });
        runtime.frame(1.0);
        assert_eq!(
            text(&runtime, "library-status-message").as_deref(),
            Some("Scanning")
        );
        assert_eq!(
            text(&runtime, "library-status-progress").as_deref(),
            Some("Reading approved folders…")
        );

        runtime.update(|s: &mut AppState, _| {
            if let Some(scan) = s.scan.as_mut() {
                scan.progress = crate::discovery::scanner::ScanProgress {
                    directories_visited: 2,
                    files_inspected: 10,
                    candidates_found: 3,
                    ..Default::default()
                };
            }
        });
        runtime.frame(2.0);
        assert_eq!(
            text(&runtime, "library-status-progress").as_deref(),
            Some("2 folders · 10 files · 3 candidates")
        );
        assert_eq!(
            text(&runtime, "library-status-warning").as_deref(),
            Some("One installation needs review")
        );
    }

    #[test]
    fn status_rail_keeps_catalog_amount_inside_a_960_window() {
        let mut state = sample_state();
        if let Some(library) = state.library.as_mut() {
            library.warnings = vec!["One installation needs review".to_owned()];
        }
        state.scan_notice = Some("Scan finished · 12 games found".to_owned());
        let mut catalog = sample_catalog_status();
        catalog.ready = false;
        catalog.refreshing = true;
        catalog.phase = "downloading";
        catalog.downloaded_bytes = 47_000_000;
        catalog.total_bytes = Some(112_000_000);
        state.settings.catalog = Some(catalog);
        state.settings.catalog_loading = false;
        let mut runtime = Runtime::new(
            state,
            view,
            (960.0, 600.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        let amount = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("library-catalog-amount"))
            .expect("catalog amount");
        assert!(amount.rect[2] > 0.0);
        assert!(amount.rect[0] + amount.rect[2] <= 960.0 + 0.5);
    }

    #[test]
    fn report_tab_traversal_reaches_target_controls_in_order() {
        let state = sample_state();
        let installation = state
            .library
            .as_ref()
            .unwrap()
            .installations
            .first()
            .unwrap()
            .id
            .clone();
        let targets: Vec<String> = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .filter(|candidate| candidate.installation_id == installation)
            .map(|candidate| candidate.id.clone())
            .collect();
        let first = targets.first().unwrap().clone();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        runtime.click("library-report");
        runtime.frame(1.0);
        assert_eq!(runtime.presented_focus_key(), Some("report-close"));
        let tab = |runtime: &mut Runtime<AppState>| {
            runtime.key(KeyEvent {
                key: Key::Tab,
                mods: Mods::default(),
            });
            runtime.frame(2.0);
        };
        tab(&mut runtime);
        assert_eq!(
            runtime.presented_focus_key(),
            Some(format!("report-preferred-{first}").as_str())
        );
        tab(&mut runtime);
        assert_eq!(
            runtime.presented_focus_key(),
            Some(format!("report-alternative-{first}").as_str())
        );
        tab(&mut runtime);
        assert_eq!(
            runtime.presented_focus_key(),
            Some(format!("report-ignore-{first}").as_str())
        );
        runtime.key(KeyEvent {
            key: Key::Tab,
            mods: Mods {
                shift: true,
                ..Mods::default()
            },
        });
        runtime.frame(2.0);
        assert_eq!(
            runtime.presented_focus_key(),
            Some(format!("report-alternative-{first}").as_str())
        );
    }

    #[test]
    fn scan_outcomes_set_cancellation_notices_and_failures() {
        let mut state = sample_state();
        let job = |state, error| ScanJobView {
            job_id: "scan-1".to_owned(),
            state,
            progress: crate::discovery::scanner::ScanProgress::default(),
            snapshot: None,
            error,
        };
        state.apply_scan_outcome(&job(ScanJobState::Cancelled, None));
        assert_eq!(state.scan_notice.as_deref(), Some("Scan cancelled."));
        assert!(state.scan_error.is_none());

        state.apply_scan_outcome(&job(
            ScanJobState::Failed,
            Some("Permission denied.".to_owned()),
        ));
        assert!(state.scan_notice.is_none());
        assert_eq!(state.scan_error.as_deref(), Some("Permission denied."));

        state.apply_scan_outcome(&job(ScanJobState::Completed, None));
        assert!(state.scan_notice.is_none());
        assert!(state.scan_error.is_none());
    }

    #[test]
    fn hidden_selection_footer_warns_and_show_all_restores_filters() {
        let mut state = sample_state();
        let selected = state
            .library
            .as_ref()
            .and_then(|library| {
                library.candidates.iter().find(|candidate| {
                    candidate.status == crate::discovery::candidate::CandidateStatus::InSteam
                })
            })
            .map(|candidate| candidate.id.clone())
            .expect("in-steam candidate");
        state.selection_mode = true;
        state.selected.insert(selected);
        state.set_filter(LibraryFilter::New);
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("selection-hidden").is_some());
        assert!(runtime.find("selection-show-all").is_some());
        runtime.click("selection-show-all");
        runtime.frame(1.0);
        assert_eq!(runtime.state.filter(), LibraryFilter::All);
        assert!(runtime.find("selection-hidden").is_none());
    }

    #[test]
    fn steam_status_refresh_is_due_every_45_seconds_without_overlapping() {
        assert!(!steam_refresh_due(44.9, 0.0, false));
        assert!(steam_refresh_due(45.0, 0.0, false));
        assert!(!steam_refresh_due(90.0, 0.0, true));
        assert!(steam_refresh_due(120.0, 45.0, false));
    }

    #[test]
    fn select_all_shown_toggles_only_visible_discovered_games() {
        let mut state = sample_state();
        state.selection_mode = true;
        state.set_filter(LibraryFilter::New);
        let visible = state.visible_selectable_ids();
        assert!(!visible.is_empty());
        state.toggle_visible_selection();
        assert!(state.all_visible_selected());
        assert!(visible.iter().all(|id| state.selected.contains(id)));
        state.toggle_visible_selection();
        assert!(!state.all_visible_selected());
        assert!(state.selected.is_empty());
    }

    #[test]
    fn hidden_selection_offers_show_all_and_clears_filters() {
        let mut state = sample_state();
        let selected = state
            .library
            .as_ref()
            .and_then(|library| {
                library.candidates.iter().find(|candidate| {
                    candidate.status == crate::discovery::candidate::CandidateStatus::InSteam
                })
            })
            .map(|candidate| candidate.id.clone())
            .expect("in-steam candidate");
        state.selection_mode = true;
        state.selected.insert(selected);
        state.set_filter(LibraryFilter::New);
        assert_eq!(state.hidden_selected_count(), 1);

        state.show_all_selected();
        assert_eq!(state.filter(), LibraryFilter::All);
        assert!(state.query.text.is_empty());
        assert_eq!(state.hidden_selected_count(), 0);
    }

    #[test]
    fn library_error_banners_offer_retries_and_fit_960() {
        let mut state = sample_state();
        state.library_error = Some("The library could not be read.".to_owned());
        state.scan_error = Some("The scan could not finish.".to_owned());
        state.roots_error = Some("The scan folders could not be read.".to_owned());
        let mut runtime = Runtime::new(
            state,
            view,
            (960.0, 600.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        for key in [
            "library-error-banner",
            "library-error-retry",
            "scan-error-banner",
            "scan-error-retry",
            "roots-error-banner",
            "roots-error-retry",
        ] {
            let element = runtime
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key}"));
            assert!(
                element.rect[0] + element.rect[2] <= 960.0 + 0.5,
                "{key} overflows: {:?}",
                element.rect
            );
        }
    }

    #[test]
    fn skip_link_reveals_on_keyboard_focus_and_moves_to_main_content() {
        let state = sample_state();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(!runtime.state.skip_link_visible);
        runtime.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        runtime.frame(1.0);
        assert_eq!(runtime.presented_focus_key(), Some("skip-link"));
        assert!(runtime.state.skip_link_visible);
        runtime.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        runtime.frame(2.0);
        assert_eq!(runtime.presented_focus_key(), Some("main-content"));
        assert!(!runtime.state.skip_link_visible);
    }

    #[test]
    fn library_tab_traversal_moves_through_browsing_controls() {
        let state = sample_state();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        let mut keys = Vec::new();
        for _ in 0..28 {
            runtime.key(KeyEvent {
                key: Key::Tab,
                mods: Mods::default(),
            });
            runtime.frame(2.0);
            if let Some(key) = runtime.presented_focus_key() {
                keys.push(key.to_owned());
            }
        }
        for expected in [
            "selection-toggle",
            "rescan",
            "library-search",
            "library-report",
        ] {
            assert!(
                keys.iter().any(|key| key == expected),
                "missing {expected}: {keys:?}"
            );
        }
        assert!(keys.windows(2).all(|pair| pair[0] != pair[1]));
    }

    #[test]
    fn inspector_shows_existing_shortcuts_and_manual_removal() {
        let mut state = sample_state();
        let hollow = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Hollow Knight")
            .unwrap()
            .id
            .clone();
        state.open_inspector(&hollow);
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("inspector-existing-shortcut").is_some());
        assert!(runtime.find("inspector-remove-manual-section").is_none());

        let chants = runtime
            .state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Chants of Sennaar")
            .unwrap()
            .id
            .clone();
        runtime.update(|s: &mut AppState, _| s.open_inspector(&chants));
        runtime.frame(1.0);
        assert!(runtime.find("inspector-remove-manual-section").is_some());
        runtime.click("inspector-remove-manual-section");
        runtime.frame(2.0);
        assert!(runtime.find("inspector-remove-manual").is_some());
        runtime.update(|s: &mut AppState, _| s.request_remove_manual_selection());
        runtime.frame(3.0);
        runtime.update(|s: &mut AppState, _| assert!(s.inspector.confirm_remove_manual));
        runtime.update(|s: &mut AppState, _| s.request_remove_manual_selection());
        runtime.frame(4.0);
        runtime.update(|s: &mut AppState, _| {
            assert!(
                s.inspector
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("app context"))
            );
        });
    }

    #[test]
    fn inspector_primary_action_reports_missing_context() {
        let mut state = sample_state();
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("inspector-primary").is_some());
        runtime.click("inspector-primary");
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| {
            assert!(
                s.inspector
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("app context"))
            );
        });
    }

    fn import_state() -> AppState {
        let mut state = sample_state();
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        state
            .artwork_ui
            .selections
            .insert(id.clone(), sample_candidate_artwork(&id, "Celeste"));
        state.import = sample_import_review(&id);
        state
    }

    #[test]
    fn import_review_fits_both_target_sizes_and_reports_missing_context() {
        for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
            let mut runtime = Runtime::new(
                import_state(),
                view,
                (width, height),
                Env {
                    system_dark: true,
                    scale: 1.0,
                },
            );
            runtime.frame(0.0);
            assert!(runtime.find("import-dialog").is_some());
            assert!(runtime.find("import-status").is_some());
            assert!(runtime.find("import-review-row").is_some());
            assert!(runtime.find("import-run").is_some());
            assert!(runtime.find("import-cancel").is_some());

            runtime.click("import-run");
            runtime.frame(1.0);
            runtime.update(|s: &mut AppState, _| {
                assert!(
                    s.import
                        .error
                        .as_deref()
                        .is_some_and(|error| error.contains("app context"))
                );
            });
        }
    }

    #[test]
    fn list_and_inspector_show_the_executable_kind_instead_of_repeating_the_title() {
        let mut state = sample_state();
        state.view.view = crate::app::library_view::LibraryView::List;
        let group = state.groups()[0].clone();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        let kind = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some(&format!("game-row-kind-{}", group.id)))
            .and_then(|element| element.text);
        assert_eq!(kind.as_deref(), Some("Windows executable"));

        runtime.update(|s: &mut AppState, _| s.open_inspector(&group.target.id));
        runtime.frame(1.0);
        let kind = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("inspector-kind"))
            .and_then(|element| element.text);
        assert_eq!(kind.as_deref(), Some("Windows executable"));
    }

    #[test]
    fn a_renamed_new_game_can_be_saved_and_imported_in_one_action() {
        let mut state = sample_state();
        let celeste = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| {
                candidate.title == "Celeste"
                    && candidate.recommended
                    && candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
            .unwrap()
            .id
            .clone();
        state.open_inspector(&celeste);
        state.inspector.draft.title = TextEdit::new("Celeste Prime");

        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        let primary = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("inspector-primary"))
            .expect("primary action");
        assert_eq!(primary.label.as_deref(), Some("Save and import to Steam"));
        assert!(!primary.disabled);
    }

    #[test]
    fn conflict_filter_hides_and_resets_when_no_game_conflicts() {
        let mut state = sample_state();
        state.set_filter(LibraryFilter::Conflict);
        let mut library = sample_library();
        for candidate in &mut library.candidates {
            if candidate.status == crate::discovery::candidate::CandidateStatus::Conflict {
                candidate.status = crate::discovery::candidate::CandidateStatus::InSteam;
            }
        }
        state.set_library(library);
        assert_eq!(state.filter(), LibraryFilter::All);

        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("filter-conflict").is_none());

        let state = sample_state();
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("filter-conflict").is_some());
    }

    #[test]
    fn missing_artwork_filters_groups_and_recomputes_after_a_save() {
        let mut state = sample_state();
        let celeste = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.toggle_missing_artwork();
        assert!(
            state
                .groups()
                .iter()
                .any(|group| group.target.id == celeste)
        );

        state.set_artwork_selected(vec![sample_candidate_artwork(&celeste, "Celeste")]);
        assert!(
            state
                .groups()
                .iter()
                .all(|group| group.target.id != celeste)
        );

        state.toggle_missing_artwork();
        assert!(
            state
                .groups()
                .iter()
                .any(|group| group.target.id == celeste)
        );

        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("missing-artwork").is_some());
        runtime.click("missing-artwork");
        runtime.frame(1.0);
        runtime.update(|s: &mut AppState, _| assert!(s.missing_artwork()));
    }

    #[test]
    fn inspector_footer_stacks_copy_above_its_actions() {
        let mut state = sample_state();
        let celeste = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&celeste);
        state.inspector.draft.title = TextEdit::new("Celeste Prime");

        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        let copy = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("inspector-footer-copy"))
            .expect("footer copy");
        assert_eq!(
            copy.text.as_deref(),
            Some("Changes are saved in DeckLink, not Steam.")
        );
        let line = copy.text_style.as_ref().expect("text style").line_height;
        assert!(
            copy.text_size.expect("text size")[1] <= line * 1.5,
            "footer copy must not wrap into a narrow column"
        );
        let save = runtime.find("inspector-save").expect("save action");
        assert!(
            save.1 >= copy.rect[1] + copy.rect[3],
            "actions must sit below the footer copy"
        );
    }

    #[test]
    fn library_scene_renders_groups_and_selection_footer() {
        let mut state = sample_state();
        state.selection_mode = true;
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("/home/player/Library/celeste").is_some());
        assert!(runtime.find("selection-footer").is_some());
        let footer = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("selection-footer"))
            .expect("selection footer")
            .rect;
        assert_eq!(footer[0], 56.0, "footer starts at the content edge");
        assert_eq!(footer[2], 1224.0, "footer spans the content width");
        assert_eq!(
            footer[1] + footer[3],
            800.0,
            "footer sits at the bottom shell edge"
        );
    }
}

#[cfg(test)]
mod inspector_tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn inspector_opens_on_a_group_target_and_renders_details() {
        let mut state = AppState {
            context: None,
            library: Some(sample_library()),
            roots: Some(sample_roots()),
            library_loading: false,
            view: Default::default(),
            ..AppState::default()
        };
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste")
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        assert!(state.inspected_group().is_some());

        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("inspector").is_some());
        assert!(runtime.find("inspector-body").is_some());
        assert!(runtime.find("inspector-footer").is_none());
    }

    #[test]
    fn compatibility_menu_opens_and_picks_a_tool_in_window() {
        if rune::popup_menu_supported() {
            return;
        }
        let mut state = AppState {
            context: None,
            library: Some(sample_library()),
            roots: Some(sample_roots()),
            library_loading: false,
            view: Default::default(),
            ..AppState::default()
        };
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        state.inspector.tools = Some(sample_compatibility_tools());
        state.inspector.launch_open = true;

        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.set_on_popup_menu(Some(|s: &mut AppState, request, _| {
            s.popup_menu = Some(request);
        }));
        runtime.frame(0.0);
        runtime.update(|_, tx| tx.scroll_to_instant("inspector-body", 0.0, 900.0));
        runtime.frame(1.0);
        runtime.click("inspector-compatibility-select");
        runtime.frame(2.0);
        assert!(runtime.find("popup-menu").is_some());
        assert!(runtime.find("popup-menu-item-proton_9").is_some());

        runtime.click("popup-menu-item-proton_9");
        runtime.frame(3.0);
        runtime.update(|s: &mut AppState, _| {
            assert_eq!(s.inspector.draft.compatibility_tool, "proton_9");
        });

        runtime.click("inspector-compatibility-select");
        runtime.frame(4.0);
        runtime.click(&format!(
            "popup-menu-item-{}",
            crate::app::inspector::STEAM_DEFAULT_TOOL
        ));
        runtime.frame(5.0);
        runtime.update(|s: &mut AppState, _| {
            assert_eq!(s.inspector.draft.compatibility_tool, "");
        });
    }

    #[test]
    fn inspector_exposes_launch_target_settings_and_discard_prompt() {
        let mut state = AppState {
            context: None,
            library: Some(sample_library()),
            roots: Some(sample_roots()),
            library_loading: false,
            view: Default::default(),
            ..AppState::default()
        };
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        state.inspector.tools = Some(sample_compatibility_tools());

        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("inspector-scrim").is_some());
        assert!(runtime.find("inspector-target-select").is_some());
        assert!(runtime.find("inspector-launch-settings").is_some());
        assert!(runtime.find("inspector-detection").is_some());
        assert!(runtime.find("inspector-executable").is_none());

        runtime.click("inspector-launch-settings");
        runtime.frame(1.0);
        assert!(runtime.find("inspector-executable").is_some());
        assert!(runtime.find("inspector-working-directory").is_some());
        assert!(runtime.find("inspector-launch-options").is_some());
        assert!(runtime.find("inspector-compatibility-select").is_some());

        runtime.update(|s: &mut AppState, _| {
            s.inspector.draft.launch_options = TextEdit::new("-windowed");
        });
        runtime.frame(2.0);
        assert!(runtime.find("inspector-footer").is_some());
        runtime.click("inspector-close");
        runtime.frame(3.0);
        assert!(runtime.find("inspector-keep-editing").is_some());
        assert!(runtime.find("inspector-discard-close").is_some());
        runtime.click("inspector-keep-editing");
        runtime.frame(4.0);
        assert!(runtime.find("inspector-footer").is_some());
        runtime.click("inspector-close");
        runtime.frame(5.0);
        runtime.click("inspector-discard-close");
        runtime.frame(6.0);
        assert!(runtime.find("inspector").is_none());
        assert!(runtime.find("inspector-scrim").is_none());
    }

    #[test]
    fn inspector_scrim_closes_a_clean_drawer() {
        let mut state = AppState {
            context: None,
            library: Some(sample_library()),
            roots: Some(sample_roots()),
            library_loading: false,
            view: Default::default(),
            ..AppState::default()
        };
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        let mut runtime = Runtime::new(
            state,
            view,
            (1280.0, 800.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("inspector-scrim").is_some());
        runtime.click("inspector-scrim");
        runtime.frame(1.0);
        assert!(runtime.find("inspector").is_none());
        assert!(runtime.find("inspector-scrim").is_none());
    }

    #[test]
    fn virtual_library_mounts_only_the_visible_window_at_both_widths() {
        fn many_library(count: usize) -> LibrarySnapshot {
            let mut library = sample_library();
            let base = library
                .candidates
                .iter()
                .find(|candidate| {
                    candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
                })
                .unwrap()
                .clone();
            library.candidates = (0..count)
                .map(|index| {
                    let mut candidate = base.clone();
                    let root = format!("/games/game-{index:04}");
                    candidate.id = format!("{root}/game.exe");
                    candidate.installation_id = root.clone();
                    candidate.installation_root = root;
                    candidate.executable = format!("{}/game.exe", candidate.installation_id);
                    candidate.working_directory = candidate.installation_id.clone();
                    candidate.title = format!("Game {index:04}");
                    candidate
                })
                .collect();
            library.installations.clear();
            library
        }

        fn mounted_cards(width: f32, height: f32) -> usize {
            let state = AppState {
                context: None,
                library: Some(many_library(500)),
                roots: Some(sample_roots()),
                library_loading: false,
                view: Default::default(),
                ..AppState::default()
            };
            let mut runtime = Runtime::new(
                state,
                view,
                (width, height),
                Env {
                    system_dark: true,
                    scale: 1.0,
                },
            );
            runtime.frame(0.0);
            runtime
                .elements()
                .iter()
                .filter(|element| {
                    element
                        .key
                        .as_deref()
                        .is_some_and(|key| key.contains("/games/game-"))
                })
                .count()
        }

        let primary = mounted_cards(1280.0, 800.0);
        let minimum = mounted_cards(960.0, 600.0);
        assert!(primary > 0 && minimum > 0);
        assert!(primary < 80, "mounted {primary} cards at 1280");
        assert!(minimum < 80, "mounted {minimum} cards at 960");
    }

    #[test]
    fn inspector_title_edits_are_dirty_until_cancelled() {
        let mut state = AppState {
            context: None,
            library: Some(sample_library()),
            roots: Some(sample_roots()),
            library_loading: false,
            view: Default::default(),
            ..AppState::default()
        };
        let id = state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .iter()
            .find(|candidate| candidate.title == "Celeste")
            .unwrap()
            .id
            .clone();
        state.open_inspector(&id);
        assert!(!state.inspector_dirty());
        state.inspector.draft.title = TextEdit::new("Celeste Prime");
        assert!(state.inspector_dirty());
        state.cancel_inspector_edit();
        assert!(!state.inspector_dirty());
    }
}
