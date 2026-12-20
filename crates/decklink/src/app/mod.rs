mod app_view;
pub(crate) mod artwork_bulk;
pub(crate) mod artwork_ui;
mod cover_store;
mod gamepad;
mod group_index;
pub(crate) mod import_batch;
pub(crate) mod import_ui;
pub(crate) mod inspector;
pub(crate) mod library_view;
pub mod load;
pub mod menu;
pub mod overlays;
mod report;
mod sample;
mod scan;
mod selection;
pub(crate) mod settings;
pub mod stream_job;

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use rune::TextEdit;

pub use self::app_view::view;
use self::cover_store::CoverStore;
pub use self::gamepad::{GamepadAction, GamepadState};
use self::group_index::GroupIndex;
use self::library_view::{
    LibraryDensity, LibraryFilter, LibraryGroup, LibrarySort, LibraryView, LibraryViewPreferences,
};
use self::load::Load;
use self::menu::MenuState;
pub use self::sample::{
    sample_artwork_assets, sample_artwork_games, sample_artwork_picker, sample_batch_import,
    sample_batch_import_close, sample_batch_import_live, sample_batch_import_results,
    sample_batch_import_running, sample_bulk_artwork, sample_bulk_artwork_results,
    sample_bulk_artwork_running, sample_candidate_artwork, sample_catalog_status,
    sample_compatibility_tools, sample_empty_library, sample_import_backups, sample_import_close,
    sample_import_review, sample_library, sample_roots, sample_scan_job, sample_steam_live_status,
    sample_steam_matches, sample_steam_overview, sample_steam_status,
};
use crate::services::context::{AppContext, AppPaths};
use crate::services::discovery::library::LibrarySnapshot;
use crate::services::discovery::scan::ScanJobView;
use crate::steam::live::models::SteamLiveStatus;
use crate::storage::scan_roots::ScanRoot;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Library,
    Settings,
}

pub struct AppState {
    pub screen: Screen,
    pub gamepad: GamepadState,
    pub context: Option<Arc<AppContext>>,
    pub startup_error: Option<String>,

    pub library: Option<LibrarySnapshot>,
    pub library_loading: bool,
    pub library_error: Option<String>,
    library_load: Load<LibrarySnapshot>,

    pub roots: Load<Vec<ScanRoot>>,
    pub steam: Load<SteamLiveStatus>,

    pub settings: settings::SettingsState,

    pub query: TextEdit,
    group_index: GroupIndex,
    covers: CoverStore,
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
    pub menu: MenuState,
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
            gamepad: GamepadState::default(),
            context,
            startup_error,
            library: None,
            library_loading: true,
            library_error: None,
            library_load: Load::default(),
            roots: Load::default(),
            steam: Load::default(),
            settings: settings::SettingsState::default(),
            query: TextEdit::default(),
            group_index: GroupIndex::default(),
            covers: CoverStore::default(),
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
            menu: MenuState::default(),
            last_scan_poll: 0.0,
            last_steam_poll: 0.0,
            scan_started: false,
        }
    }
}

impl AppState {
    pub fn attach_waker(&mut self, waker: rune::Waker) {
        self.library_load.set_waker(waker.clone());
        self.roots.set_waker(waker.clone());
        self.steam.set_waker(waker.clone());
        self.covers.set_waker(waker.clone());
        self.inspector.set_waker(waker.clone());
        self.artwork_ui.set_waker(waker.clone());
        self.bulk_artwork.set_waker(waker.clone());
        self.import.set_waker(waker.clone());
        self.batch.set_waker(waker.clone());
        self.report.attach_waker(waker.clone());
        self.settings.attach_waker(waker);
    }

    pub fn begin_startup(&mut self) {
        let Some(ctx) = self.context.clone() else {
            self.library_loading = false;
            return;
        };
        self.library_loading = true;
        let library_context = ctx.clone();
        self.library_load.begin(move || library_context.library());
        self.load_artwork_selections(ctx.clone());
        let roots_context = ctx.clone();
        self.roots.begin(move || roots_context.scan_roots());
        let steam_context = ctx.clone();
        self.steam.begin(move || steam_context.steam_live_status());
        settings::bootstrap_catalog(self);
        match ctx.saved_artwork_urls() {
            Ok(urls) => self.covers.replace_urls(urls),
            Err(error) => self.library_error = Some(error),
        }
    }

