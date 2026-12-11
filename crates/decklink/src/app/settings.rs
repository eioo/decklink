//! Settings requests, Steam target confirmation and catalog refresh state.

use rune::Latest;

use crate::app::AppState;
use crate::catalog::CatalogStatus;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::targets::SteamOverview;
use crate::storage::scan_roots::ScanRoot;

#[derive(Default)]
pub struct SettingsState {
    pub steam: Option<SteamOverview>,
    pub steam_loading: bool,
    pub steam_error: Option<String>,
    steam_load: Latest<Result<SteamOverview, String>>,
    pub target_busy: bool,
    target_select: Latest<Result<SteamOverview, String>>,
    pub roots_busy: bool,
    pub roots_error: Option<String>,
    roots_edit: Latest<Result<Vec<ScanRoot>, String>>,
    pub manual_busy: bool,
    pub manual_error: Option<String>,
    pub manual_notice: Option<String>,
    manual_add: Latest<Result<LibrarySnapshot, String>>,
    pub catalog: Option<CatalogStatus>,
    pub catalog_loading: bool,
    pub catalog_error: Option<String>,
    catalog_load: Latest<CatalogStatus>,
    catalog_poll: Latest<CatalogStatus>,
    catalog_refresh: Latest<Result<CatalogStatus, String>>,
    last_catalog_poll: f64,
}

impl SettingsState {
    pub fn attach_waker(&mut self, waker: rune::Waker) {
        self.steam_load.set_waker(waker.clone());
        self.target_select.set_waker(waker.clone());
        self.roots_edit.set_waker(waker.clone());
        self.manual_add.set_waker(waker.clone());
        self.catalog_load.set_waker(waker.clone());
        self.catalog_poll.set_waker(waker.clone());
        self.catalog_refresh.set_waker(waker);
    }
}

pub fn open(s: &mut AppState) {
    if s.context.is_none() {
        return;
    }
    if s.settings.steam.is_none() && !s.settings.steam_loading {
        refresh_steam(s);
    }
    if s.settings.catalog.is_none() && !s.settings.catalog_loading {
        refresh_catalog_status(s);
    }
}

pub fn refresh_steam(s: &mut AppState) {
    if s.settings.steam_loading || s.settings.target_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.steam_error =
            Some("DeckLink cannot inspect Steam without its app context.".to_owned());
        return;
    };
    s.settings.steam_loading = true;
    s.settings.steam_error = None;
    s.settings
        .steam_load
        .request(context, |context| context.steam_targets());
}

pub fn select_steam(s: &mut AppState, installation_id: String, account_id: String) {
    if s.settings.target_busy || s.settings.steam_loading {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.steam_error =
            Some("DeckLink cannot confirm a Steam target without its app context.".to_owned());
        return;
    };
    s.settings.target_busy = true;
    s.settings.steam_error = None;
    s.settings.target_select.request(
        (context, installation_id, account_id),
        |(context, install, account)| context.set_steam_target(install, account),
    );
}

pub fn add_scan_root(s: &mut AppState, path: String) {
    if s.settings.roots_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.roots_error =
            Some("DeckLink cannot save folders without its app context.".to_owned());
        return;
    };
    s.settings.roots_busy = true;
    s.settings.roots_error = None;
    s.settings
        .roots_edit
        .request((context, path), |(context, path)| {
            context.add_scan_root(path)
        });
}

pub fn remove_scan_root(s: &mut AppState, id: String) {
    if s.settings.roots_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.roots_error =
            Some("DeckLink cannot save folders without its app context.".to_owned());
        return;
    };
    s.settings.roots_busy = true;
    s.settings.roots_error = None;
    s.settings
        .roots_edit
        .request((context, id), |(context, id)| context.remove_scan_root(id));
}

pub fn set_roots_error(s: &mut AppState, message: String) {
    s.settings.roots_error = Some(message);
}

pub fn add_manual_executable(s: &mut AppState, path: String) {
    if s.settings.manual_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.manual_error =
            Some("DeckLink cannot add executables without its app context.".to_owned());
        return;
    };
    s.settings.manual_busy = true;
    s.settings.manual_error = None;
    s.settings.manual_notice = None;
    s.settings
        .manual_add
        .request((context, path), |(context, path)| {
            context.add_manual_executable(path)
        });
}

fn refresh_catalog_status(s: &mut AppState) {
    let Some(context) = s.context.clone() else {
        return;
    };
    s.settings.catalog_loading = true;
    s.settings.catalog_error = None;
    s.settings
        .catalog_load
        .request(context, |context| context.catalog_status());
}

pub fn refresh_catalog(s: &mut AppState) {
    if s.settings.catalog_loading {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.catalog_error =
            Some("DeckLink cannot refresh the catalog without its app context.".to_owned());
        return;
    };
    s.settings.catalog_loading = true;
    s.settings.catalog_error = None;
    s.settings.last_catalog_poll = 0.0;
    s.settings.catalog_poll.cancel();
    s.settings
        .catalog_refresh
        .request(context, |context| context.refresh_catalog());
}

pub fn poll(s: &mut AppState, now: f64) -> bool {
    let mut changed = false;

    if let Some(result) = s.settings.steam_load.take() {
        s.settings.steam_loading = false;
        match result {
            Ok(overview) => {
                s.settings.steam = Some(overview);
                s.settings.steam_error = None;
            }
            Err(error) => s.settings.steam_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.target_select.take() {
        s.settings.target_busy = false;
        match result {
            Ok(overview) => {
                s.settings.steam = Some(overview);
                s.settings.steam_error = None;
                s.refresh_library();
            }
            Err(error) => s.settings.steam_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.roots_edit.take() {
        s.settings.roots_busy = false;
        match result {
            Ok(roots) => {
                s.roots = Some(roots);
                s.roots_error = None;
                s.settings.roots_error = None;
                s.scan_started = false;
                s.scan_notice = None;
                s.maybe_start_scan();
            }
            Err(error) => s.settings.roots_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.manual_add.take() {
        s.settings.manual_busy = false;
        match result {
            Ok(library) => {
                s.set_library(library);
                s.settings.manual_error = None;
                s.settings.manual_notice = Some("Executable added to the library.".to_owned());
            }
            Err(error) => s.settings.manual_error = Some(error),
        }
        changed = true;
    }

    if let Some(status) = s.settings.catalog_load.take() {
        s.settings.catalog = Some(status);
        s.settings.catalog_loading = false;
        changed = true;
    }

    if let Some(status) = s.settings.catalog_poll.take() {
        s.settings.catalog = Some(status);
        changed = true;
    }

    if let Some(result) = s.settings.catalog_refresh.take() {
        s.settings.catalog_loading = false;
        s.settings.catalog_poll.cancel();
        match result {
            Ok(status) => {
                s.settings.catalog = Some(status);
                s.settings.catalog_error = None;
            }
            Err(error) => s.settings.catalog_error = Some(error),
        }
        changed = true;
    }

    if s.settings.catalog_loading
        && s.settings.catalog.is_some()
        && now - s.settings.last_catalog_poll >= 0.25
        && let Some(context) = s.context.clone()
    {
        s.settings.last_catalog_poll = now;
        s.settings
            .catalog_poll
            .request(context, |context| context.catalog_status());
    }

    changed
}
