use super::*;
use crate::app::import_ui::ImportMode;
use crate::app::{AppState, sample_batch_import, sample_library, view};
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::steam::live::models::{
    LiveShortcut, LiveShortcutList, SteamIntegrationMode, SteamLiveStatus,
};

fn sample_state() -> AppState {
    crate::app::tests::TestApp::with_steam()
}

#[test]
fn browse_targets_are_the_visible_discovered_games() {
    let mut state = sample_state();
    assert_eq!(
        state.review_import_targets().len(),
        state.visible_selectable_ids().len()
    );
    state.selection_mode = true;
    state.selected.insert("hidden-in-steam".to_owned());
    let targets = state.review_import_targets();
    assert!(
        targets
            .iter()
            .all(|candidate| candidate.status == CandidateStatus::Discovered)
    );
}

#[test]
fn selection_targets_ignore_visible_filters_and_only_use_discovered_games() {
    let mut state = sample_state();
    let discovered: Vec<String> = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .filter(|candidate| candidate.status == CandidateStatus::Discovered)
        .take(2)
        .map(|candidate| candidate.id.clone())
        .collect();
    let in_steam = state
        .library
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .find(|candidate| candidate.status == CandidateStatus::InSteam)
        .unwrap()
        .id
        .clone();
    state.selection_mode = true;
    state.selected.extend(discovered.iter().cloned());
    state.selected.insert(in_steam);
    state.query = rune::TextEdit::new("no result");
    let targets = state.review_import_targets();
    assert_eq!(targets.len(), discovered.len());
    assert!(
        targets
            .iter()
            .all(|candidate| candidate.status == CandidateStatus::Discovered)
    );
}

#[test]
fn opening_without_context_reports_a_blocking_error() {
    let mut state = sample_state();
    state.open_batch_import_review();
    assert!(state.batch.open);
    assert!(!state.batch.rows.is_empty());
    assert!(!state.batch.checking);
    assert!(
        state
            .batch
            .error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
    assert!(!state.batch.can_run());
}

#[test]
fn sample_batch_can_run_and_counts_its_rows() {
    let batch = sample_batch_import();
    assert!(batch.open);
    assert_eq!(batch.rows.len(), 4);
    assert_eq!(batch.additions(), 2);
    assert_eq!(batch.updates(), 1);
    assert_eq!(batch.actionable_count(), 3);
    assert!(batch.can_run());
}

#[test]
fn conflicted_additions_keep_a_mixed_batch_from_reading_as_an_update() {
    use crate::app::sample_batch_import_close;

    let mut state = sample_state();
    state.batch = sample_batch_import_close();
    assert!(!state.batch.only_updates());
}

#[test]
fn update_only_batch_uses_update_wording() {
    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Offline;
    state.batch.status = Some(crate::app::sample_steam_status());
    state.batch.rows = batch_rows(1);
    state.batch.rows[0].state = BatchRowState::Update;
    assert!(state.batch.only_updates());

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
    let texts: Vec<String> = runtime
        .elements()
        .into_iter()
        .filter_map(|element| element.text)
        .collect();
    assert!(texts.iter().any(|text| text == "Review update"));
    assert!(texts.iter().any(|text| text == "Update 1 game offline"));
    assert!(!texts.iter().any(|text| text == "Ready to update"));
}

#[test]
fn unavailable_batch_shows_the_reason_once_above_the_rows() {
    let mut runtime = rune::Runtime::new(
        unavailable_state(),
        view,
        (1280.0, 800.0),
        rune::Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    let elements = runtime.elements();
    for key in ["batch-import-status", "batch-import-note"] {
        let element = elements
            .iter()
            .find(|element| element.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("{key} is rendered"));
        assert!(
            !element.path.contains("batch-import-body"),
            "{key} stays outside the scrolling list: {}",
            element.path
        );
    }
    let texts: Vec<String> = elements
        .into_iter()
        .filter_map(|element| element.text)
        .collect();
    let reason = "Steam is running without live shortcut access.";
    let shown = texts.iter().filter(|text| text.as_str() == reason).count();
    assert_eq!(
        shown, 1,
        "the batch-wide reason appears once, above the rows"
    );
    assert!(
        !texts.iter().any(|text| text == "Not ready"),
        "rows do not repeat a per-item status label"
    );
}

#[test]
fn header_review_import_opens_the_batch_dialog() {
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
    assert!(runtime.find("review-import").is_some());
    assert_eq!(
        runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("review-import"))
            .and_then(|element| element.label)
            .as_deref(),
        Some("Import all")
    );
    runtime.click("review-import");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| assert!(s.batch.open));
    assert!(runtime.find("batch-import-dialog").is_some());
}

