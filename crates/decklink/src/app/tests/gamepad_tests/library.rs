//! Controller navigation across the library, filters and sidebar.

use crate::app::*;

use super::super::support::*;
use super::{focused, press, runtime_with_gamepad};

#[test]
fn dpad_enters_the_library_and_moves_spatially() {
    let mut runtime = runtime_with_gamepad();
    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Down, tx);
    });
    runtime.frame(1.0);
    let first = runtime
        .presented_focus_key()
        .expect("focus enters the first card")
        .to_owned();
    assert!(first.starts_with("/"), "focused a library card: {first}");

    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Right, tx);
    });
    runtime.frame(2.0);
    let second = runtime
        .presented_focus_key()
        .expect("focus stays in the library")
        .to_owned();
    assert_ne!(first, second, "Right moves to the next cover");
    assert!(second.starts_with("/"), "focused a library card: {second}");
}

#[test]
fn confirm_from_a_cold_start_opens_the_first_card() {
    let mut runtime = runtime_with_gamepad();
    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Confirm, tx);
    });
    runtime.frame(1.0);
    assert!(runtime.state.inspector.is_open());
}

#[test]
fn confirm_opens_the_focused_card_and_back_closes_it() {
    let mut runtime = runtime_with_gamepad();
    for (frame, action) in [(1.0, GamepadAction::Down), (2.0, GamepadAction::Confirm)] {
        runtime.update(move |s: &mut AppState, tx: &mut rune::Tx| {
            s.apply_gamepad_action(action, tx);
        });
        runtime.frame(frame);
    }
    assert!(runtime.state.inspector.is_open());

    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Back, tx);
    });
    runtime.frame(3.0);
    assert!(!runtime.state.inspector.is_open());
}

#[test]
fn right_from_missing_artwork_visits_needs_sync_then_the_sort_button() {
    let mut state = TestApp::library();
    state.view.sort = LibrarySort::Status;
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
    runtime.update(|_, tx: &mut rune::Tx| tx.focus("missing-artwork", true));
    runtime.frame(1.0);
    assert_eq!(focused(&runtime).as_deref(), Some("missing-artwork"));

    press(&mut runtime, GamepadAction::Right, 2.0);
    assert_eq!(focused(&runtime).as_deref(), Some("needs-sync"));

    press(&mut runtime, GamepadAction::Right, 3.0);
    assert_eq!(focused(&runtime).as_deref(), Some("sort"));

    press(&mut runtime, GamepadAction::Left, 4.0);
    assert_eq!(focused(&runtime).as_deref(), Some("needs-sync"));

    press(&mut runtime, GamepadAction::Left, 5.0);
    assert_eq!(focused(&runtime).as_deref(), Some("missing-artwork"));

    press(&mut runtime, GamepadAction::Down, 6.0);
    let card = focused(&runtime).expect("Down leaves the toolbar for the shelf");
    assert!(card.starts_with('/'), "focused a library card: {card}");
}

#[test]
fn selection_toggles_on_the_controller() {
    let mut runtime = runtime_with_gamepad();
    press(&mut runtime, GamepadAction::Selection, 1.0);
    assert!(runtime.state.selection_mode);

    press(&mut runtime, GamepadAction::Down, 2.0);
    let selected_before = runtime.state.selected.len();
    press(&mut runtime, GamepadAction::Confirm, 3.0);
    assert_eq!(
        runtime.state.selected.len(),
        selected_before + 1,
        "A toggles the focused game in selection mode"
    );

    press(&mut runtime, GamepadAction::Back, 4.0);
    assert!(!runtime.state.selection_mode, "B exits selection mode");
}

