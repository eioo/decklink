//! Settings requests, Steam target confirmation and catalog refresh state.

use rune::{Latest, TextEdit, Tx};

use crate::app::AppState;
use crate::artwork::model::{ArtworkPreferences, OfficialArtworkSource};
use crate::catalog::CatalogStatus;
use crate::services::artwork::ArtworkKeyStatus;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::targets::SteamOverview;
use crate::storage::scan_roots::ScanRoot;

#[derive(Clone)]
pub struct ArtworkFeedback {
    pub error: bool,
    pub text: String,
}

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
    pub artwork_source: OfficialArtworkSource,
    pub artwork_source_menu_open: bool,
    pub artwork_source_loading: bool,
    pub artwork_source_busy: bool,
    pub artwork_source_error: Option<String>,
    pub artwork_status: Option<ArtworkKeyStatus>,
    pub artwork_status_loading: bool,
    pub artwork_status_error: Option<String>,
    pub artwork_key: TextEdit,
    pub artwork_editing: bool,
    pub artwork_key_busy: bool,
    pub artwork_feedback: Option<ArtworkFeedback>,
    artwork_source_load: Latest<Result<ArtworkPreferences, String>>,
    artwork_status_load: Latest<Result<ArtworkKeyStatus, String>>,
    artwork_source_save: Latest<Result<ArtworkPreferences, String>>,
    artwork_key_write: Latest<Result<ArtworkKeyStatus, String>>,
    artwork_key_test: Latest<Result<(), String>>,
    artwork_key_clear: Latest<Result<ArtworkKeyStatus, String>>,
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
        self.artwork_source_load.set_waker(waker.clone());
        self.artwork_status_load.set_waker(waker.clone());
        self.artwork_source_save.set_waker(waker.clone());
        self.artwork_key_write.set_waker(waker.clone());
        self.artwork_key_test.set_waker(waker.clone());
        self.artwork_key_clear.set_waker(waker.clone());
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
    refresh_artwork(s);
}

fn refresh_artwork(s: &mut AppState) {
    if s.settings.artwork_source_loading
        || s.settings.artwork_source_busy
        || s.settings.artwork_status_loading
        || s.settings.artwork_key_busy
    {
        return;
    }
    let Some(context) = s.context.clone() else {
        return;
    };
    s.settings.artwork_source_loading = true;
    s.settings.artwork_status_loading = true;
    s.settings
        .artwork_source_load
        .request(context.clone(), |context| context.artwork_preferences());
    s.settings
        .artwork_status_load
        .request(context, |context| context.artwork_key_status());
}

pub fn set_artwork_source(s: &mut AppState, source: OfficialArtworkSource) {
    if s.settings.artwork_source_busy || s.settings.artwork_source == source {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_source_error =
            Some("DeckLink cannot save the artwork source without its app context.".to_owned());
        return;
    };
    s.settings.artwork_source_busy = true;
    s.settings.artwork_source_error = None;
    s.settings
        .artwork_source_save
        .request((context, source), |(context, source)| {
            context.set_artwork_source(source)
        });
}

pub fn open_artwork_source_menu(s: &mut AppState, tx: &mut Tx) {
    if s.settings.artwork_source_loading || s.settings.artwork_source_busy {
        return;
    }
    let current = match s.settings.artwork_source {
        OfficialArtworkSource::Steam => "steam",
        OfficialArtworkSource::SteamGridDb => "steamgriddb",
    };
    let choices = vec![
        ("steam".to_owned(), "Steam Store (default)".to_owned()),
        ("steamgriddb".to_owned(), "SteamGridDB".to_owned()),
    ];
    s.settings.artwork_source_menu_open = true;
    tx.popup_menu(
        rune::PopupMenu::picker(choices, current),
        "settings-artwork-source",
        |s: &mut AppState, picked, _| {
            s.settings.artwork_source_menu_open = false;
            match picked {
                Some("steam") => set_artwork_source(s, OfficialArtworkSource::Steam),
                Some("steamgriddb") => set_artwork_source(s, OfficialArtworkSource::SteamGridDb),
                _ => {}
            }
        },
    );
}

pub fn begin_artwork_key_edit(s: &mut AppState) {
    s.settings.artwork_editing = true;
    s.settings.artwork_key = TextEdit::default();
    s.settings.artwork_feedback = None;
}

pub fn cancel_artwork_key_edit(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    s.settings.artwork_editing = false;
    s.settings.artwork_key = TextEdit::default();
    s.settings.artwork_feedback = None;
}

pub fn save_artwork_key(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    let key = s.settings.artwork_key.text.trim().to_owned();
    if key.is_empty() {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "Enter a SteamGridDB API key first.".to_owned(),
        });
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot save the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork_key_busy = true;
    s.settings.artwork_feedback = None;
    s.settings
        .artwork_key_write
        .request((context, key), |(context, key)| {
            context.save_artwork_key(key)
        });
}

pub fn test_artwork_key(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot test the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork_key_busy = true;
    s.settings.artwork_feedback = None;
    s.settings
        .artwork_key_test
        .request(context, |context| context.test_artwork_key());
}