#[test]
fn header_import_button_counts_selected_games() {
    let mut state = sample_state();
    state.selection_mode = true;
    let ids: Vec<String> = state.visible_selectable_ids().into_iter().take(2).collect();
    assert!(
        ids.len() >= 2,
        "sample library has at least two selectable games"
    );
    state.toggle_selection(&ids[0]);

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
    let label = |runtime: &rune::Runtime<AppState>| {
        runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("review-import"))
            .and_then(|element| element.label)
    };
    assert_eq!(label(&runtime).as_deref(), Some("Import 1 game"));

    runtime.update(|s: &mut AppState, _| s.toggle_selection(&ids[1]));
    runtime.frame(1.0);
    assert_eq!(label(&runtime).as_deref(), Some("Import 2 games"));

    runtime.update(|s: &mut AppState, _| s.clear_selection());
    runtime.frame(2.0);
    assert_eq!(label(&runtime).as_deref(), Some("Import all"));
}

#[test]
fn closing_the_batch_dialog_restores_header_focus() {
    let mut state = sample_state();
    state.batch = sample_batch_import();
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
    assert!(runtime.find("batch-import-dialog").is_some());
    runtime.click("batch-import-cancel");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| assert!(!s.batch.open));
    assert_eq!(runtime.presented_focus_key(), Some("review-import"));
}

fn live_status() -> SteamLiveStatus {
    SteamLiveStatus {
        mode: SteamIntegrationMode::Live,
        steam_running: true,
        debugging_enabled: true,
        endpoint: Some("127.0.0.1:27040".to_owned()),
        target_title: Some("Player One".to_owned()),
        capabilities: Some(crate::steam::live::models::SteamCapabilities {
            list_shortcuts: true,
            add_shortcut: true,
            update_shortcut: true,
            ..Default::default()
        }),
        warnings: Vec::new(),
        message: "Live Steam is available.".to_owned(),
    }
}

fn shortcut_for(candidate: &ScanCandidate, app_id: u32) -> LiveShortcut {
    LiveShortcut {
        app_id,
        app_name: candidate.title.clone(),
        executable: candidate.executable.clone(),
        stored_executable: format!("\"{}\"", candidate.executable),
        start_dir: candidate.working_directory.clone(),
        launch_options: String::new(),
        shortcut_path: "/steam/shortcuts.vdf".to_owned(),
    }
}

fn batch_rows(count: usize) -> Vec<BatchRow> {
    sample_library()
        .candidates
        .into_iter()
        .filter(|candidate| candidate.status == CandidateStatus::Discovered)
        .take(count)
        .map(BatchRow::ready)
        .collect()
}

#[test]
fn live_check_distinguishes_updates_name_conflicts_and_new_games() {
    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Live;
    state.batch.status = Some(live_status());
    state.batch.rows = batch_rows(3);
    let duplicate = shortcut_for(&state.batch.rows[1].candidate, 42);
    let conflict = LiveShortcut {
        app_name: state.batch.rows[2].candidate.title.clone(),
        app_id: 43,
        executable: "/other/game.exe".to_owned(),
        ..shortcut_for(&state.batch.rows[2].candidate, 43)
    };
    state.apply_live_shortcuts(&LiveShortcutList {
        endpoint: "127.0.0.1:27040".to_owned(),
        target_title: "Player One".to_owned(),
        shortcuts: vec![duplicate, conflict],
        warnings: Vec::new(),
    });
    assert_eq!(state.batch.rows[0].state, BatchRowState::Ready);
    assert_eq!(state.batch.rows[1].state, BatchRowState::Update);
    assert_eq!(state.batch.rows[1].duplicate.as_ref().unwrap().app_id, 42);
    assert_eq!(state.batch.rows[2].state, BatchRowState::Conflict);
    assert!(state.batch.rows[2].detail.contains("different shortcut"));
    assert_eq!(state.batch.actionable_count(), 2);
}

