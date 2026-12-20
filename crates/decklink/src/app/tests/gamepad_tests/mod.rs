//! Controller hint band rendering and controller navigation tests.

mod library;
mod surfaces;

use crate::app::*;

use super::support::*;

pub(super) fn runtime_with_gamepad() -> Runtime<AppState> {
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

pub(super) fn press(runtime: &mut Runtime<AppState>, action: GamepadAction, frame: f64) {
    runtime.update(move |s: &mut AppState, tx: &mut rune::Tx| {
        s.apply_gamepad_action(action, tx);
    });
    runtime.frame(frame);
}

pub(super) fn focused(runtime: &Runtime<AppState>) -> Option<String> {
    runtime.presented_focus_key().map(str::to_owned)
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
