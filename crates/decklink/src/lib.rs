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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
            }),
            ("library-gamepad", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.gamepad
                    .set(true, Some("Steam Deck Controller".to_owned()));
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.settings.catalog.status = Some(catalog);
                s.settings.catalog.loading = false;
            }),
            ("library-no-results", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.library_loading = false;
                s.library_error = None;
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(Vec::new());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools.replace(app::sample_compatibility_tools());
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .value_mut()
                    .expect("scene selections")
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools.replace(app::sample_compatibility_tools());
                s.inspector.name_feedback_until = Some(999.0);
                s.inspector.name_feedback_id = 1;
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .value_mut()
                    .expect("scene selections")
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools.replace(app::sample_compatibility_tools());
                s.scan = None;
                s.scan_notice = None;
            }),
            ("skip-link", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.settings.catalog.status = Some(status);
                s.settings.catalog.loading = false;
            }),
            ("catalog-error", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.settings.catalog.status = Some(status);
                s.settings.catalog.loading = false;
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = true;
                s.scan = None;
                s.scan_notice = None;
            }),
            ("list", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                    s.seed_cover(&id, image.clone());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                    .value_mut()
                    .expect("scene selections")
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools.replace(app::sample_compatibility_tools());
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .value_mut()
                    .expect("scene selections")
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools.replace(app::sample_compatibility_tools());
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .value_mut()
                    .expect("scene selections")
                    .insert(candidate_id.clone(), artwork);
                s.import = app::sample_import_close(&candidate_id);
                if let Some(status) = s.import.status.clone() {
                    s.steam.replace(status);
                }
                s.scan = None;
                s.scan_notice = None;
            }),
            ("batch-import", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_live_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_live_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_live_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.batch = app::sample_batch_import_close();
                if let Some(status) = s.batch.status.clone() {
                    s.steam.replace(status);
                }
            }),
            ("bulk-artwork-running", |s: &mut AppState| {
                s.context = None;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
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
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.open_inspector(&candidate_id);
                s.inspector.tools.replace(app::sample_compatibility_tools());
                let artwork = app::sample_candidate_artwork(&candidate_id, "Celeste");
                s.artwork_ui
                    .selections
                    .value_mut()
                    .expect("scene selections")
                    .insert(candidate_id.clone(), artwork);
                s.artwork_ui.picker = Some(app::sample_artwork_picker(&candidate_id, "Celeste"));
                s.scan = None;
                s.scan_notice = None;
            }),
            ("settings", |s: &mut AppState| {
                s.context = None;
                s.screen = app::Screen::Settings;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.settings.steam.replace(app::sample_steam_overview());
                s.settings.catalog.status = Some(app::sample_catalog_status());
                s.settings.catalog.loading = false;
                s.settings.backups.replace(app::sample_import_backups());
                s.settings.artwork.source = crate::artwork::model::OfficialArtworkSource::Steam;
                s.settings.artwork.source_loading = false;
                s.settings.artwork.status = Some(crate::services::artwork::ArtworkKeyStatus {
                    configured: true,
                    storage: "keyring",
                });
                s.settings.artwork.status_loading = false;
                s.settings.artwork.editing = false;
            }),
            ("settings-backup-confirm", |s: &mut AppState| {
                s.context = None;
                s.screen = app::Screen::Settings;
                s.library = Some(app::sample_library());
                s.roots.replace(app::sample_roots());
                s.steam.replace(app::sample_steam_status());
                s.library_loading = false;
                s.view = Default::default();
                s.selection_mode = false;
                s.selected.clear();
                s.close_inspector();
                s.scan = None;
                s.scan_notice = None;
                s.settings.steam.replace(app::sample_steam_overview());
                s.settings.catalog.status = Some(app::sample_catalog_status());
                s.settings.catalog.loading = false;
                s.settings.backups.replace(app::sample_import_backups());
                s.settings.backups.confirm = Some("1796956800000-1-1".to_owned());
                s.settings.artwork.source = crate::artwork::model::OfficialArtworkSource::Steam;
                s.settings.artwork.source_loading = false;
                s.settings.artwork.status = Some(crate::services::artwork::ArtworkKeyStatus {
                    configured: true,
                    storage: "keyring",
                });
                s.settings.artwork.status_loading = false;
                s.settings.artwork.editing = false;
            }),
        ],
        setup: Some(|s: &mut AppState, waker| s.attach_waker(waker)),
        poll: Some(|s: &mut AppState, now, tx| s.poll(now, tx)),
        ..AppSpec::new("DeckLink", (1280.0, 800.0), AppState::default, app::view)
    };

    let app = App::new(spec)
        .titlebar(Titlebar::new(56.0).controls(false).own_frame(true))
        .on_popup_menu(|s: &mut AppState, request, _tx| {
            s.menu.request = Some(request);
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
            s.handle_escape(tx)
        });
    let handle = app.handle();
    crate::services::gamepad::spawn(handle.clone());
    app.on_ready(move |_| {
        let handle = handle.clone();
        handle.update(|state, _| state.begin_startup());
    })
    .run();
}
