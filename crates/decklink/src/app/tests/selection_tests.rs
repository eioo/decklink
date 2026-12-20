use crate::app::library_view::LibraryFilter;
use crate::app::*;

use super::support::*;

#[test]
fn selection_only_accepts_discovered_candidates_and_toggles() {
    let mut state = sample_state();
    state.selection_mode = true;
    let discovered = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| {
            candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
        })
        .unwrap()
        .id
        .clone();
    let in_steam = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.status == crate::discovery::candidate::CandidateStatus::InSteam)
        .unwrap()
        .id
        .clone();

    state.toggle_selection(&discovered);
    assert!(state.selected.contains(&discovered));
    state.toggle_selection(&discovered);
    assert!(state.selected.is_empty());
    state.toggle_selection(&in_steam);
    assert!(state.selected.is_empty());
}

#[test]
fn exiting_selection_from_the_footer_restores_toggle_focus() {
    let mut state = sample_state();
    let discovered = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| {
            candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
        })
        .unwrap()
        .id
        .clone();
    state.selection_mode = true;
    state.selected.insert(discovered);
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
    assert!(runtime.find("selection-footer").is_some());
    runtime.click("exit-selection");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(!s.selection_mode);
        assert!(s.selected.is_empty());
    });
    assert_eq!(runtime.presented_focus_key(), Some("selection-toggle"));
}

#[test]
fn hidden_selection_footer_warns_and_show_all_restores_filters() {
    let mut state = sample_state();
    let selected = state
        .library
        .as_ref()
        .and_then(|library| {
            library.candidates.iter().find(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::InSteam
            })
        })
        .map(|candidate| candidate.id.clone())
        .expect("in-steam candidate");
    state.selection_mode = true;
    state.selected.insert(selected);
    state.set_filter(LibraryFilter::New);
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
    assert!(runtime.find("selection-hidden").is_some());
    assert!(runtime.find("selection-show-all").is_some());
    runtime.click("selection-show-all");
    runtime.frame(1.0);
    assert_eq!(runtime.state.filter(), LibraryFilter::All);
    assert!(runtime.find("selection-hidden").is_none());
}

#[test]
fn select_all_shown_toggles_only_visible_discovered_games() {
    let mut state = sample_state();
    state.selection_mode = true;
    state.set_filter(LibraryFilter::New);
    let visible = state.visible_selectable_ids();
    assert!(!visible.is_empty());
    state.toggle_visible_selection();
    assert!(state.all_visible_selected());
    assert!(visible.iter().all(|id| state.selected.contains(id)));
    state.toggle_visible_selection();
    assert!(!state.all_visible_selected());
    assert!(state.selected.is_empty());
}

#[test]
fn hidden_selection_offers_show_all_and_clears_filters() {
    let mut state = sample_state();
    let selected = state
        .library
        .as_ref()
        .and_then(|library| {
            library.candidates.iter().find(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::InSteam
            })
        })
        .map(|candidate| candidate.id.clone())
        .expect("in-steam candidate");
    state.selection_mode = true;
    state.selected.insert(selected);
    state.set_filter(LibraryFilter::New);
    assert_eq!(state.hidden_selected_count(), 1);

    state.show_all_selected();
    assert_eq!(state.filter(), LibraryFilter::All);
    assert!(state.query.text.is_empty());
    assert_eq!(state.hidden_selected_count(), 0);
}
