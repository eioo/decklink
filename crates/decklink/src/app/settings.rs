//! Settings requests, Steam target confirmation and catalog refresh state.

mod artwork;
mod backups;
mod catalog;

pub use artwork::{
    begin_artwork_key_edit, cancel_artwork_key_edit, clear_artwork_key, open_artwork_source_menu,
    save_artwork_key, test_artwork_key,
};
pub use backups::{
    begin_restore_backup, cancel_restore_backup, refresh as refresh_backups, restore_backup,
};

use rune::{Latest, TextEdit};

use crate::app::AppState;
use crate::artwork::model::{ArtworkPreferences, OfficialArtworkSource};
use crate::catalog::CatalogStatus;
use crate::services::artwork::ArtworkKeyStatus;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::offline_import::{ImportBackupList, ImportBackupSummary};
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
    catalog_bootstrap: bool,
    catalog_load: Latest<CatalogStatus>,
    catalog_poll: Latest<CatalogStatus>,
    catalog_refresh: Latest<Result<CatalogStatus, String>>,
    last_catalog_poll: f64,
    pub backups: Option<ImportBackupList>,
    pub backups_loading: bool,
    pub backups_error: Option<String>,
    pub backups_notice: Option<String>,
    pub backup_confirm: Option<String>,
    pub backup_restoring: Option<String>,
    backups_load: Latest<Result<ImportBackupList, String>>,
    backup_restore: Latest<Result<ImportBackupSummary, String>>,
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
        self.catalog_refresh.set_waker(waker.clone());
        self.backups_load.set_waker(waker.clone());
        self.backup_restore.set_waker(waker);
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
        catalog::refresh_status(s);
    }
    artwork::refresh(s);
    backups::refresh(s);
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

pub fn bootstrap_catalog(s: &mut AppState) {
    catalog::bootstrap(s);
}