#[test]
fn shoulder_buttons_cycle_the_shelf_filter_without_wrapping_past_hidden_ones() {
    let mut runtime = runtime_with_gamepad();
    let filters: Vec<LibraryFilter> = LibraryFilter::ALL
        .into_iter()
        .filter(|filter| runtime.state.filter_available(*filter))
        .collect();
    assert!(filters.len() >= 3, "sample library filter set: {filters:?}");

    for _ in 0..(filters.len() * 2) {
        let current = runtime.state.filter();
        let next = (filters
            .iter()
            .position(|f| *f == current)
            .expect("filter is available")
            + 1)
            % filters.len();
        press(&mut runtime, GamepadAction::FilterNext, 1.0);
        assert_eq!(
            runtime.state.filter(),
            filters[next],
            "R1 steps to the next available filter"
        );
    }

    for _ in 0..(filters.len() * 2) {
        let current = runtime.state.filter();
        let previous = (filters
            .iter()
            .position(|f| *f == current)
            .expect("filter is available")
            + filters.len()
            - 1)
            % filters.len();
        press(&mut runtime, GamepadAction::FilterPrev, 2.0);
        assert_eq!(
            runtime.state.filter(),
            filters[previous],
            "L1 steps to the previous available filter"
        );
    }
}

#[test]
fn start_focuses_the_sidebar_and_the_dpad_switches_screens() {
    let mut runtime = runtime_with_gamepad();
    press(&mut runtime, GamepadAction::FocusRail, 1.0);
    assert_eq!(focused(&runtime).as_deref(), Some("nav-library"));

    press(&mut runtime, GamepadAction::Down, 2.0);
    assert_eq!(focused(&runtime).as_deref(), Some("nav-settings"));

    press(&mut runtime, GamepadAction::Confirm, 3.0);
    assert_eq!(runtime.state.screen, Screen::Settings);

    press(&mut runtime, GamepadAction::FocusRail, 4.0);
    assert_eq!(focused(&runtime).as_deref(), Some("nav-settings"));

    press(&mut runtime, GamepadAction::Up, 5.0);
    assert_eq!(focused(&runtime).as_deref(), Some("nav-library"));

    press(&mut runtime, GamepadAction::Confirm, 6.0);
    assert_eq!(runtime.state.screen, Screen::Library);
}

#[test]
fn back_in_settings_leaves_the_screen_alone() {
    let mut runtime = runtime_with_gamepad();
    runtime.update(|s: &mut AppState, _| s.screen = Screen::Settings);
    runtime.frame(1.0);
    press(&mut runtime, GamepadAction::Back, 2.0);
    assert_eq!(
        runtime.state.screen,
        Screen::Settings,
        "B only closes overlays now; Start reaches the sidebar"
    );
}

#[test]
fn the_sidebar_hands_focus_back_to_the_active_pane() {
    let mut runtime = runtime_with_gamepad();

    press(&mut runtime, GamepadAction::FocusRail, 1.0);
    assert_eq!(focused(&runtime).as_deref(), Some("nav-library"));
    press(&mut runtime, GamepadAction::Right, 2.0);
    let key = focused(&runtime).expect("Right leaves the sidebar");
    assert!(key.starts_with('/'), "Right lands on a shelf card: {key}");

    press(&mut runtime, GamepadAction::FocusRail, 3.0);
    press(&mut runtime, GamepadAction::Back, 4.0);
    let key = focused(&runtime).expect("B leaves the sidebar");
    assert!(key.starts_with('/'), "B lands on a shelf card: {key}");

    runtime.update(|s: &mut AppState, _| s.screen = Screen::Settings);
    runtime.frame(5.0);
    press(&mut runtime, GamepadAction::FocusRail, 6.0);
    assert_eq!(focused(&runtime).as_deref(), Some("nav-settings"));
    press(&mut runtime, GamepadAction::Right, 7.0);
    let key = focused(&runtime).expect("Right leaves the Settings sidebar");
    assert!(key.starts_with("settings-"), "Right enters Settings: {key}");
}

#[test]
fn start_never_reaches_the_sidebar_through_an_overlay() {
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

    press(&mut runtime, GamepadAction::FocusRail, 1.0);
    assert!(runtime.state.inspector.is_open());
    assert!(
        !focused(&runtime).is_some_and(|key| key.starts_with("nav-")),
        "Start leaves an open drawer alone"
    );
}
