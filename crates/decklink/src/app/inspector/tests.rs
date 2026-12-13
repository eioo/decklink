use super::*;
use crate::app::sample_library;
use crate::discovery::candidate::CandidateStatus;

fn state() -> AppState {
    let mut state = AppState {
        context: None,
        library: Some(sample_library()),
        library_loading: false,
        ..AppState::default()
    };
    let id = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| {
            candidate.title == "Celeste"
                && candidate.status == CandidateStatus::Discovered
                && candidate.recommended
        })
        .unwrap()
        .id
        .clone();
    state.open_inspector(&id);
    state
}

#[test]
fn draft_tracks_every_launch_setting_and_resets_them() {
    let mut state = state();
    assert!(!state.inspector_dirty());
    state.inspector.draft.title = TextEdit::new("Celeste Prime");
    state.inspector.draft.executable = TextEdit::new("/games/celeste/prime.exe");
    state.inspector.draft.working_directory = TextEdit::new("/games/celeste/bin");
    state.inspector.draft.launch_options = TextEdit::new("-windowed");
    state.inspector.draft.compatibility_tool = "proton_9".to_owned();
    assert!(state.inspector_dirty());

    state.cancel_inspector_edit();
    assert!(!state.inspector_dirty());
    assert_eq!(state.inspector.draft.launch_options.text, "");
    assert_eq!(state.inspector.draft.compatibility_tool, "");
}

#[test]
fn display_name_uses_the_installation_title() {
    let mut state = state();
    let id = state.inspector.candidate_id().unwrap().to_owned();
    let group_id = state.inspected_group().unwrap().id;
    let installation = state
        .library
        .as_mut()
        .unwrap()
        .installations
        .iter_mut()
        .find(|installation| installation.id == group_id)
        .unwrap();
    installation.title = "Celeste Prime".to_owned();

    state.open_inspector(&id);

    assert_eq!(state.inspector.draft.title.text, "Celeste Prime");
    assert_eq!(state.inspected_group().unwrap().title, "Celeste Prime");
    assert!(!state.inspector_dirty());
}

#[test]
fn dirty_close_asks_before_discarding() {
    let mut state = state();
    state.inspector.draft.title = TextEdit::new("Celeste Prime");
    state.request_close_inspector();
    assert!(state.inspector.is_open());
    assert!(state.inspector.confirm_discard);

    state.keep_editing_inspector();
    assert!(!state.inspector.confirm_discard);
    assert!(state.inspector.is_open());

    state.request_close_inspector();
    state.discard_and_close_inspector();
    assert!(!state.inspector.is_open());
}

#[test]
fn clean_close_does_not_ask() {
    let mut state = state();
    state.request_close_inspector();
    assert!(!state.inspector.is_open());
    assert!(!state.inspector.confirm_discard);
}

#[test]
fn installation_edit_keeps_identity_alternatives_and_ignored_targets() {
    let mut state = state();
    let library = state.library.as_mut().unwrap();
    let group = group_for_candidate(library, state.inspector.candidate_id().unwrap()).unwrap();
    let installation = library
        .installations
        .iter_mut()
        .find(|installation| installation.id == group.id)
        .unwrap();
    installation.identity.app_id = Some(998_877);
    installation.identity.sgdb_game_id = Some(42);
    installation.identity.sgdb_name = Some("Celeste".to_owned());
    installation.provisional = false;

    let alternative = group
        .targets
        .iter()
        .find(|candidate| candidate.id != group.target.id)
        .unwrap()
        .clone();
    let library = state.library.as_ref().unwrap();
    let edit = installation_edit(library, &group, &alternative);

    assert_eq!(edit.id, group.id);
    assert_eq!(edit.preferred_target.as_ref().unwrap().id, alternative.id);
    assert_eq!(edit.alternative_target_ids, vec![group.target.id.clone()]);
    assert!(edit.ignored_target_ids.is_empty());
    assert_eq!(edit.app_id, Some(998_877));
    assert_eq!(edit.sgdb_game_id, Some(42));
    assert_eq!(edit.sgdb_name.as_deref(), Some("Celeste"));
    assert!(edit.confirmed);
}

#[test]
fn compatibility_choices_keep_removed_saved_tool_visible() {
    let tools = vec![CompatibilityTool {
        id: "proton_9".to_owned(),
        label: "Proton 9.0".to_owned(),
    }];
    let choices = compatibility_choices(&tools, "GE-Proton8");
    assert_eq!(
        choices[0],
        (STEAM_DEFAULT_TOOL.to_owned(), "Steam default".to_owned())
    );
    assert_eq!(
        choices[1],
        ("GE-Proton8".to_owned(), "Saved (GE-Proton8)".to_owned())
    );
    assert_eq!(choices[2].0, "proton_9");
    assert_eq!(compatibility_choices(&tools, "").len(), 2);
}

#[test]
fn target_labels_include_the_executable_only_when_it_adds_information() {
    let library = sample_library();
    let candidate = library
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Celeste")
        .unwrap();
    assert_eq!(target_label(candidate), "Celeste — celeste.exe");
}

#[test]
fn manual_removal_requires_confirmation_and_a_context() {
    let mut state = state();
    let group = state.inspected_group().unwrap();
    let manual = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.manual)
        .unwrap()
        .id
        .clone();
    state.open_inspector(&manual);
    assert!(!state.inspector.confirm_remove_manual);

    state.request_remove_manual_selection();
    assert!(state.inspector.confirm_remove_manual);
    assert!(!state.inspector.removing_manual);

    state.keep_manual_selection();
    assert!(!state.inspector.confirm_remove_manual);

    state.request_remove_manual_selection();
    state.request_remove_manual_selection();
    assert!(!state.inspector.removing_manual);
    assert!(
        state
            .inspector
            .error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
    assert!(state.inspected_group().is_some());
    assert_ne!(group.target.id, manual);
}
