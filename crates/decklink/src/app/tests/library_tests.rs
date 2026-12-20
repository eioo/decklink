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
fn needs_sync_filter_shows_only_changed_imported_games_and_sits_after_missing_artwork() {
    let mut state = sample_state();
    let dredge = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Dredge")
        .unwrap()
        .id
        .clone();
    state.toggle_needs_sync();
    let groups = state.groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].target.id, dredge);

    state.set_filter(LibraryFilter::New);
    assert!(state.groups().is_empty());
    state.set_filter(LibraryFilter::All);
    state.toggle_needs_sync();
    assert_eq!(state.groups().len(), 12);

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
    let rect = |key: &str| {
        runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some(key))
            .map(|element| element.rect)
            .unwrap_or_else(|| panic!("missing {key}"))
    };
    let in_steam = rect("filter-in-steam");
    let divider = rect("toolbar-divider");
    let missing = rect("missing-artwork");
    let needs_sync = rect("needs-sync");
    assert!(divider[0] > in_steam[0] + in_steam[2]);
    assert!(missing[0] > divider[0] + divider[2]);
    assert!(needs_sync[0] > missing[0] + missing[2]);

    runtime.click("needs-sync");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| assert!(s.needs_sync()));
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
