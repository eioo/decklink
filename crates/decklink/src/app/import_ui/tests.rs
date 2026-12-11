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
