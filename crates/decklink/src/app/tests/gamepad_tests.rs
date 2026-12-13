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
    for expected in ["Toggle", "Exit", "Navigate"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected}"
        );
    }
    assert!(!texts.iter().any(|text| text == "Select games"));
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
fn selection_and_screen_switch_work_without_dialog_shortcuts() {
    let mut runtime = runtime_with_gamepad();
    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Selection, tx);
    });
    runtime.frame(1.0);
    assert!(runtime.state.selection_mode);

    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::Back, tx);
    });
    runtime.frame(2.0);
    assert!(!runtime.state.selection_mode);

    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::ToggleScreen, tx);
    });
    runtime.frame(3.0);
    assert_eq!(runtime.state.screen, Screen::Settings);

    runtime.update(|s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(GamepadAction::ToggleScreen, tx);
    });
    runtime.frame(4.0);
    assert_eq!(runtime.state.screen, Screen::Library);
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
