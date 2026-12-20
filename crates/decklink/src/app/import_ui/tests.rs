use super::*;
use crate::steam::live::models::{LiveShortcut, SteamCapabilities, SteamIntegrationMode};
use crate::steam::offline_import::{OfflineImportPlan, PlannedShortcut, PlannedShortcutUpdate};

fn status(capabilities: SteamCapabilities) -> SteamLiveStatus {
    SteamLiveStatus {
        mode: SteamIntegrationMode::Live,
        steam_running: true,
        debugging_enabled: true,
        endpoint: Some("127.0.0.1:27040".to_owned()),
        target_title: Some("Player One".to_owned()),
        capabilities: Some(capabilities),
        warnings: Vec::new(),
        message: "Live Steam is available.".to_owned(),
    }
}

fn capabilities(add: bool, update: bool) -> SteamCapabilities {
    SteamCapabilities {
        list_shortcuts: true,
        add_shortcut: add,
        update_shortcut: update,
        ..SteamCapabilities::default()
    }
}

fn shortcut() -> LiveShortcut {
    LiveShortcut {
        app_id: 42,
        app_name: "Celeste".to_owned(),
        executable: "/games/celeste/celeste.exe".to_owned(),
        stored_executable: "\"/games/celeste/celeste.exe\"".to_owned(),
        start_dir: "/games/celeste".to_owned(),
        launch_options: String::new(),
        shortcut_path: "/steam/shortcuts.vdf".to_owned(),
    }
}

fn offline_plan(update: bool) -> OfflineImportPlan {
    OfflineImportPlan {
        target_path: "/steam/shortcuts.vdf".to_owned(),
        expected_fingerprint: "fingerprint".to_owned(),
        shortcuts: if update {
            Vec::new()
        } else {
            vec![PlannedShortcut {
                name: "Celeste".to_owned(),
                executable: "/games/celeste/celeste.exe".to_owned(),
                start_dir: "/games/celeste".to_owned(),
                launch_options: String::new(),
                stored_executable: "\"/games/celeste/celeste.exe\"".to_owned(),
                app_id: 100,
                candidate_id: "celeste".to_owned(),
            }]
        },
        updates: if update {
            vec![PlannedShortcutUpdate {
                order: "0".to_owned(),
                app_id: 100,
                expected_name: "Celeste".to_owned(),
                name: "Celeste".to_owned(),
                executable: "/games/celeste/celeste.exe".to_owned(),
                start_dir: "/games/celeste".to_owned(),
                launch_options: String::new(),
                stored_executable: "\"/games/celeste/celeste.exe\"".to_owned(),
                candidate_id: "celeste".to_owned(),
            }]
        } else {
            Vec::new()
        },
        skipped: Vec::new(),
        warnings: Vec::new(),
        config_path: String::new(),
        expected_config_fingerprint: String::new(),
        compatibility: Vec::new(),
    }
}

#[test]
fn live_duplicate_needs_update_capability_and_no_name_conflict() {
    let mut ui = ImportUi {
        open: true,
        mode: ImportMode::Live,
        status: Some(status(capabilities(true, true))),
        ..ImportUi::default()
    };
    assert!(ui.can_run());
    ui.duplicate = Some(shortcut());
    assert!(ui.can_run());
    ui.name_conflict = Some(shortcut());
    assert!(!ui.can_run());
    ui.name_conflict = None;
    ui.status = Some(status(capabilities(true, false)));
    assert!(!ui.can_run());
}

#[test]
fn new_live_shortcut_needs_add_capability() {
    let mut ui = ImportUi {
        open: true,
        mode: ImportMode::Live,
        status: Some(status(capabilities(false, true))),
        ..ImportUi::default()
    };
    assert!(!ui.can_run());
    ui.status = Some(status(capabilities(true, false)));
    assert!(ui.can_run());
}

#[test]
fn offline_plan_is_ready_for_add_or_update_only() {
    let mut ui = ImportUi {
        open: true,
        mode: ImportMode::Offline,
        ..ImportUi::default()
    };
    assert!(!ui.can_run());
    ui.plan = Some(offline_plan(false));
    assert!(ui.can_run());
    assert!(!ui.updates_existing());
    ui.plan = Some(offline_plan(true));
    assert!(ui.can_run());
    assert!(ui.updates_existing());
    ui.plan = Some(OfflineImportPlan {
        shortcuts: Vec::new(),
        updates: Vec::new(),
        ..offline_plan(false)
    });
    assert!(!ui.can_run());
}

