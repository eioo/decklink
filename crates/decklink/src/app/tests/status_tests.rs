use crate::app::*;
use crate::services::discovery::scan::ScanJobState;

use super::support::*;

#[test]
fn status_rail_keeps_warnings_beside_notices_and_splits_scan_counts() {
    let mut state = sample_state();
    if let Some(library) = state.library.as_mut() {
        library.warnings = vec!["One installation needs review".to_owned()];
    }
    state.scan_notice = Some("Scan finished".to_owned());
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
    let text = |runtime: &Runtime<AppState>, key: &str| {
        runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some(key))
            .and_then(|element| element.text)
    };
    assert_eq!(
        text(&runtime, "library-status-message").as_deref(),
        Some("Scan finished")
    );
    assert_eq!(
        text(&runtime, "library-status-warning").as_deref(),
        Some("One installation needs review")
    );

    runtime.update(|s: &mut AppState, _| {
        s.scan = Some(ScanJobView {
            job_id: "scan-1".to_owned(),
            state: ScanJobState::Running,
            progress: crate::discovery::scanner::ScanProgress::default(),
            snapshot: None,
            error: None,
        });
        s.scan_notice = None;
    });
    runtime.frame(1.0);
    assert_eq!(
        text(&runtime, "library-status-message").as_deref(),
        Some("Scanning")
    );
    assert_eq!(
        text(&runtime, "library-status-progress").as_deref(),
        Some("Reading approved folders…")
    );

    runtime.update(|s: &mut AppState, _| {
        if let Some(scan) = s.scan.as_mut() {
            scan.progress = crate::discovery::scanner::ScanProgress {
                directories_visited: 2,
                files_inspected: 10,
                candidates_found: 3,
                ..Default::default()
            };
        }
    });
    runtime.frame(2.0);
    assert_eq!(
        text(&runtime, "library-status-progress").as_deref(),
        Some("2 folders · 10 files · 3 candidates")
    );
    assert_eq!(
        text(&runtime, "library-status-warning").as_deref(),
        Some("One installation needs review")
    );
}

#[test]
fn status_rail_keeps_catalog_amount_inside_a_960_window() {
    let mut state = sample_state();
    if let Some(library) = state.library.as_mut() {
        library.warnings = vec!["One installation needs review".to_owned()];
    }
    state.scan_notice = Some("Scan finished · 12 games found".to_owned());
    let mut catalog = sample_catalog_status();
    catalog.ready = false;
    catalog.refreshing = true;
    catalog.phase = "downloading";
    catalog.downloaded_bytes = 47_000_000;
    catalog.total_bytes = Some(112_000_000);
    state.settings.catalog.status = Some(catalog);
    state.settings.catalog.loading = false;
    let mut runtime = Runtime::new(
        state,
        view,
        (960.0, 600.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    let amount = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("library-catalog-amount"))
        .expect("catalog amount");
    assert!(amount.rect[2] > 0.0);
    assert!(amount.rect[0] + amount.rect[2] <= 960.0 + 0.5);
}

#[test]
fn scan_outcomes_set_cancellation_notices_and_failures() {
    let mut state = sample_state();
    let job = |state, error| ScanJobView {
        job_id: "scan-1".to_owned(),
        state,
        progress: crate::discovery::scanner::ScanProgress::default(),
        snapshot: None,
        error,
    };
    state.apply_scan_outcome(&job(ScanJobState::Cancelled, None));
    assert_eq!(state.scan_notice.as_deref(), Some("Scan cancelled."));
    assert!(state.scan_error.is_none());

    state.apply_scan_outcome(&job(
        ScanJobState::Failed,
        Some("Permission denied.".to_owned()),
    ));
    assert!(state.scan_notice.is_none());
    assert_eq!(state.scan_error.as_deref(), Some("Permission denied."));

    state.apply_scan_outcome(&job(ScanJobState::Completed, None));
    assert!(state.scan_notice.is_none());
    assert!(state.scan_error.is_none());
}

#[test]
fn library_error_banners_offer_retries_and_fit_960() {
    let mut state = sample_state();
    state.library_error = Some("The library could not be read.".to_owned());
    state.scan_error = Some("The scan could not finish.".to_owned());
    state
        .roots
        .set_error("The scan folders could not be read.".to_owned());
    let mut runtime = Runtime::new(
        state,
        view,
        (960.0, 600.0),
        Env {
            system_dark: true,
            scale: 1.0,
        },
    );
    runtime.frame(0.0);
    for key in [
        "library-error-banner",
        "library-error-retry",
        "scan-error-banner",
        "scan-error-retry",
        "roots-error-banner",
        "roots-error-retry",
    ] {
        let element = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"));
        assert!(
            element.rect[0] + element.rect[2] <= 960.0 + 0.5,
            "{key} overflows: {:?}",
            element.rect
        );
    }
}

#[test]
fn header_steam_closed_shows_no_secondary_availability_label() {
    let mut state = sample_state();
    let mut status = sample_steam_status();
    status.mode = crate::steam::live::models::SteamIntegrationMode::Offline;
    status.steam_running = false;
    status.capabilities = None;
    status.message = "Steam is not running.".to_owned();
    state.steam.replace(status);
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
    assert!(texts.iter().any(|text| text == "Steam is closed"));
    assert!(
        !texts.iter().any(|text| text == "Offline imports available"),
        "the header does not advertise offline imports"
    );
}

#[test]
fn steam_status_refresh_is_due_every_45_seconds_without_overlapping() {
    assert!(!steam_refresh_due(44.9, 0.0, false));
    assert!(steam_refresh_due(45.0, 0.0, false));
    assert!(!steam_refresh_due(90.0, 0.0, true));
    assert!(steam_refresh_due(120.0, 45.0, false));
}
