use crate::app::*;

use super::support::*;

#[test]
fn name_change_highlight_expires_and_respects_reduced_motion() {
    let mut runtime = Runtime::new(
        inspector_artwork_state(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.update(|s: &mut AppState, _| {
        s.inspector.name_feedback_until = Some(7.0);
        s.inspector.name_feedback_id = 7;
    });
    runtime.frame(0.0);
    assert!(runtime.find("inspector-name-highlight-7").is_some());

    runtime.set_system_reduced_motion(true);
    runtime.frame(1.0);
    assert!(runtime.find("inspector-name-highlight-7").is_none());

    runtime.set_system_reduced_motion(false);
    runtime.frame(2.0);
    assert!(runtime.find("inspector-name-highlight-7").is_some());

    runtime.update(|s: &mut AppState, _| {
        assert!(!s.poll_name_feedback(6.0));
        assert!(s.poll_name_feedback(8.0));
        assert!(s.inspector.name_feedback_until.is_none());
    });
}

#[test]
fn saved_artwork_and_match_dialog_return_focus() {
    let mut runtime = Runtime::new(
        inspector_artwork_state(),
        view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    runtime.click("artwork-view-saved");
    runtime.frame(1.0);
    assert!(runtime.find("saved-artwork-dialog").is_some());
    runtime.click("saved-artwork-close");
    runtime.frame(2.0);
    assert!(runtime.find("saved-artwork-dialog").is_none());
    assert_eq!(runtime.presented_focus_key(), Some("artwork-view-saved"));

    runtime.update(|s: &mut AppState, _| {
        s.artwork_ui.match_dialog = Some(crate::app::artwork_ui::SteamMatchDialog {
            query: TextEdit::new("Celeste"),
            candidates: sample_steam_matches(),
            update_name: true,
            error: None,
        });
    });
    runtime.frame(3.0);
    assert!(runtime.find("steam-match-dialog").is_some());
    runtime.click("steam-match-close");
    runtime.frame(4.0);
    assert!(runtime.find("steam-match-dialog").is_none());
    assert_eq!(runtime.presented_focus_key(), Some("artwork-official"));
}

#[test]
fn artwork_picker_fits_both_target_sizes_and_switches_categories() {
    for (width, height) in [(1280.0, 800.0), (960.0, 600.0)] {
        let mut runtime = Runtime::new(
            artwork_picker_state(),
            view,
            (width, height),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        runtime.frame(0.0);
        assert!(runtime.find("artwork-picker").is_some());
        assert!(runtime.find("artwork-picker-query").is_some());
        assert!(runtime.find("artwork-picker-search").is_some());
        assert!(runtime.find("artwork-picker-save").is_some());
        assert!(runtime.find("artwork-picker-clear").is_some());
        assert!(runtime.find("artwork-picker-match").is_some());
        assert!(runtime.find("artwork-category-portrait").is_some());
        assert!(runtime.find("artwork-asset-100").is_some());

        for (index, (category, asset)) in [
            ("portrait", "artwork-asset-100"),
            ("landscape", "artwork-asset-200"),
            ("hero", "artwork-asset-300"),
            ("logo", "artwork-asset-400"),
            ("icon", "artwork-asset-500"),
        ]
        .into_iter()
        .enumerate()
        {
            runtime.click(&format!("artwork-category-{category}"));
            runtime.frame(1.0 + index as f64);
            assert!(runtime.find(asset).is_some(), "category {category}");
        }

        runtime.click("artwork-category-landscape");
        runtime.frame(6.0);
        assert!(runtime.find("artwork-asset-200").is_some());
        assert!(runtime.find("artwork-asset-100").is_none());

        runtime.click("artwork-asset-200");
        runtime.frame(7.0);
        runtime.update(|s: &mut AppState, _| {
            let picker = s.artwork_ui.picker.as_ref().expect("picker");
            assert!(
                picker
                    .choices
                    .contains_key(&crate::artwork::model::ArtworkCategory::Landscape)
            );
            assert_eq!(picker.choices.len(), 3);
        });

        runtime.click("artwork-picker-save");
        runtime.frame(8.0);
        runtime.update(|s: &mut AppState, _| {
            let picker = s.artwork_ui.picker.as_ref().expect("picker");
            assert!(
                picker
                    .save_error
                    .as_deref()
                    .is_some_and(|error| error.contains("app context"))
            );
        });

        runtime.click("artwork-picker-close");
        runtime.frame(9.0);
        assert!(runtime.find("artwork-picker").is_none());
    }
}

#[test]
fn artwork_picker_lists_matches_without_auto_selecting() {
    let mut state = artwork_picker_state();
    let picker = state.artwork_ui.picker.as_mut().expect("picker");
    picker.query_dirty = true;
    picker.auto_search = false;
    picker.games = sample_artwork_games();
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
    assert!(runtime.find("artwork-picker-game-5678").is_some());
    runtime.update(|s: &mut AppState, _| {
        let picker = s.artwork_ui.picker.as_ref().expect("picker");
        assert_eq!(picker.game.as_ref().map(|game| game.id), Some(1234));
    });

    runtime.click("artwork-picker-game-5678");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| {
        let picker = s.artwork_ui.picker.as_ref().expect("picker");
        assert_eq!(picker.game.as_ref().map(|game| game.id), Some(5678));
        assert!(picker.choices.is_empty());
        assert!(!picker.query_dirty);
    });
}

#[test]
fn artwork_picker_without_a_key_hides_search_and_gallery() {
    let mut state = artwork_picker_state();
    let picker = state.artwork_ui.picker.as_mut().expect("picker");
    picker.key_status = Some(crate::services::artwork::ArtworkKeyStatus {
        configured: false,
        storage: "session",
    });
    picker.key_loading = false;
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
    assert!(runtime.find("artwork-picker").is_some());
    assert!(runtime.find("artwork-picker-query").is_none());
    assert!(runtime.find("artwork-category-portrait").is_none());
    assert!(runtime.find("artwork-picker-clear").is_some());
}
