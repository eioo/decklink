use crate::app::*;

use super::support::*;

fn runtime_with_gamepad() -> Runtime<AppState> {
    let mut state = sample_state();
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
    runtime
}

#[test]
fn controller_footer_appears_only_while_a_gamepad_is_connected() {
    let mut runtime = Runtime::new(
        sample_state(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    assert!(runtime.find("controller-footer").is_none());

    runtime.update(|s: &mut AppState, _| {
        s.gamepad
            .set(true, Some("Steam Deck Controller".to_owned()));
    });
    runtime.frame(1.0);
    let footer = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("controller-footer"))
        .expect("controller footer renders");
    assert_eq!(footer.rect[3], 44.0);
    assert_eq!(footer.rect[1] + footer.rect[3], 800.0);

    runtime.update(|s: &mut AppState, _| s.gamepad.set(false, None));
    runtime.frame(2.0);
    assert!(runtime.find("controller-footer").is_none());
}

#[test]
fn controller_footer_sits_below_the_selection_footer() {
    let mut runtime = runtime_with_gamepad();
    runtime.update(|s: &mut AppState, _| s.selection_mode = true);
    runtime.frame(1.0);
    let rect = |key: &str| {
        runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some(key))
            .map(|element| element.rect)
            .unwrap_or_else(|| panic!("missing {key}"))
    };
    let selection = rect("selection-footer");
    let controller = rect("controller-footer");
    assert_eq!(controller[1], selection[1] + selection[3]);
    assert_eq!(controller[3], 44.0);
}

#[test]
fn controller_footer_uses_selection_wording_in_selection_mode() {
    let mut runtime = runtime_with_gamepad();
    runtime.update(|s: &mut AppState, _| s.selection_mode = true);
    runtime.frame(1.0);
    let texts: Vec<String> = runtime
        .elements()
        .into_iter()
        .filter_map(|element| element.text)
        .collect();
    for expected in ["Toggle", "Exit", "Filter", "Sidebar", "Navigate"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected}"
        );
    }
    assert!(!texts.iter().any(|text| text == "Select games"));
}

#[test]
fn controller_footer_offers_filters_and_the_sidebar_where_they_apply() {
    let mut runtime = runtime_with_gamepad();
    let texts = |runtime: &Runtime<AppState>| -> Vec<String> {
        runtime
            .elements()
            .into_iter()
            .filter_map(|element| element.text)
            .collect()
    };
    let library = texts(&runtime);
    for expected in ["Select games", "Filter", "Sidebar"] {
        assert!(
            library.iter().any(|text| text == expected),
            "library band is missing {expected}: {library:?}"
        );
    }

    runtime.update(|s: &mut AppState, _| s.screen = Screen::Settings);
    runtime.frame(1.0);
    let settings = texts(&runtime);
    assert!(settings.iter().any(|text| text == "Sidebar"));
    assert!(
        !settings.iter().any(|text| text == "Filter"),
        "Settings has no shelf filter: {settings:?}"
    );
}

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

fn press(runtime: &mut Runtime<AppState>, action: GamepadAction, frame: f64) {
    runtime.update(move |s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(action, tx);
    });
    runtime.frame(frame);
}

fn focused(runtime: &Runtime<AppState>) -> Option<String> {
    runtime.presented_focus_key().map(str::to_owned)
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
