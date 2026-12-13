use crate::app::*;

use super::support::*;

#[test]
fn navigation_opens_settings_and_returns_to_the_library() {
    let state = sample_state();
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
    runtime.click("nav-settings");
    runtime.frame(1.0);
    assert!(runtime.find("settings-screen").is_some());
    runtime.click("nav-library");
    runtime.frame(2.0);
    assert!(runtime.find("library-screen").is_some());
}

#[test]
fn empty_library_opens_settings_from_its_action() {
    let mut library = sample_library();
    library.candidates.clear();
    library.installations.clear();
    let mut state = TestApp::empty();
    state.library = Some(library);
    state.roots.replace(Vec::new());
    state.view = Default::default();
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
    assert!(runtime.find("open-settings").is_some());
    runtime.click("open-settings");
    runtime.frame(1.0);
    assert!(runtime.find("settings-screen").is_some());
}

#[test]
fn skip_link_reveals_on_keyboard_focus_and_moves_to_main_content() {
    let state = sample_state();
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
    assert!(!runtime.state.skip_link_visible);
    runtime.key(KeyEvent {
        key: Key::Tab,
        mods: Mods::default(),
    });
    runtime.frame(1.0);
    assert_eq!(runtime.presented_focus_key(), Some("skip-link"));
    assert!(runtime.state.skip_link_visible);
    runtime.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    runtime.frame(2.0);
    assert_eq!(runtime.presented_focus_key(), Some("main-content"));
    assert!(!runtime.state.skip_link_visible);
}

#[test]
fn library_tab_traversal_moves_through_browsing_controls() {
    let state = sample_state();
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
    let mut keys = Vec::new();
    for _ in 0..28 {
        runtime.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        runtime.frame(2.0);
        if let Some(key) = runtime.presented_focus_key() {
            keys.push(key.to_owned());
        }
    }
    for expected in [
        "selection-toggle",
        "rescan",
        "library-search",
        "library-report",
    ] {
        assert!(
            keys.iter().any(|key| key == expected),
            "missing {expected}: {keys:?}"
        );
    }
    assert!(keys.windows(2).all(|pair| pair[0] != pair[1]));
}

#[test]
fn library_scene_renders_groups_and_selection_footer() {
    let mut state = sample_state();
    state.selection_mode = true;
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
    assert!(runtime.find("/home/player/Library/celeste").is_some());
    assert!(runtime.find("selection-footer").is_some());
    let footer = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("selection-footer"))
        .expect("selection footer")
        .rect;
    assert_eq!(footer[0], 56.0, "footer starts at the content edge");
    assert_eq!(footer[2], 1224.0, "footer spans the content width");
    assert_eq!(
        footer[1] + footer[3],
        800.0,
        "footer sits at the bottom shell edge"
    );
}

#[test]
fn virtual_library_mounts_only_the_visible_window_at_both_widths() {
    fn many_library(count: usize) -> LibrarySnapshot {
        let mut library = sample_library();
        let base = library
            .candidates
            .iter()
            .find(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
            .unwrap()
            .clone();
        library.candidates = (0..count)
            .map(|index| {
                let mut candidate = base.clone();
                let root = format!("/games/game-{index:04}");
                candidate.id = format!("{root}/game.exe");
                candidate.installation_id = root.clone();
                candidate.installation_root = root;
                candidate.executable = format!("{}/game.exe", candidate.installation_id);
                candidate.working_directory = candidate.installation_id.clone();
                candidate.title = format!("Game {index:04}");
                candidate
            })
            .collect();
        library.installations.clear();
        library
    }

    fn mounted_cards(width: f32, height: f32) -> usize {
        let mut state = TestApp::library();
        state.library = Some(many_library(500));
        let mut runtime = Runtime::new(
            state,
            view,
            (width, height),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        runtime
            .elements()
            .iter()
            .filter(|element| {
                element
                    .key
                    .as_deref()
                    .is_some_and(|key| key.contains("/games/game-"))
            })
            .count()
    }

    let primary = mounted_cards(1280.0, 800.0);
    let minimum = mounted_cards(960.0, 600.0);
    assert!(primary > 0 && minimum > 0);
    assert!(primary < 80, "mounted {primary} cards at 1280");
    assert!(minimum < 80, "mounted {minimum} cards at 960");
}
