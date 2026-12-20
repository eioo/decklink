use crate::app::*;

use super::support::*;

#[test]
fn catalog_status_appears_only_while_working() {
    let mut state = sample_state();
    state.settings.catalog.status = Some(sample_catalog_status());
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
        let status = s.settings.catalog.status.as_mut().unwrap();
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
        let status = s.settings.catalog.status.as_mut().unwrap();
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
    state.settings.catalog.status = Some(status);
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
    state.settings.steam.replace(sample_steam_overview());
    state.settings.catalog.status = Some(sample_catalog_status());
    state.settings.artwork.status = Some(crate::services::artwork::ArtworkKeyStatus {
        configured: true,
        storage: "keyring",
    });
    state.settings.artwork.status_loading = false;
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
