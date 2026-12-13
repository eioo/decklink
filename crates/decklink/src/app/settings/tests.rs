use super::*;
use rune::{Env, Runtime};

fn state() -> AppState {
    crate::app::tests::TestApp::settings()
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
        s.menu.request = Some(request);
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
    assert!(
        !runtime
            .state
            .menu
            .is_open(crate::app::menu::Menu::ArtworkSource)
    );
    assert!(runtime.state.settings.artwork.source_error.is_some());
}

#[test]
fn clicking_outside_the_artwork_picker_dismisses_it() {
    if rune::popup_menu_supported() {
        return;
    }
    let mut runtime = runtime(state());
    runtime.set_on_popup_menu(Some(|s: &mut AppState, request, _| {
        s.menu.request = Some(request);
    }));
    runtime.frame(0.0);
    runtime.click("settings-artwork-source");
    runtime.frame(1.0);
    assert!(runtime.find("popup-menu").is_some());

    runtime.pointer_down(4.0, 4.0);
    runtime.pointer_up(4.0, 4.0);
    runtime.frame(2.0);
    assert!(runtime.find("popup-menu").is_none());
    assert!(
        !runtime
            .state
            .menu
            .is_open(crate::app::menu::Menu::ArtworkSource)
    );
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
        runtime.state.settings.backups.confirm.as_deref(),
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
    assert!(runtime.state.settings.backups.confirm.is_none());

    runtime.click("settings-backup-restore-1796956800000-1-1");
    runtime.frame(3.0);
    runtime.click("settings-backup-confirm-1796956800000-1-1");
    runtime.frame(4.0);
    assert!(
        runtime
            .state
            .settings
            .backups
            .restore
            .error()
            .is_some_and(|error| error.contains("app context"))
    );
    assert!(runtime.state.settings.backups.restoring.is_none());
    assert!(runtime.find("settings-backups-error").is_some());
}

#[test]
fn backup_rows_and_confirmation_fit_a_960_window() {
    let mut state = state();
    state.settings.backups.confirm = Some("1796956800000-1-1".to_owned());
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
        .find(|element| element.key.as_deref() == Some("settings-backup-restore-1796870400000-1-2"))
        .expect("restored backup action");
    assert!(button.disabled);
    runtime.click("settings-backup-restore-1796870400000-1-2");
    runtime.frame(1.0);
    assert!(runtime.state.settings.backups.confirm.is_none());
}

#[test]
fn saving_a_key_without_a_context_reports_feedback() {
    let mut state = state();
    state.settings.artwork.editing = true;
    state.settings.artwork.key = TextEdit::new("0123456789abcdef");
    save_artwork_key(&mut state);
    let feedback = state.settings.artwork.feedback.expect("feedback");
    assert!(feedback.error);
    assert!(feedback.text.contains("app context"));
    assert!(!state.settings.artwork.key_busy);
}