pub fn refresh_catalog(s: &mut AppState) {
    catalog::refresh(s);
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

    if let Some(result) = s.settings.backups_load.take() {
        s.settings.backups_loading = false;
        match result {
            Ok(list) => {
                s.settings.backups = Some(list);
                s.settings.backups_error = None;
            }
            Err(error) => s.settings.backups_error = Some(error),
        }
        changed = true;
    }

    if let Some(result) = s.settings.backup_restore.take() {
        s.settings.backup_restoring = None;
        s.settings.backup_confirm = None;
        match result {
            Ok(_) => {
                s.settings.backups_notice = Some("Backup restored.".to_owned());
                backups::refresh(s);
                s.refresh_library();
                refresh_steam(s);
            }
            Err(error) => s.settings.backups_error = Some(error),
        }
        changed = true;
    }

    changed |= catalog::poll(s, now);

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
        AppState, Screen, sample_catalog_status, sample_import_backups, sample_library,
        sample_roots, sample_steam_overview,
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
        state.settings.backups = Some(sample_import_backups());
        state.settings.backups_loading = false;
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
    fn artwork_source_menu_opens_and_picks_in_window() {
        if rune::popup_menu_supported() {
            return;
        }
        let mut runtime = runtime(state());
        runtime.set_on_popup_menu(Some(|s: &mut AppState, request, _| {
            s.popup_menu = Some(request);
        }));
        runtime.frame(0.0);
        runtime.click("settings-artwork-source");
        runtime.frame(1.0);
        assert!(runtime.find("popup-menu").is_some());
        assert!(runtime.find("popup-menu-item-steam").is_some());
        assert!(runtime.find("popup-menu-item-steamgriddb").is_some());

        runtime.click("popup-menu-item-steamgriddb");
        runtime.frame(2.0);
        assert!(runtime.find("popup-menu").is_none());
        assert!(!runtime.state.settings.artwork_source_menu_open);
        assert!(runtime.state.settings.artwork_source_error.is_some());
    }

    #[test]
    fn diagnostics_use_two_columns_and_show_the_import_notice() {
        let mut runtime = Runtime::new(
            state(),
            crate::app::view,
            (960.0, 600.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        let element = |runtime: &Runtime<AppState>, key: &str| {
            runtime
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key}"))
        };
        let version = element(&runtime, "settings-diagnostic-app-version");
        let writes = element(&runtime, "settings-diagnostic-steam-writes");
        assert!((version.rect[1] - writes.rect[1]).abs() < 0.5);
        assert!(writes.rect[0] > version.rect[0]);
        assert_eq!(writes.text.as_deref(), Some("Live + offline"));
        assert!(runtime.find("settings-import-notice").is_some());
    }

    #[test]
    fn backups_render_statuses_and_damaged_entries() {
        let mut runtime = runtime(state());
        runtime.frame(0.0);
        assert!(runtime.find("settings-backups").is_some());
        assert!(runtime.find("settings-backup-1796956800000-1-1").is_some());
        assert!(runtime.find("settings-backup-1796870400000-1-2").is_some());
        assert!(
            runtime
                .find("settings-backup-unreadable-1796784000000-1-3")
                .is_some()
        );
        let status = |runtime: &Runtime<AppState>, key: &str| {
            runtime
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some(key))
                .and_then(|element| element.text)
        };
        assert_eq!(
            status(&runtime, "settings-backup-status-1796956800000-1-1").as_deref(),
            Some("Committed")
        );
        assert_eq!(
            status(&runtime, "settings-backup-status-1796870400000-1-2").as_deref(),
            Some("Restored")
        );
    }

    #[test]
    fn restoring_a_backup_requires_confirmation_then_reports_missing_context() {
        let mut runtime = runtime(state());
        runtime.frame(0.0);
        runtime.click("settings-backup-restore-1796956800000-1-1");
        runtime.frame(1.0);
        assert_eq!(
            runtime.state.settings.backup_confirm.as_deref(),
            Some("1796956800000-1-1")
        );
        assert!(
            runtime
                .find("settings-backup-confirm-1796956800000-1-1")
                .is_some()
        );
        assert!(
            runtime
                .find("settings-backup-cancel-1796956800000-1-1")
                .is_some()
        );

        runtime.click("settings-backup-cancel-1796956800000-1-1");
        runtime.frame(2.0);
        assert!(runtime.state.settings.backup_confirm.is_none());

        runtime.click("settings-backup-restore-1796956800000-1-1");
        runtime.frame(3.0);
        runtime.click("settings-backup-confirm-1796956800000-1-1");
        runtime.frame(4.0);
        assert!(
            runtime
                .state
                .settings
                .backups_error
                .as_deref()
                .is_some_and(|error| error.contains("app context"))
        );
        assert!(runtime.state.settings.backup_restoring.is_none());
        assert!(runtime.find("settings-backups-error").is_some());
    }

    #[test]
    fn backup_rows_and_confirmation_fit_a_960_window() {
        let mut state = state();
        state.settings.backup_confirm = Some("1796956800000-1-1".to_owned());
        let mut runtime = Runtime::new(
            state,
            crate::app::view,
            (960.0, 600.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        for key in [
            "settings-backups",
            "settings-backup-1796956800000-1-1",
            "settings-backup-confirm-1796956800000-1-1",
            "settings-backup-cancel-1796956800000-1-1",
        ] {
            let element = runtime
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key}"));
            assert!(element.rect[2] > 0.0, "{key} has no width");
            assert!(
                element.rect[0] + element.rect[2] <= 960.0 + 0.5,
                "{key} overflows: {:?}",
                element.rect
            );
        }
    }

    #[test]
    fn restored_backups_cannot_be_restored_again() {
        let mut runtime = runtime(state());
        runtime.frame(0.0);
        let button = runtime
            .elements()
            .into_iter()
            .find(|element| {
                element.key.as_deref() == Some("settings-backup-restore-1796870400000-1-2")
            })
            .expect("restored backup action");
        assert!(button.disabled);
        runtime.click("settings-backup-restore-1796870400000-1-2");
        runtime.frame(1.0);
        assert!(runtime.state.settings.backup_confirm.is_none());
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