#[test]
fn offline_plan_marks_ready_updates_and_skip_reasons() {
    use crate::steam::offline_import::{
        OfflineImportPlan, PlannedShortcut, PlannedShortcutUpdate, SkipReason, SkippedShortcut,
    };

    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Offline;
    state.batch.rows = batch_rows(3);
    let added = state.batch.rows[0].candidate.clone();
    let updated = state.batch.rows[1].candidate.clone();
    let skipped = state.batch.rows[2].candidate.clone();
    state.apply_offline_plan(OfflineImportPlan {
        target_path: "/steam/shortcuts.vdf".to_owned(),
        expected_fingerprint: "fingerprint".to_owned(),
        shortcuts: vec![PlannedShortcut {
            name: added.title.clone(),
            executable: added.executable.clone(),
            start_dir: added.working_directory.clone(),
            launch_options: added.launch_options.clone(),
            stored_executable: format!("\"{}\"", added.executable),
            app_id: 100,
            candidate_id: added.id.clone(),
        }],
        updates: vec![PlannedShortcutUpdate {
            order: "1".to_owned(),
            app_id: 101,
            expected_name: updated.title.clone(),
            name: updated.title.clone(),
            executable: updated.executable.clone(),
            start_dir: updated.working_directory.clone(),
            launch_options: updated.launch_options.clone(),
            stored_executable: format!("\"{}\"", updated.executable),
            candidate_id: updated.id.clone(),
        }],
        skipped: vec![SkippedShortcut {
            name: skipped.title.clone(),
            executable: skipped.executable.clone(),
            reason: SkipReason::NameConflict,
        }],
        warnings: vec!["Offline warning".to_owned()],
        config_path: String::new(),
        expected_config_fingerprint: String::new(),
        compatibility: Vec::new(),
    });
    assert_eq!(state.batch.rows[0].state, BatchRowState::Ready);
    assert_eq!(state.batch.rows[1].state, BatchRowState::Update);
    assert_eq!(state.batch.rows[2].state, BatchRowState::Skipped);
    assert_eq!(
        state.batch.rows[2].label.as_deref(),
        Some("Name already in Steam")
    );
    assert!(
        state.batch.rows[2]
            .detail
            .contains("already uses this name")
    );
    assert_eq!(state.batch.plan_warnings, ["Offline warning"]);
    assert!(state.batch.can_run());
}

#[test]
fn missing_live_capabilities_marks_every_row_not_ready() {
    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Live;
    state.batch.status = Some(SteamLiveStatus {
        capabilities: Some(crate::steam::live::models::SteamCapabilities {
            list_shortcuts: true,
            add_shortcut: false,
            update_shortcut: false,
            ..Default::default()
        }),
        ..live_status()
    });
    state.batch.rows = batch_rows(2);
    state.apply_live_shortcuts(&LiveShortcutList {
        endpoint: "127.0.0.1:27040".to_owned(),
        target_title: "Player One".to_owned(),
        shortcuts: Vec::new(),
        warnings: Vec::new(),
    });
    assert!(
        state
            .batch
            .rows
            .iter()
            .all(|row| row.state == BatchRowState::Conflict)
    );
    assert!(!state.batch.can_run());
}

#[test]
fn in_batch_title_collisions_are_marked_before_writing() {
    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Live;
    state.batch.status = Some(live_status());
    state.batch.rows = batch_rows(2);
    state.batch.rows[1].candidate.title = state.batch.rows[0].candidate.title.clone();
    state.apply_live_shortcuts(&LiveShortcutList {
        endpoint: "127.0.0.1:27040".to_owned(),
        target_title: "Player One".to_owned(),
        shortcuts: Vec::new(),
        warnings: Vec::new(),
    });
    assert_eq!(state.batch.rows[0].state, BatchRowState::Ready);
    assert_eq!(state.batch.rows[1].state, BatchRowState::Conflict);
    assert_eq!(
        state.batch.rows[1].label.as_deref(),
        Some("Shortcut conflict")
    );
    assert_eq!(state.batch.actionable_count(), 1);
}