    pub fn refresh_steam_live(&mut self) {
        if self.steam.is_pending() {
            return;
        }
        let Some(context) = self.context.clone() else {
            return;
        };
        self.steam.begin(move || context.steam_live_status());
    }

    pub fn poll(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let mut changed = false;

        if self.library_load.poll() {
            self.library_loading = false;
            if let Some(error) = self.library_load.error() {
                self.library_error = Some(error.to_owned());
            } else if let Some(library) = self.library_load.value().cloned() {
                self.set_library(library);
                self.library_error = None;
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

        changed |= self.roots.poll();
        changed |= self.steam.poll();

        changed |= self.covers.poll(self.context.as_ref());

        changed |= settings::poll(self, now);
        self.maybe_start_scan();
        if self.scan.is_some() && now - self.last_scan_poll >= 0.25 {
            self.last_scan_poll = now;
            changed |= self.poll_scan();
        }

        if steam_refresh_due(now, self.last_steam_poll, self.steam.is_pending()) {
            self.last_steam_poll = now;
            self.refresh_steam_live();
            changed = true;
        }

        if changed {
            tx.instant();
        }
        changed
    }

    pub fn refresh_library(&mut self) {
        let Some(ctx) = self.context.clone() else {
            return;
        };
        self.library_loading = true;
        self.library_load.begin(move || ctx.library());
    }

    pub fn refresh_roots(&mut self) {
        let Some(context) = self.context.clone() else {
            return;
        };
        self.roots.begin(move || context.scan_roots());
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
        self.covers.request(self.context.as_ref(), candidate_id);
    }

    /// Seeds a decoded cover for deterministic scenes.
    pub(crate) fn seed_cover(&mut self, candidate_id: &str, image: rune::Image) {
        self.covers.seed_image(candidate_id, image);
    }

    pub fn artwork_for(&self, candidate_id: &str) -> Option<&rune::Image> {
        self.covers.image(candidate_id)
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
            self.group_index.library_changed();
            self.reset_unavailable_filter();
        }
    }

    pub fn groups(&self) -> Rc<Vec<LibraryGroup>> {
        let Some(library) = &self.library else {
            return Rc::new(Vec::new());
        };
        let artwork = &self.artwork_ui;
        self.group_index.groups(
            library,
            self.view,
            &self.query.text,
            artwork.selections_revision(),
            |candidate_id| artwork.has_artwork(candidate_id),
        )
    }

    pub fn filter_available(&self, filter: LibraryFilter) -> bool {
        let Some(library) = &self.library else {
            return filter == LibraryFilter::All;
        };
        self.group_index.filter_available(library, filter)
    }

    fn reset_unavailable_filter(&mut self) {
        if self.view.filter == LibraryFilter::Conflict
            && !self.filter_available(LibraryFilter::Conflict)
        {
            self.view.filter = LibraryFilter::All;
            self.save_view();
        }
    }

    pub fn total_group_count(&self) -> usize {
        let Some(library) = &self.library else {
            return 0;
        };
        self.group_index.total_group_count(library)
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
        self.group_index.library_changed();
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
        self.save_view();
    }

    pub fn missing_artwork(&self) -> bool {
        self.view.missing_artwork
    }

    pub fn toggle_needs_sync(&mut self) {
        self.view.needs_sync = !self.view.needs_sync;
        self.save_view();
    }

    pub fn needs_sync(&self) -> bool {
        self.view.needs_sync
    }

    pub fn cycle_sort(&mut self) {
        self.view.sort = self.view.sort.next();
        self.save_view();
    }

    /// Steps the status filter, wrapping and skipping filters that cannot
    /// match anything (Conflict when no names clash). Used by L1/R1.
    pub fn cycle_filter(&mut self, steps: i8) {
        let available: Vec<LibraryFilter> = LibraryFilter::ALL
            .into_iter()
            .filter(|filter| self.filter_available(*filter))
            .collect();
        if available.len() < 2 {
            return;
        }
        let current = available
            .iter()
            .position(|filter| *filter == self.filter())
            .unwrap_or(0);
        let offset = usize::from(steps.unsigned_abs()) % available.len();
        let next = if steps < 0 {
            (current + available.len() - offset) % available.len()
        } else {
            (current + offset) % available.len()
        };
        self.set_filter(available[next]);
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

fn steam_refresh_due(now: f64, last: f64, pending: bool) -> bool {
    !pending && now - last >= 45.0
}

#[cfg(test)]
mod tests;
