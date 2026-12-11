use super::*;
use crate::app::library_view::LibraryViewPreferences;
use crate::app::{
    AppState, Screen, sample_candidate_artwork, sample_library, sample_roots, sample_steam_matches,
};
use rune::{Env, Runtime};

fn state_with_inspector() -> AppState {
    let library = sample_library();
    let candidate_id = library
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
        .map(|candidate| candidate.id.clone())
        .expect("sample Celeste");
    let mut state = AppState {
        context: None,
        library: Some(library),
        roots: Some(sample_roots()),
        library_loading: false,
        view: LibraryViewPreferences::default(),
        ..AppState::default()
    };
    state.open_inspector(&candidate_id);
    let artwork = sample_candidate_artwork(&candidate_id, "Celeste");
    state.artwork_ui.selections.insert(candidate_id, artwork);
    state
}

fn runtime(state: AppState) -> Runtime<AppState> {
    Runtime::new(
        state,
        crate::app::view,
        (1280.0, 800.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    )
}

#[test]
fn artwork_panel_renders_saved_actions_and_opens_the_gallery() {
    let mut runtime = runtime(state_with_inspector());
    runtime.frame(0.0);
    assert!(runtime.find("inspector-artwork").is_some());
    assert!(runtime.find("artwork-official").is_some());
    assert!(runtime.find("artwork-view-saved").is_some());
    assert!(runtime.find("artwork-delete").is_some());

    runtime.click("artwork-view-saved");
    runtime.frame(1.0);
    assert!(runtime.find("saved-artwork-dialog").is_some());
    assert!(runtime.state.artwork_ui.saved_dialog_open);

    runtime.click("saved-artwork-close");
    runtime.frame(2.0);
    assert!(runtime.find("saved-artwork-dialog").is_none());
    assert!(!runtime.state.artwork_ui.saved_dialog_open);
}

#[test]
fn match_dialog_toggles_rename_and_closes_without_closing_the_inspector() {
    let mut state = state_with_inspector();
    state.artwork_ui.match_dialog = Some(SteamMatchDialog {
        query: TextEdit::new("Celeste"),
        candidates: sample_steam_matches(),
        update_name: true,
        error: None,
    });
    let mut runtime = runtime(state);
    runtime.frame(0.0);
    assert!(runtime.find("steam-match-dialog").is_some());
    assert!(runtime.find("steam-match-504230").is_some());

    runtime.click("steam-match-update-name");
    runtime.frame(1.0);
    assert!(
        !runtime
            .state
            .artwork_ui
            .match_dialog
            .as_ref()
            .expect("match dialog")
            .update_name
    );

    runtime.click("steam-match-cancel");
    runtime.frame(2.0);
    assert!(runtime.find("steam-match-dialog").is_none());
    assert!(runtime.state.inspector.is_open());
    assert_eq!(runtime.state.screen, Screen::Library);
}

#[test]
fn official_artwork_without_a_context_reports_a_visible_error() {
    let mut state = state_with_inspector();
    state.use_official_artwork();
    assert!(
        state
            .artwork_ui
            .error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
    assert!(!state.artwork_ui.official_busy);
}

#[test]
fn artwork_work_blocks_closing_the_inspector() {
    let mut state = state_with_inspector();
    state.artwork_ui.official_busy = true;
    state.request_close_inspector();
    assert!(state.inspector.is_open());

    state.artwork_ui.official_busy = false;
    state.request_close_inspector();
    assert!(!state.inspector.is_open());
    assert!(state.artwork_ui.match_dialog.is_none());
}
