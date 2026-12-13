pub mod app;
pub mod artwork;
pub mod catalog;
pub mod discovery;
pub mod services;
pub mod steam;
pub mod storage;
pub mod ui;

use app::AppState;
use rune::{App, AppSpec, Key, Titlebar, WindowOptions};

pub fn run() {
    rune::set_app_id("com.eioo.decklink");

    let spec = AppSpec {
        min_size: Some((960.0, 600.0)),
        families: (
            "system-ui, Noto Sans, Cantarell, Segoe UI, sans-serif",
            "ui-monospace, monospace",
        ),
        scenes: &[
            ("library", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
            }),
            ("library-warning", |s: &mut AppState| {
                s.context = None;
                let mut library = app::sample_library();
                library.warnings = vec![
                    "One installation needs review".to_owned(),
                    "A launch target is unavailable".to_owned(),
                ];
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = false;
                s.scan = None;
                s.scan_notice = Some("Scan finished · 12 games found".to_owned());
                let mut catalog = app::sample_catalog_status();
                catalog.ready = false;
                catalog.refreshing = true;
                catalog.phase = "downloading";
                catalog.downloaded_bytes = 47_000_000;
                catalog.total_bytes = Some(112_000_000);
                s.settings.catalog = Some(catalog);
                s.settings.catalog_loading = false;
            }),
            ("library-no-results", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.library_loading = false;
                s.library_error = None;
                s.roots = Some(app::sample_roots());
                s.roots_error = None;
                s.steam = Some(app::sample_steam_status());
                s.query = rune::TextEdit::new("no such game");
                s.scan = None;
                s.scan_notice = None;
                s.scan_error = None;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = false;
                s.skip_link_visible = false;
            }),
            ("library-selection-hidden", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                s.selected = library
                    .candidates
                    .iter()
                    .filter(|candidate| {
                        candidate.status == crate::discovery::candidate::CandidateStatus::InSteam
                    })
                    .take(1)
                    .map(|candidate| candidate.id.clone())
                    .collect();
                s.library = Some(library);
                s.library_loading = false;
                s.library_error = None;
                s.roots = Some(app::sample_roots());
                s.roots_error = None;
                s.steam = Some(app::sample_steam_status());
                s.scan = None;
                s.scan_notice = None;
                s.scan_error = None;
                s.view = Default::default();
                s.selection_mode = true;
                s.set_filter(crate::app::library_view::LibraryFilter::New);
                s.close_inspector();
                s.report.open = false;
                s.skip_link_visible = false;
            }),
            ("library-error", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.library_loading = false;
                s.library_error =
                    Some("The saved library could not be read: permission denied.".to_owned());
                s.roots = Some(app::sample_roots());
                s.roots_error = None;
                s.steam = Some(app::sample_steam_status());
                s.scan = None;
                s.scan_notice = None;
                s.scan_error = None;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = false;
                s.skip_link_visible = false;
            }),
            ("library-loading", |s: &mut AppState| {
                s.context = None;
                s.library = None;
                s.library_loading = true;
                s.library_error = None;
                s.roots = Some(app::sample_roots());
                s.roots_error = None;
                s.steam = Some(app::sample_steam_status());
                s.scan = None;
                s.scan_notice = None;
                s.scan_error = None;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = false;
                s.skip_link_visible = false;
            }),
            ("library-empty", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_empty_library());
                s.library_loading = false;
                s.library_error = None;
                s.roots = Some(Vec::new());
                s.roots_error = None;
                s.steam = Some(app::sample_steam_status());
                s.scan = None;
                s.scan_notice = None;
                s.scan_error = None;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = false;
                s.skip_link_visible = false;
            }),
            ("library-scanning", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.library_loading = false;
                s.library_error = None;
                s.roots = Some(app::sample_roots());
                s.roots_error = None;
                s.steam = Some(app::sample_steam_status());
                s.scan = Some(app::sample_scan_job());
                s.scan_notice = None;
                s.scan_error = None;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = false;
                s.skip_link_visible = false;
            }),
            ("library-scan-error", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.library_loading = false;
                s.library_error = None;
                s.roots = Some(app::sample_roots());
                s.roots_error = None;
                s.steam = Some(app::sample_steam_status());
                s.scan = None;
                s.scan_notice = None;
                s.scan_error =
                    Some("Scanning failed: permission denied for /home/player/Games.".to_owned());
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = false;
                s.skip_link_visible = false;
            }),
            ("report", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = true;
                s.report.evidence.clear();
                s.report.drafts.clear();
                if let Some(library) = &s.library {
                    s.report.sync(library);
                }
                s.scan = None;
                s.scan_notice = None;
            }),
            ("report-evidence", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.report.open = true;
                s.report.evidence.clear();
                s.report.drafts.clear();
                if let Some(library) = &s.library {
                    s.report.sync(library);
                }
                if let Some(installation) = s
                    .library
                    .as_ref()
                    .and_then(|library| library.installations.first())
                {
                    s.report.evidence.insert(installation.id.clone());
                }
                s.scan = None;
                s.scan_notice = None;
            }),
            ("inspector", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
                    .map(|candidate| candidate.id.clone())
                    .expect("inspector scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools = Some(app::sample_compatibility_tools());
                s.inspector.tools_loading = false;
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .insert(candidate_id.clone(), artwork);
                s.scan = None;
                s.scan_notice = None;
            }),
            ("name-feedback", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
                    .map(|candidate| candidate.id.clone())
                    .expect("name feedback scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools = Some(app::sample_compatibility_tools());
                s.inspector.tools_loading = false;
                s.inspector.name_feedback_until = Some(999.0);
                s.inspector.name_feedback_id = 1;
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .insert(candidate_id.clone(), artwork);
                s.scan = None;
                s.scan_notice = None;
            }),
            ("shortcut", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Hollow Knight")
                    .map(|candidate| candidate.id.clone())
                    .expect("shortcut scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools = Some(app::sample_compatibility_tools());
                s.inspector.tools_loading = false;
                s.scan = None;
                s.scan_notice = None;
            }),
            ("skip-link", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.skip_link_visible = true;
            }),
            ("catalog", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.scan = None;
                s.scan_notice = None;
                let mut status = app::sample_catalog_status();
                status.ready = false;
                status.refreshing = true;
                status.phase = "downloading";
                status.downloaded_bytes = 47_000_000;
                status.total_bytes = Some(112_000_000);
                s.settings.catalog = Some(status);
                s.settings.catalog_loading = false;
            }),
            ("catalog-error", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.scan = None;
                s.scan_notice = None;
                let mut status = app::sample_catalog_status();
                status.ready = false;
                status.refreshing = false;
                status.phase = "error";
                status.last_error =
                    Some("The catalog manifest could not be downloaded.".to_owned());
                s.settings.catalog = Some(status);
                s.settings.catalog_loading = false;
            }),
            ("selection", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                s.selected = library
                    .candidates
                    .iter()
                    .filter(|candidate| {
                        candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
                    })
                    .take(2)
                    .map(|candidate| candidate.id.clone())
                    .collect();
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = true;
                s.scan = None;
                s.scan_notice = None;
            }),
            ("list", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.view.view = app::library_view::LibraryView::List;
                s.selection_mode = false;
                s.selected.clear();
                s.scan = None;
                s.scan_notice = None;
            }),
            ("artwork", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let ids: Vec<String> = library
                    .candidates
                    .iter()
                    .take(5)
                    .map(|candidate| candidate.id.clone())
                    .collect();
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.scan = None;
                s.scan_notice = None;
                let cache = rune::ImageCache::new(std::sync::Arc::new(|| {}));
                let image =
                    cache.load(&include_bytes!("../../../assets/symbols/orbit-original.svg")[..]);
                for id in ids {
                    s.artwork.insert(id, image.clone());
                }
            }),
            ("match", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
                    .map(|candidate| candidate.id.clone())
                    .expect("match scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.artwork_ui.match_dialog = Some(app::artwork_ui::SteamMatchDialog {
                    query: rune::TextEdit::new("Celeste"),
                    candidates: app::sample_steam_matches(),
                    update_name: true,
                    error: None,
                });
                s.scan = None;
                s.scan_notice = None;
            }),
            ("saved-artwork", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
                    .map(|candidate| candidate.id.clone())
                    .expect("saved artwork scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                let cache = rune::ImageCache::new(std::sync::Arc::new(|| {}));
                let image =
                    cache.load(&include_bytes!("../../../assets/symbols/orbit-original.svg")[..]);
                for choice in &artwork.choices {
                    s.artwork_ui
                        .images
                        .insert(choice.asset.url.clone(), image.clone());
                }
                s.artwork_ui
                    .selections
                    .insert(candidate_id.clone(), artwork);
                s.artwork_ui.saved_dialog_open = true;
                s.scan = None;
                s.scan_notice = None;
            }),
            ("import", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
                    .map(|candidate| candidate.id.clone())
                    .expect("import scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools = Some(app::sample_compatibility_tools());
                s.inspector.tools_loading = false;
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .insert(candidate_id.clone(), artwork);
                s.import = app::sample_import_review(&candidate_id);
                s.scan = None;
                s.scan_notice = None;
            }),
            ("import-close", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
                    .map(|candidate| candidate.id.clone())
                    .expect("import close scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools = Some(app::sample_compatibility_tools());
                s.inspector.tools_loading = false;
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .insert(candidate_id.clone(), artwork);
                s.import = app::sample_import_close(&candidate_id);
                s.steam = s.import.status.clone();
                s.scan = None;
                s.scan_notice = None;
            }),
            ("batch-import", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.batch = app::sample_batch_import();
            }),
            ("batch-import-live", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_live_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.batch = app::sample_batch_import_live();
            }),
            ("batch-import-running", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_live_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.batch = app::sample_batch_import_running();
            }),
            ("batch-import-results", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_live_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.batch = app::sample_batch_import_results();
            }),
            ("batch-import-close", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.batch = app::sample_batch_import_close();
                s.steam = s.batch.status.clone();
            }),
            ("bulk-artwork-running", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.bulk_artwork = app::sample_bulk_artwork_running();
            }),
            ("bulk-artwork", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.bulk_artwork = app::sample_bulk_artwork();
            }),
            ("bulk-artwork-results", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.bulk_artwork = app::sample_bulk_artwork_results();
            }),
            ("artwork-picker", |s: &mut AppState| {
                s.context = None;
                let library = app::sample_library();
                let candidate_id = library
                    .candidates
                    .iter()
                    .find(|candidate| candidate.title == "Celeste" && candidate.recommended)
                    .map(|candidate| candidate.id.clone())
                    .expect("artwork picker scene candidate");
                s.library = Some(library);
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools = Some(app::sample_compatibility_tools());
                s.inspector.tools_loading = false;
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .insert(candidate_id.clone(), artwork);
                s.artwork_ui.picker = Some(app::sample_artwork_picker(&candidate_id, "Celeste"));
                s.scan = None;
                s.scan_notice = None;
            }),
            ("settings", |s: &mut AppState| {
                s.context = None;
                s.screen = app::Screen::Settings;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.settings.steam = Some(app::sample_steam_overview());
                s.settings.steam_loading = false;
                s.settings.catalog = Some(app::sample_catalog_status());
                s.settings.catalog_loading = false;
                s.settings.backups = Some(app::sample_import_backups());
                s.settings.backups_loading = false;
                s.settings.artwork_source = crate::artwork::model::OfficialArtworkSource::Steam;
                s.settings.artwork_source_loading = false;
                s.settings.artwork_status = Some(crate::services::artwork::ArtworkKeyStatus {
                    configured: true,
                    storage: "keyring",
                });
                s.settings.artwork_status_loading = false;
                s.settings.artwork_editing = false;
            }),
            ("settings-backup-confirm", |s: &mut AppState| {
                s.context = None;
                s.screen = app::Screen::Settings;
                s.library = Some(app::sample_library());
                s.roots = Some(app::sample_roots());
                s.steam = Some(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.settings.steam = Some(app::sample_steam_overview());
                s.settings.steam_loading = false;
                s.settings.catalog = Some(app::sample_catalog_status());
                s.settings.catalog_loading = false;
                s.settings.backups = Some(app::sample_import_backups());
                s.settings.backups_loading = false;
                s.settings.backup_confirm = Some("1796956800000-1-1".to_owned());
                s.settings.artwork_source = crate::artwork::model::OfficialArtworkSource::Steam;
                s.settings.artwork_source_loading = false;
                s.settings.artwork_status = Some(crate::services::artwork::ArtworkKeyStatus {
                    configured: true,
                    storage: "keyring",
                });
                s.settings.artwork_status_loading = false;
                s.settings.artwork_editing = false;
            }),
        ],
        setup: Some(|s: &mut AppState, waker| s.attach_waker(waker)),
        poll: Some(|s: &mut AppState, now, tx| s.poll(now, tx)),
        ..AppSpec::new("DeckLink", (1280.0, 800.0), AppState::default, app::view)
    };

    let app = App::new(spec)
        .titlebar(Titlebar::new(56.0).controls(false).own_frame(true))
        .on_popup_menu(|s: &mut AppState, request, _tx| {
            s.popup_menu = Some(request);
        })
        .window_options(
            WindowOptions::default()
                .transparent(true)
                .resizable(true)
                .min_size((960.0, 600.0)),
        )
        .on_focus(|s: &mut AppState, focused, _tx| {
            if focused {
                s.refresh_steam_live();
            }
        })
        .on_key_capture(|s: &mut AppState, event, tx| {
            if event.key != Key::Escape {
                return false;
            }
            if s.popup_menu.is_some() {
                s.popup_menu = None;
                tx.resolve_popup_menu(None);
                true
            } else if s.bulk_artwork.open {
                s.close_bulk_artwork(tx);
                true
            } else if s.batch.open {
                s.close_batch_import(tx);
                true
            } else if s.import.open {
                s.close_import_review(tx);
                true
            } else if s.artwork_ui.picker.is_some() {
                s.close_artwork_picker(tx);
                true
            } else if s.artwork_ui.match_dialog.is_some() {
                s.close_steam_match_dialog(tx);
                true
            } else if s.artwork_ui.saved_dialog_open {
                s.close_saved_artwork(tx);
                true
            } else if s.inspector.is_open() {
                s.request_close_inspector();
                true
            } else if s.report.open {
                s.close_report(tx);
                true
            } else if s.selection_mode {
                s.toggle_selection_mode(tx);
                true
            } else {
                false
            }
        });
    let handle = app.handle();
    app.on_ready(move |_| {
        let handle = handle.clone();
        handle.update(|state, _| state.begin_startup());
    })
    .run();
}
