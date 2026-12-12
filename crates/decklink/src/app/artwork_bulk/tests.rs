use super::*;
use crate::app::{
    sample_bulk_artwork_results, sample_library, sample_roots, sample_steam_status, view,
};

fn sample_state() -> AppState {
    AppState {
        context: None,
        library: Some(sample_library()),
        roots: Some(sample_roots()),
        steam: Some(sample_steam_status()),
        library_loading: false,
        view: Default::default(),
        ..AppState::default()
    }
}

#[test]
fn scope_counts_use_the_whole_library_and_ignore_filters() {
    let mut state = sample_state();
    let all = state
        .library
        .as_ref()
        .map(|library| {
            crate::app::library_view::groups(
                library,
                crate::app::library_view::LibraryViewPreferences {
                    filter: crate::app::library_view::LibraryFilter::All,
                    ..Default::default()
                },
                "",
            )
            .len()
        })
        .unwrap();
    assert_eq!(state.bulk_artwork_scope_count(BulkArtworkScope::All), all);
    assert_eq!(
        state.bulk_artwork_scope_count(BulkArtworkScope::Missing),
        all
    );
    let selected: Vec<String> = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .take(2)
        .map(|candidate| candidate.id.clone())
        .collect();
    state.selected.extend(selected);
    state.query = rune::TextEdit::new("no result");
    assert_eq!(
        state.bulk_artwork_scope_count(BulkArtworkScope::Selected),
        2
    );
}

#[test]
fn opening_defaults_to_selected_when_anything_is_selected() {
    let mut state = sample_state();
    state.selected.insert(
        state
            .library
            .as_ref()
            .unwrap()
            .candidates
            .first()
            .unwrap()
            .id
            .clone(),
    );
    state.open_bulk_artwork();
    assert!(state.bulk_artwork.open);
    assert_eq!(state.bulk_artwork.scope, BulkArtworkScope::Selected);
    assert_eq!(state.bulk_artwork_targets().len(), 1);

    let mut fresh = sample_state();
    fresh.open_bulk_artwork();
    assert_eq!(fresh.bulk_artwork.scope, BulkArtworkScope::Missing);
}

#[test]
fn missing_scope_keeps_existing_artwork_out_of_the_targets() {
    let mut state = sample_state();
    let keep = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .first()
        .unwrap()
        .id
        .clone();
    state.artwork_ui.selections.insert(
        keep.clone(),
        crate::app::sample_candidate_artwork(&keep, "Kept"),
    );
    state.bulk_artwork.open = true;
    state.bulk_artwork.scope = BulkArtworkScope::Missing;
    assert!(
        state
            .bulk_artwork_targets()
            .iter()
            .all(|target| target.candidate_id != keep)
    );
    state.bulk_artwork.scope = BulkArtworkScope::All;
    assert!(
        state
            .bulk_artwork_targets()
            .iter()
            .any(|target| target.candidate_id == keep)
    );
}

#[test]
fn running_without_context_reports_a_visible_error() {
    let mut state = sample_state();
    state.open_bulk_artwork();
    state.run_bulk_artwork();
    assert!(!state.bulk_artwork.running);
    assert!(
        state
            .bulk_artwork
            .error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
}

#[test]
fn header_action_opens_scope_dialog_and_close_restores_focus() {
    let state = sample_state();
    let mut runtime = rune::Runtime::new(
        state,
        view,
        (1280.0, 800.0),
        rune::Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    runtime.click("apply-official-artwork");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| assert!(s.bulk_artwork.open));
    assert!(runtime.find("bulk-artwork-dialog").is_some());
    runtime.click("bulk-artwork-scope-all");
    runtime.frame(2.0);
    runtime.update(|s: &mut AppState, _| assert_eq!(s.bulk_artwork.scope, BulkArtworkScope::All));
    runtime.click("bulk-artwork-cancel");
    runtime.frame(3.0);
    runtime.update(|s: &mut AppState, _| assert!(!s.bulk_artwork.open));
    assert_eq!(
        runtime.presented_focus_key(),
        Some("apply-official-artwork")
    );
}

#[test]
fn result_rows_show_saved_match_and_failed_states() {
    let mut state = sample_state();
    state.bulk_artwork = sample_bulk_artwork_results();
    let mut runtime = rune::Runtime::new(
        state,
        view,
        (1280.0, 800.0),
        rune::Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    assert!(runtime.find("bulk-artwork-dialog").is_some());
    assert!(runtime.find("bulk-artwork-row-0").is_some());
    assert!(runtime.find("bulk-artwork-match-2").is_some());
    assert!(runtime.find("bulk-artwork-done").is_some());
}

#[test]
fn running_scene_shows_progress_and_applying_rows() {
    use crate::app::sample_bulk_artwork_running;

    let mut state = sample_state();
    state.bulk_artwork = sample_bulk_artwork_running();
    let mut runtime = rune::Runtime::new(
        state,
        view,
        (1280.0, 800.0),
        rune::Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    assert!(runtime.find("bulk-artwork-dialog").is_some());
    assert!(runtime.find("bulk-artwork-progress").is_some());
    assert!(runtime.find("bulk-artwork-done").is_none());
    runtime.update(|s: &mut AppState, _| {
        assert!(s.bulk_artwork.running);
        assert_eq!(s.bulk_artwork.finished, 2);
        assert_eq!(s.bulk_artwork.total, 4);
    });
}

#[test]
fn running_scene_commits_with_reduced_motion() {
    use crate::app::sample_bulk_artwork_running;

    let mut state = sample_state();
    state.bulk_artwork = sample_bulk_artwork_running();
    let mut runtime = rune::Runtime::new(
        state,
        view,
        (1280.0, 800.0),
        rune::Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.set_system_reduced_motion(true);
    runtime.frame(0.0);
    assert!(runtime.find("bulk-artwork-dialog").is_some());
    assert!(runtime.find("bulk-artwork-progress").is_some());
}