pub fn clear_artwork_key(s: &mut AppState) {
    if s.settings.artwork_key_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.artwork_feedback = Some(ArtworkFeedback {
            error: true,
            text: "DeckLink cannot clear the key without its app context.".to_owned(),
        });
        return;
    };
    s.settings.artwork_key_busy = true;
    s.settings.artwork_feedback = None;
    s.settings
        .artwork_key_clear
        .request(context, |context| context.clear_artwork_key());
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

    if let Some(result) = s.settings.artwork_source_load.take() {
        s.settings.artwork_source_loading = false;
        match result {
            Ok(preferences) => {
                s.settings.artwork_source = preferences.official_source;
                s.settings.artwork_source_error = None;
            }
            Err(error) => s.settings.artwork_source_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork_status_load.take() {
        s.settings.artwork_status_loading = false;
        match result {
            Ok(status) => {
                s.settings.artwork_editing = !status.configured;
                s.settings.artwork_status = Some(status);
                s.settings.artwork_status_error = None;
            }
            Err(error) => {
                s.settings.artwork_editing = true;
                s.settings.artwork_status_error = Some(error);
            }
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork_source_save.take() {
        s.settings.artwork_source_busy = false;
        match result {
            Ok(preferences) => {
                s.settings.artwork_source = preferences.official_source;
                s.settings.artwork_source_error = None;
            }
            Err(error) => s.settings.artwork_source_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork_key_write.take() {
        s.settings.artwork_key_busy = false;
        match result {
            Ok(status) => {
                let text = format!(
                    "{} Test it before choosing artwork.",
                    artwork_storage_saved(status.storage)
                );
                s.settings.artwork_status = Some(status);
                s.settings.artwork_status_error = None;
                s.settings.artwork_key = TextEdit::default();
                s.settings.artwork_editing = false;
                s.settings.artwork_feedback = Some(ArtworkFeedback { error: false, text });
            }
            Err(error) => {
                s.settings.artwork_feedback = Some(ArtworkFeedback {
                    error: true,
                    text: error,
                });
            }
        }
        changed = true;
    }

    if let Some(result) = s.settings.artwork_key_test.take() {
        s.settings.artwork_key_busy = false;
        s.settings.artwork_feedback = Some(match result {
            Ok(()) => ArtworkFeedback {
                error: false,
                text: "SteamGridDB accepted the key.".to_owned(),
            },
            Err(error) => ArtworkFeedback {
                error: true,
                text: error,
            },
        });
        changed = true;
    }

    if let Some(result) = s.settings.artwork_key_clear.take() {
        s.settings.artwork_key_busy = false;
        match result {
            Ok(status) => {
                s.settings.artwork_status = Some(status);
                s.settings.artwork_status_error = None;
                s.settings.artwork_key = TextEdit::default();
                s.settings.artwork_editing = true;
                s.settings.artwork_feedback = Some(ArtworkFeedback {
                    error: false,
                    text: "SteamGridDB key cleared.".to_owned(),
                });
            }
            Err(error) => {
                s.settings.artwork_feedback = Some(ArtworkFeedback {
                    error: true,
                    text: error,
                });
            }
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

fn artwork_storage_saved(storage: &str) -> &'static str {
    match storage {
        "keyring" => "Key saved in the system keyring.",
        "file" => "Key saved in an owner-only local credentials file.",
        _ => "Key is active for this session only.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{
        AppState, Screen, sample_catalog_status, sample_library, sample_roots,
        sample_steam_overview,
    };
    use rune::{Env, Runtime};

    fn state() -> AppState {
        let mut state = AppState {
            context: None,
            screen: Screen::Settings,
            library: Some(sample_library()),
            roots: Some(sample_roots()),
            library_loading: false,
            ..AppState::default()
        };
        state.settings.steam = Some(sample_steam_overview());
        state.settings.steam_loading = false;
        state.settings.catalog = Some(sample_catalog_status());
        state.settings.catalog_loading = false;
        state.settings.artwork_status = Some(ArtworkKeyStatus {
            configured: true,
            storage: "keyring",
        });
        state.settings.artwork_status_loading = false;
        state.settings.artwork_editing = false;
        state
    }

    fn runtime(state: AppState) -> Runtime<AppState> {
        Runtime::new(
            state,
            crate::app::view,
            (1280.0, 1600.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        )
    }

    #[test]
    fn configured_key_actions_open_and_cancel_the_editor() {
        let mut runtime = runtime(state());
        runtime.frame(0.0);
        assert!(runtime.find("settings-artwork-source").is_some());
        assert!(runtime.find("settings-artwork-test").is_some());
        assert!(runtime.find("settings-artwork-replace").is_some());
        assert!(runtime.find("settings-artwork-clear").is_some());

        runtime.click("settings-artwork-replace");
        runtime.frame(1.0);
        assert!(runtime.find("settings-artwork-key").is_some());
        assert!(runtime.find("settings-artwork-key-save").is_some());
        assert!(runtime.find("settings-artwork-key-cancel").is_some());

        runtime.click("settings-artwork-key-cancel");
        runtime.frame(2.0);
        assert!(runtime.find("settings-artwork-key").is_none());
        assert!(runtime.find("settings-artwork-test").is_some());
    }

    #[test]
    fn saving_a_key_without_a_context_reports_feedback() {
        let mut state = state();
        state.settings.artwork_editing = true;
        state.settings.artwork_key = TextEdit::new("0123456789abcdef");
        save_artwork_key(&mut state);
        let feedback = state.settings.artwork_feedback.expect("feedback");
        assert!(feedback.error);
        assert!(feedback.text.contains("app context"));
        assert!(!state.settings.artwork_key_busy);
    }
}
