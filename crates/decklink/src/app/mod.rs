pub(crate) mod library_view;
mod sample;
pub(crate) mod settings;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use rune::{Cx, El, Latest, TextEdit, col, row};

use self::library_view::{
    LibraryDensity, LibraryFilter, LibraryGroup, LibrarySort, LibraryView, LibraryViewPreferences,
};
pub use self::sample::{
    sample_catalog_status, sample_library, sample_roots, sample_steam_overview, sample_steam_status,
};
use crate::services::context::{AppContext, AppPaths, ArtworkBatch};
use crate::services::discovery::library::{CandidateEdit, LibrarySnapshot};
use crate::services::discovery::scan::{ScanJobState, ScanJobView};
use crate::steam::live::models::SteamLiveStatus;
use crate::storage::scan_roots::ScanRoot;
use crate::ui;
use crate::ui::theme::Theme;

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
    image_cache: Option<rune::ImageCache>,
    artwork_load: Latest<ArtworkBatch>,
    pub view: LibraryViewPreferences,
    pub selection_mode: bool,
    pub selected: HashSet<String>,
    pub inspector: Option<String>,
    pub inspector_title: TextEdit,
    pub inspector_saving: bool,
    pub inspector_error: Option<String>,
    inspector_save: Latest<Result<LibrarySnapshot, String>>,
    pub scan: Option<ScanJobView>,
    pub scan_notice: Option<String>,
    last_scan_poll: f64,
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
            image_cache: None,
            artwork_load: Latest::default(),
            view,
            selection_mode: false,
            selected: HashSet::new(),
            inspector: None,
            inspector_title: TextEdit::default(),
            inspector_saving: false,
            inspector_error: None,
            inspector_save: Latest::default(),
            scan: None,
            scan_notice: None,
            last_scan_poll: 0.0,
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
        self.inspector_save.set_waker(waker.clone());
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
        self.roots_load.request(ctx.clone(), |ctx| ctx.scan_roots());
        self.steam_load
            .request(ctx.clone(), |ctx| ctx.steam_live_status());
        match ctx.saved_artwork_urls() {
            Ok(urls) if !urls.is_empty() => {
                self.artwork_load
                    .request((ctx, urls), |(ctx, urls)| ctx.fetch_artwork(urls));
            }
            Ok(_) => {}
            Err(error) => self.library_error = Some(error),
        }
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

        if let Some(result) = self.inspector_save.take() {
            self.inspector_saving = false;
            match result {
                Ok(library) => {
                    self.set_library(library);
                    self.inspector_error = None;
                    if let Some(group) = self.inspected_group() {
                        self.inspector_title = TextEdit::new(group.target.title.clone());
                    }
                }
                Err(error) => self.inspector_error = Some(error),
            }
            changed = true;
        }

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
                    let image = cache.load_scaled(bytes, 320.0, 2.0);
                    self.artwork.insert(candidate_id, image);
                }
            }
            changed = true;
        }

        changed |= settings::poll(self, now);
        self.maybe_start_scan();
        if self.scan.is_some() && now - self.last_scan_poll >= 0.5 {
            self.last_scan_poll = now;
            changed |= self.poll_scan();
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
                self.scan_notice = Some("Scanning approved folders".to_owned());
                self.scan = Some(job);
            }
            Err(error) => self.scan_notice = Some(error),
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
        self.scan = Some(job);
        if done {
            self.scan = None;
            self.scan_notice = None;
            self.library_load.request(ctx, |ctx| ctx.library());
            self.library_loading = true;
        }
        true
    }

    pub fn refresh_library(&mut self) {
        let Some(ctx) = self.context.clone() else {
            return;
        };
        self.library_loading = true;
        self.library_load.request(ctx, |ctx| ctx.library());
    }

    pub fn rescan(&mut self) {
        if self.scan.is_some() {
            return;
        }
        self.scan_started = false;
        self.scan_notice = None;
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

    pub fn open_inspector(&mut self, candidate_id: &str) {
        if self.selection_mode {
            return;
        }
        let title = self.library.as_ref().and_then(|library| {
            library
                .candidates
                .iter()
                .find(|candidate| candidate.id == candidate_id)
                .map(|candidate| candidate.title.clone())
        });
        let Some(title) = title else { return };
        self.inspector = Some(candidate_id.to_owned());
        self.inspector_title = TextEdit::new(title);
        self.inspector_error = None;
        self.inspector_saving = false;
    }

    pub fn close_inspector(&mut self) {
        self.inspector = None;
        self.inspector_error = None;
        self.inspector_saving = false;
    }

    pub fn inspector_dirty(&self) -> bool {
        let Some(group) = self.inspected_group() else {
            return false;
        };
        self.inspector_title.text.trim() != group.target.title.trim()
    }

    pub fn cancel_inspector_edit(&mut self) {
        if let Some(group) = self.inspected_group() {
            self.inspector_title = TextEdit::new(group.target.title.clone());
        }
        self.inspector_error = None;
    }

    pub fn save_inspector(&mut self) {
        if self.inspector_saving {
            return;
        }
        let Some(group) = self.inspected_group() else {
            return;
        };
        let Some(context) = self.context.clone() else {
            self.inspector_error =
                Some("DeckLink cannot save changes without its app context.".to_owned());
            return;
        };
        let target = &group.target;
        let edit = CandidateEdit {
            id: target.id.clone(),
            title: self.inspector_title.text.trim().to_owned(),
            executable: target.executable.clone(),
            working_directory: target.working_directory.clone(),
            launch_options: target.launch_options.clone(),
            compatibility_tool: target.compatibility_tool.clone().unwrap_or_default(),
        };
        self.inspector_saving = true;
        self.inspector_error = None;
        self.inspector_save
            .request((context, edit), |(context, edit)| {
                context.update_candidate(edit)
            });
    }

    pub fn inspected_group(&self) -> Option<LibraryGroup> {
        let library = self.library.as_ref()?;
        let candidate_id = self.inspector.as_deref()?;
        let target = library
            .candidates
            .iter()
            .find(|candidate| candidate.id == candidate_id)?;
        let installation = library
            .installations
            .iter()
            .find(|installation| installation.id == target.installation_id);
        let targets: Vec<_> = library
            .candidates
            .iter()
            .filter(|candidate| {
                candidate.installation_id == target.installation_id
                    && !candidate.auxiliary
                    && !candidate.ignored
            })
            .cloned()
            .collect();
        Some(LibraryGroup {
            id: target.installation_id.clone(),
            title: installation
                .map(|installation| installation.title.clone())
                .unwrap_or_else(|| target.title.clone()),
            root: installation
                .map(|installation| installation.root.clone())
                .unwrap_or_else(|| target.installation_root.clone()),
            target: target.clone(),
            targets,
        })
    }

    pub fn artwork_for(&self, candidate_id: &str) -> Option<&rune::Image> {
        self.artwork.get(candidate_id)
    }

    pub fn groups(&self) -> Rc<Vec<LibraryGroup>> {
        let Some(library) = &self.library else {
            return Rc::new(Vec::new());
        };
        let query = self.query.text.clone();
        {
            let cache = self.groups_cache.borrow();
            if let Some(cached) = cache.as_ref()
                && cached.revision == self.library_revision
                && cached.query == query
                && cached.filter == self.view.filter
                && cached.sort == self.view.sort
            {
                return Rc::clone(&cached.groups);
            }
        }
        let groups = Rc::new(library_view::groups(library, self.view, &query));
        *self.groups_cache.borrow_mut() = Some(CachedGroups {
            revision: self.library_revision,
            query,
            filter: self.view.filter,
            sort: self.view.sort,
            groups: Rc::clone(&groups),
        });
        groups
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
        self.library = Some(library);
        self.library_revision = self.library_revision.wrapping_add(1);
        *self.groups_cache.borrow_mut() = None;
    }

    pub fn set_filter(&mut self, filter: LibraryFilter) {
        if self.view.filter != filter {
            self.view.filter = filter;
            self.save_view();
        }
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

    pub fn toggle_selection_mode(&mut self) {
        self.selection_mode = !self.selection_mode;
        if !self.selection_mode {
            self.selected.clear();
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
    let (width, _) = cx.window_size();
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
        root = root.child(ui::inspector::view(s, &t, &group, compact));
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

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
    fn settings_scene_renders_steam_targets_roots_and_catalog() {
        let mut state = sample_state();
        state.screen = Screen::Settings;
        state.settings.steam = Some(sample_steam_overview());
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
        state.inspector_title = TextEdit::new("Celeste Prime");
        assert!(state.inspector_dirty());
        state.cancel_inspector_edit();
        assert!(!state.inspector_dirty());
    }
}