#[test]
fn a_live_result_updates_the_row_progress_and_import_state() {
    use super::worker::BatchItemResult;

    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Live;
    state.batch.rows = batch_rows(1);
    state.batch.total = 1;
    let candidate_id = state.batch.rows[0].candidate.id.clone();
    state.record_batch_item(BatchItemResult {
        candidate_id: candidate_id.clone(),
        updated: false,
        verified: true,
        warnings: vec!["Artwork did not download.".to_owned()],
        error: None,
    });
    assert_eq!(state.batch.rows[0].state, BatchRowState::Added);
    assert!(state.batch.rows[0].warned);
    assert_eq!(state.batch.finished, 1);
    assert_eq!(state.batch.run_warnings.len(), 1);
    assert!(state.batch.run_warnings[0].contains("Artwork did not download."));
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
    let mut status = live_status();
    status.mode = SteamIntegrationMode::RunningDisconnected;
    status.steam_running = true;
    status.debugging_enabled = false;
    status.capabilities = None;
    status.message = "Steam is running without live shortcut access.".to_owned();
    status
}

fn unavailable_state() -> AppState {
    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Unavailable;
    state.batch.status = Some(running_status());
    state.batch.rows = batch_rows(2);
    state.batch.error = Some("Steam is running without live shortcut access.".to_owned());
    state
}

#[test]
fn close_steam_is_offered_only_for_a_running_unavailable_client() {
    let mut state = unavailable_state();
    assert!(state.batch.can_close_steam());
    state.batch.checking = true;
    assert!(!state.batch.can_close_steam());
    state.batch.checking = false;
    state.batch.status = Some(crate::app::sample_steam_status());
    assert!(!state.batch.can_close_steam());
}

#[test]
fn starting_close_without_context_reports_an_error_without_waiting() {
    let mut state = unavailable_state();
    state.start_batch_close_steam();
    assert!(!state.batch.closing);
    assert!(
        state
            .batch
            .error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
}

#[test]
fn reopen_without_context_reports_an_error_and_releases_the_lock() {
    let mut state = unavailable_state();
    state.batch.closed_steam = true;
    assert!(state.batch.busy());
    state.reopen_steam_after_import();
    assert!(!state.batch.busy());
    assert!(!state.batch.reopening);
    assert!(
        state
            .batch
            .reopen_error
            .as_deref()
            .is_some_and(|error| error.contains("app context"))
    );
}

#[test]
fn close_steam_action_starts_without_an_inline_confirmation() {
    use crate::app::sample_batch_import_close;

    let mut state = sample_state();
    state.batch = sample_batch_import_close();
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
    assert!(runtime.find("batch-import-close-confirm").is_none());
    runtime.click("batch-import-close-steam");
    runtime.frame(1.0);
    runtime.update(|s: &mut AppState, _| {
        assert!(
            s.batch
                .error
                .as_deref()
                .is_some_and(|error| error.contains("app context"))
        );
    });
}

#[test]
fn a_closed_steam_lock_blocks_closing_but_allows_the_offline_run() {
    let mut state = sample_state();
    state.batch.open = true;
    state.batch.mode = ImportMode::Offline;
    state.batch.rows = batch_rows(1);
    state.batch.closed_steam = true;
    assert!(state.batch.busy());
    assert!(state.batch.can_run());
}

#[test]
fn running_scene_shows_progress_and_locks_the_dialog() {
    use crate::app::sample_batch_import_running;

    let mut state = sample_state();
    state.batch = sample_batch_import_running();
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
    assert!(runtime.find("batch-import-dialog").is_some());
    assert!(runtime.find("batch-import-progress").is_some());
    assert!(runtime.find("batch-import-run").is_none());
    runtime.update(|s: &mut AppState, _| {
        assert!(s.batch.running);
        assert_eq!(s.batch.finished, 2);
        assert_eq!(s.batch.total, 4);
    });
}

#[test]
fn result_scene_shows_failed_and_warning_outcomes() {
    use crate::app::sample_batch_import_results;

    let state = AppState {
        batch: sample_batch_import_results(),
        ..sample_state()
    };
    let outcome = state.batch.outcome.as_ref().unwrap();
    assert_eq!(outcome.added, 1);
    assert_eq!(outcome.updated, 1);
    assert_eq!(outcome.skipped, 1);
    assert_eq!(outcome.failed, 1);
    assert!(
        state
            .batch
            .rows
            .iter()
            .any(|row| row.state == BatchRowState::Failed)
    );
    assert!(state.batch.rows.iter().any(|row| row.warned));
}

#[test]
fn running_scene_commits_with_reduced_motion() {
    use crate::app::sample_batch_import_running;

    let mut state = sample_state();
    state.batch = sample_batch_import_running();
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
    assert!(runtime.find("batch-import-dialog").is_some());
    assert!(runtime.find("batch-import-progress").is_some());
}