#[test]
fn checking_and_running_states_block_the_primary_action() {
    let mut ui = ImportUi {
        open: true,
        mode: ImportMode::Offline,
        plan: Some(offline_plan(false)),
        ..ImportUi::default()
    };
    assert!(ui.can_run());
    ui.checking = true;
    assert!(!ui.can_run());
    ui.checking = false;
    ui.running = true;
    assert!(!ui.can_run());
}

#[test]
fn verified_import_marks_the_candidate_in_steam() {
    let library = crate::app::sample_library();
    let candidate_id = library
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Celeste")
        .unwrap()
        .id
        .clone();
    let mut state = AppState {
        library: Some(library),
        ..AppState::default()
    };
    state.import.candidate_id = Some(candidate_id.clone());
    state.mark_imported_candidate();
    let candidate = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.id == candidate_id)
        .unwrap();
    assert_eq!(candidate.status, CandidateStatus::InSteam);
}

fn running_status() -> SteamLiveStatus {
    SteamLiveStatus {
        mode: SteamIntegrationMode::RunningDisconnected,
        steam_running: true,
        debugging_enabled: false,
        endpoint: None,
        target_title: None,
        capabilities: None,
        warnings: Vec::new(),
        message: "Steam is running without live shortcut access.".to_owned(),
    }
}

fn unavailable_ui() -> ImportUi {
    ImportUi {
        open: true,
        mode: ImportMode::Unavailable,
        status: Some(running_status()),
        error: Some("Steam is running without live shortcut access.".to_owned()),
        ..ImportUi::default()
    }
}

#[test]
fn close_steam_is_offered_only_for_a_running_unavailable_client() {
    let mut ui = unavailable_ui();
    assert!(ui.can_close_steam());
    ui.checking = true;
    assert!(!ui.can_close_steam());
    ui.checking = false;
    ui.status = Some(crate::app::sample_steam_status());
    assert!(!ui.can_close_steam());
}

#[test]
fn starting_close_without_context_reports_an_error_without_waiting() {
    let mut state = crate::app::tests::TestApp::empty();
    state.import = unavailable_ui();
    state.start_import_close_steam();
    assert!(!state.import.closing);
    assert!(
        state
            .import
            .error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
}

#[test]
fn update_review_uses_update_wording() {
    let library = crate::app::sample_library();
    let candidate_id = library
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Celeste")
        .unwrap()
        .id
        .clone();
    let mut state = crate::app::tests::TestApp::library();
    state.library = Some(library);
    let mut import = crate::app::sample_import_review(&candidate_id);
    import.duplicate = Some(shortcut());
    state.import = import;
    let mut runtime = rune::Runtime::new(
        state,
        crate::app::view,
        (1280.0, 800.0),
        rune::Env {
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
    assert!(texts.iter().any(|text| text == "Review Steam update"));
    assert!(texts.iter().any(|text| text == "Update offline"));
    assert!(!texts.iter().any(|text| text == "Review Steam import"));
}

#[test]
fn reopen_without_context_reports_an_error_and_releases_the_lock() {
    let mut state = crate::app::tests::TestApp::empty();
    state.import = unavailable_ui();
    state.import.closed_steam = true;
    assert!(state.import.busy());
    state.reopen_import_steam_after_import();
    assert!(!state.import.busy());
    assert!(!state.import.reopening);
    assert!(
        state
            .import
            .reopen_error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
}

#[test]
fn a_closed_steam_lock_blocks_closing_but_allows_the_offline_run() {
    let mut ui = ImportUi {
        open: true,
        mode: ImportMode::Offline,
        plan: Some(offline_plan(false)),
        ..ImportUi::default()
    };
    ui.closed_steam = true;
    assert!(ui.busy());
    assert!(ui.can_run());
}

#[test]
fn close_steam_action_starts_without_an_inline_confirmation() {
    let library = crate::app::sample_library();
    let candidate_id = library
        .candidates
        .iter()
        .find(|candidate| candidate.title == "Celeste")
        .unwrap()
        .id
        .clone();
    let mut state = crate::app::tests::TestApp::library();
    state.library = Some(library);
    state.import = crate::app::sample_import_close(&candidate_id);
    let mut runtime = rune::Runtime::new(
        state,
        crate::app::view,
        (1280.0, 800.0),
        rune::Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    assert!(runtime.find("import-close-confirm").is_none());
    runtime.click("import-close-steam");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(
            s.import
                .error
                .as_deref()
                .is_some_and(|error| error.contains("app context"))
        );
    });
}
