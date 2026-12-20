//! Controller navigation in Settings, dialogs and the game-details drawer.

use crate::app::*;

use super::super::support::*;
use super::{focused, press, runtime_with_gamepad};

#[test]
fn busy_overlay_does_not_offer_back() {
    let mut state = sample_state();
    state
        .gamepad
        .set(true, Some("Steam Deck Controller".to_owned()));
    state.batch = sample_batch_import_running();
    state.batch.open = true;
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
    let texts: Vec<String> = runtime
        .elements()
        .into_iter()
        .filter_map(|element| element.text)
        .collect();
    assert!(texts.iter().any(|text| text == "Select"));
    assert!(!texts.iter().any(|text| text == "Back"));
}

#[test]
fn dpad_enters_settings_at_the_first_content_control() {
    let mut state = sample_state();
    state
        .gamepad
        .set(true, Some("Steam Deck Controller".to_owned()));
    state.screen = Screen::Settings;
    state.settings.steam.replace(sample_steam_overview());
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
    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Down, tx);
    });
    runtime.frame(1.0);
    let focused = runtime
        .presented_focus_key()
        .expect("D-pad enters Settings controls");
    assert_ne!(focused, "skip-link");
    assert_ne!(focused, "main-content");
}

#[test]
fn dpad_down_leaves_the_search_field() {
    let mut runtime = runtime_with_gamepad();
    runtime.update(|_s: &mut AppState, tx: &mut rune::Tx| tx.focus("library-search", true));
    runtime.frame(1.0);
    assert_eq!(runtime.presented_focus_key(), Some("library-search"));
    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Down, tx);
    });
    runtime.frame(2.0);
    assert_ne!(
        runtime.presented_focus_key(),
        Some("library-search"),
        "D-pad must not trap focus in the search field"
    );
}

#[test]
fn dpad_left_and_right_leave_the_search_field() {
    let mut runtime = runtime_with_gamepad();
    for (action, frame) in [(GamepadAction::Right, 1.0), (GamepadAction::Left, 3.0)] {
        runtime.update(|_s: &mut AppState, tx: &mut rune::Tx| tx.focus("library-search", true));
        runtime.frame(frame - 0.5);
        assert_eq!(runtime.presented_focus_key(), Some("library-search"));
        press(&mut runtime, action, frame);
        assert_ne!(
            runtime.presented_focus_key(),
            Some("library-search"),
            "{action:?} must leave the search field"
        );
    }
}

#[test]
fn settings_dpad_reaches_every_section_and_returns() {
    let mut state = TestApp::settings();
    state
        .gamepad
        .set(true, Some("Steam Deck Controller".to_owned()));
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

    let mut visited: Vec<String> = Vec::new();
    for step in 1..40 {
        press(&mut runtime, GamepadAction::Down, step as f64);
        if let Some(key) = focused(&runtime)
            && visited.last() != Some(&key)
        {
            visited.push(key);
        }
    }
    for expected in [
        "settings-refresh-steam",
        "settings-add-folder",
        "settings-add-executable",
        "settings-artwork-source",
        "settings-artwork-clear",
        "catalog-refresh",
        "settings-backups-refresh",
    ] {
        assert!(
            visited.iter().any(|key| key == expected),
            "D-pad reached {expected}: {visited:?}"
        );
    }
    assert!(
        visited
            .iter()
            .any(|key| key.starts_with("settings-backup-restore-")),
        "D-pad reached the backup actions: {visited:?}"
    );
    let artwork = visited
        .iter()
        .position(|key| key == "settings-artwork-source")
        .expect("artwork source is in the path");
    assert_ne!(
        visited.get(artwork + 1).map(String::as_str),
        Some("settings-artwork-source"),
        "the artwork source trigger must not swallow the D-pad: {visited:?}"
    );

    for step in 40..80 {
        press(&mut runtime, GamepadAction::Up, step as f64);
    }
    assert_eq!(
        focused(&runtime).as_deref(),
        Some("settings-refresh-steam"),
        "Up walks back to the first Settings control"
    );
}

#[test]
fn controller_opens_a_select_trigger_and_back_closes_its_menu() {
    if rune::popup_menu_supported() {
        return;
    }
    let mut state = TestApp::settings();
    state
        .gamepad
        .set(true, Some("Steam Deck Controller".to_owned()));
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
        s.menu.request = Some(request);
    }));
    runtime.frame(0.0);
    runtime.update(|_s: &mut AppState, tx: &mut rune::Tx| {
        tx.focus("settings-artwork-source", true);
    });
    runtime.frame(1.0);

    press(&mut runtime, GamepadAction::Confirm, 2.0);
    assert!(
        runtime
            .state
            .menu
            .is_open(crate::app::menu::Menu::ArtworkSource),
        "A opens the picker"
    );
    assert!(runtime.find("popup-menu").is_some());

    press(&mut runtime, GamepadAction::Down, 3.0);
    press(&mut runtime, GamepadAction::Confirm, 4.0);
    assert!(
        !runtime
            .state
            .menu
            .is_open(crate::app::menu::Menu::ArtworkSource),
        "A picks the highlighted entry"
    );
    assert!(runtime.find("popup-menu").is_none());
    assert_eq!(
        focused(&runtime).as_deref(),
        Some("settings-artwork-source"),
        "picking returns focus to the trigger"
    );

    press(&mut runtime, GamepadAction::Confirm, 5.0);
    assert!(runtime.find("popup-menu").is_some());
    press(&mut runtime, GamepadAction::Back, 6.0);
    assert!(runtime.find("popup-menu").is_none(), "B closes the picker");
}

#[test]
fn controller_keeps_focus_inside_the_game_details_drawer() {
    let mut state = TestApp::with_inspector();
    state
        .gamepad
        .set(true, Some("Steam Deck Controller".to_owned()));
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

    for step in 1..12 {
        press(&mut runtime, GamepadAction::Down, step as f64);
        let key = focused(&runtime).expect("the drawer holds focus");
        assert!(
            !key.starts_with('/'),
            "focus escaped the drawer into the library: {key}"
        );
    }
    assert!(runtime.state.inspector.is_open());

    press(&mut runtime, GamepadAction::Back, 12.0);
    assert!(!runtime.state.inspector.is_open(), "B closes the drawer");

    press(&mut runtime, GamepadAction::Down, 13.0);
    let key = focused(&runtime).expect("focus returns to the shelf");
    assert!(
        key.starts_with('/'),
        "the next D-pad press selects a card again: {key}"
    );
}

#[test]
fn controller_can_run_a_pending_import_and_back_out() {
    let mut state = TestApp::import();
    state.import.open = true;
    state
        .gamepad
        .set(true, Some("Steam Deck Controller".to_owned()));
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

    press(&mut runtime, GamepadAction::Down, 1.0);
    let key = focused(&runtime).expect("the dialog takes focus");
    assert!(
        key.starts_with("import-"),
        "focus enters the import dialog: {key}"
    );

    press(&mut runtime, GamepadAction::Back, 2.0);
    assert!(!runtime.state.import.open, "B closes the import review");
}
