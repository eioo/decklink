use crate::app::library_view::{LibraryFilter, LibraryView};
use crate::app::*;

use super::support::*;

#[test]
fn conflict_filter_hides_and_resets_when_no_game_conflicts() {
    let mut state = sample_state();
    state.set_filter(LibraryFilter::Conflict);
    let mut library = sample_library();
    for candidate in &mut library.candidates {
        if candidate.status == crate::discovery::candidate::CandidateStatus::Conflict {
            candidate.status = crate::discovery::candidate::CandidateStatus::InSteam;
        }
    }
    state.set_library(library);
    assert_eq!(state.filter(), LibraryFilter::All);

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
    assert!(runtime.find("filter-conflict").is_none());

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
    assert!(runtime.find("filter-conflict").is_some());
}

#[test]
fn missing_artwork_filters_groups_and_recomputes_after_a_save() {
    let mut state = sample_state();
    let celeste = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
        .unwrap()
        .id
        .clone();
    state.toggle_missing_artwork();
    assert!(
        state
            .groups()
            .iter()
            .any(|group| group.target.id == celeste)
    );

    state.set_artwork_selected(vec![sample_candidate_artwork(&celeste, "Celeste")]);
    assert!(
        state
            .groups()
            .iter()
            .all(|group| group.target.id != celeste)
    );

    state.toggle_missing_artwork();
    assert!(
        state
            .groups()
            .iter()
            .any(|group| group.target.id == celeste)
    );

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
    assert!(runtime.find("missing-artwork").is_some());
    runtime.click("missing-artwork");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| assert!(s.missing_artwork()));
}

#[test]
fn list_and_report_rows_request_covers_for_visible_games() {
    for report_open in [false, true] {
        let mut state = TestApp::library();
        state.view.view = LibraryView::List;
        state.report.open = report_open;
        let group = state.groups()[0].clone();
        state.covers.set_url(
            &group.target.id,
            Some("https://example.test/cover.png".to_owned()),
        );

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
        runtime.update(|s: &mut AppState, _| {
            assert!(
                s.covers.queued_count() > 0,
                "visible list rows must request their cover (report open: {report_open})"
            );
        });
    }
}

#[test]
fn library_shows_needs_sync_beside_in_steam_for_changed_saved_games() {
    for view_mode in [LibraryView::Grid, LibraryView::List] {
        let mut state = sample_state();
        state.view.view = view_mode;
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
        assert!(texts.iter().any(|text| text == "In Steam"));
        assert!(texts.iter().any(|text| text == "Needs sync"));
    }
}
