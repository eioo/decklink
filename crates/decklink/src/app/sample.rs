//! Deterministic states for headless snapshots and UI tests.

use crate::catalog::CatalogStatus;
use crate::services::discovery::library::LibrarySnapshot;
use crate::steam::live::models::SteamLiveStatus;
use crate::steam::targets::{
    SteamAccount, SteamFlavor, SteamInstallation, SteamOverview, SteamTargetSelection,
};
use crate::storage::scan_roots::ScanRoot;

pub fn sample_roots() -> Vec<ScanRoot> {
    ["/home/player/Games", "/home/player/Library"]
        .into_iter()
        .map(|path| ScanRoot {
            id: path.to_owned(),
            path: path.to_owned(),
        })
        .collect()
}

pub fn sample_library() -> LibrarySnapshot {
    use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::metadata::ExecutableMetadata;
    use crate::discovery::model::{Confidence, Engine, ExecutableRole};
    use crate::services::discovery::library::{LibrarySnapshot, LibraryTarget};

    const TITLES: [(&str, CandidateStatus, Engine); 12] = [
        ("Velvet Comet", CandidateStatus::InSteam, Engine::Unity),
        ("Aster", CandidateStatus::Discovered, Engine::Native),
        ("Lanternfall", CandidateStatus::InSteam, Engine::Unity),
        (
            "Juniper Harbor",
            CandidateStatus::Discovered,
            Engine::Unreal,
        ),
        ("Orbital Orchard", CandidateStatus::Conflict, Engine::Unity),
        ("Signal Atelier", CandidateStatus::Discovered, Engine::Unity),
        ("Moss.Circuit", CandidateStatus::Discovered, Engine::Native),
        ("Copper Armada", CandidateStatus::InSteam, Engine::Unity),
        ("Quartz Relay", CandidateStatus::Discovered, Engine::Unreal),
        ("Ünïcode Quest", CandidateStatus::Unavailable, Engine::Unity),
        ("Drift Lantern", CandidateStatus::Discovered, Engine::Unity),
        ("Cinder Atlas", CandidateStatus::Discovered, Engine::Unity),
    ];

    let mut candidates: Vec<ScanCandidate> = TITLES
        .into_iter()
        .enumerate()
        .map(|(index, (title, status, engine))| {
            let slug = title.to_lowercase().replace(' ', "-");
            let root = if index % 2 == 0 {
                "/home/player/Games"
            } else {
                "/home/player/Library"
            };
            ScanCandidate {
                id: format!("{root}/{slug}/{slug}.exe"),
                root_id: root.to_owned(),
                installation_id: format!("{root}/{slug}"),
                installation_root: format!("{root}/{slug}"),
                title: title.to_owned(),
                executable: format!("{root}/{slug}/{slug}.exe"),
                working_directory: format!("{root}/{slug}"),
                relative_path: format!("{slug}/{slug}.exe"),
                kind: ExecutableKind::WindowsPe,
                role: ExecutableRole::GameBinary,
                engine,
                recommended: index != 9,
                auxiliary: false,
                ignored: false,
                root_confidence: Confidence::High,
                selection_confidence: Confidence::High,
                identity_confidence: if index == 4 {
                    Confidence::Low
                } else {
                    Confidence::Medium
                },
                launch_confidence: Confidence::Medium,
                evidence: Vec::new(),
                metadata: ExecutableMetadata::default(),
                reasons: Vec::new(),
                status,
                launch_options: String::new(),
                compatibility_tool: None,
                manual: title == "Cinder Atlas",
            }
        })
        .collect();

    let aster = candidates
        .iter()
        .find(|candidate| candidate.title == "Aster")
        .cloned()
        .expect("sample Aster target");
    let mut alternate = aster.clone();
    alternate.id = format!("{}/aster-gl.exe", aster.installation_id);
    alternate.executable = alternate.id.clone();
    alternate.relative_path = "aster/aster-gl.exe".to_owned();
    alternate.title = "Aster (OpenGL)".to_owned();
    alternate.recommended = false;
    alternate.selection_confidence = Confidence::Low;
    candidates.push(alternate.clone());

    let installations = vec![crate::discovery::model::Installation {
        id: aster.installation_id.clone(),
        root_id: aster.root_id.clone(),
        root: aster.installation_root.clone(),
        title: "Aster".to_owned(),
        engine: aster.engine,
        root_confidence: aster.root_confidence,
        identity_confidence: aster.identity_confidence,
        identity: Default::default(),
        launch_confidence: aster.launch_confidence,
        recommended_target: Some(aster.id.clone()),
        targets: vec![aster.id.clone(), alternate.id.clone()],
        evidence: vec!["Sample installation with two launch targets".to_owned()],
        provisional: false,
    }];

    LibrarySnapshot {
        target: LibraryTarget {
            installation_id: "local".to_owned(),
            account_id: "local".to_owned(),
            label: "Local folders".to_owned(),
            confirmed: false,
        },
        candidates,
        installations,
        shortcuts: Vec::new(),
        shortcut_matches: vec![
            crate::discovery::duplicates::ShortcutMatch {
                candidate_id: "/home/player/Games/velvet-comet/velvet-comet.exe".to_owned(),
                kind: crate::discovery::duplicates::ShortcutMatchKind::Executable,
                app_id: 2_900_000_001,
                app_name: "Velvet Comet".to_owned(),
                executable: "/home/player/Games/velvet-comet/velvet-comet.exe".to_owned(),
                start_dir: "/home/player/Games/velvet-comet".to_owned(),
                launch_options: String::new(),
                compatibility_tool: None,
                needs_sync: false,
            },
            crate::discovery::duplicates::ShortcutMatch {
                candidate_id: "/home/player/Library/copper-armada/copper-armada.exe".to_owned(),
                kind: crate::discovery::duplicates::ShortcutMatchKind::Executable,
                app_id: 2_900_000_002,
                app_name: "Copper Armada".to_owned(),
                executable: "/home/player/Library/copper-armada/copper-armada.exe".to_owned(),
                start_dir: "/home/player/Library/copper-armada".to_owned(),
                launch_options: "--legacy".to_owned(),
                compatibility_tool: None,
                needs_sync: true,
            },
        ],
        scanned_at: Some("Today".to_owned()),
        warnings: Vec::new(),
    }
}

pub fn sample_compatibility_tools() -> Vec<crate::steam::compatibility::CompatibilityTool> {
    vec![
        crate::steam::compatibility::CompatibilityTool {
            id: "proton_experimental".to_owned(),
            label: "Proton - Experimental".to_owned(),
        },
        crate::steam::compatibility::CompatibilityTool {
            id: "proton_9".to_owned(),
            label: "Proton 9.0".to_owned(),
        },
    ]
}

pub fn sample_steam_status() -> SteamLiveStatus {
    use crate::steam::live::models::{SteamIntegrationMode, SteamLiveStatus};

    SteamLiveStatus {
        mode: SteamIntegrationMode::Offline,
        steam_running: false,
        debugging_enabled: false,
        endpoint: None,
        target_title: None,
        capabilities: None,
        warnings: Vec::new(),
        message: "Steam is closed. Offline imports are available.".to_owned(),
    }
}

pub fn sample_steam_live_status() -> SteamLiveStatus {
    use crate::steam::live::models::{SteamCapabilities, SteamIntegrationMode, SteamLiveStatus};

    SteamLiveStatus {
        mode: SteamIntegrationMode::Live,
        steam_running: true,
        debugging_enabled: true,
        endpoint: Some("127.0.0.1:27040".to_owned()),
        target_title: Some("Player One".to_owned()),
        capabilities: Some(SteamCapabilities {
            list_shortcuts: true,
            add_shortcut: true,
            update_shortcut: true,
            remove_shortcut: true,
            list_compatibility_tools: true,
            read_compatibility_settings: true,
            set_compatibility_tool: true,
            reset_compatibility_tool: true,
            set_artwork: true,
            remove_artwork: true,
        }),
        warnings: Vec::new(),
        message: "Live Steam is available.".to_owned(),
    }
}

pub fn sample_steam_overview() -> SteamOverview {
    SteamOverview {
        installations: vec![SteamInstallation {
            id: "/home/player/.steam/steam".to_owned(),
            path: "/home/player/.steam/steam".to_owned(),
            flavor: SteamFlavor::Native,
            accounts: vec![
                SteamAccount {
                    id: "123456789".to_owned(),
                    label: "Player One".to_owned(),
                    shortcut_count: Some(12),
                    read_error: None,
                },
                SteamAccount {
                    id: "987654321".to_owned(),
                    label: "Player Two".to_owned(),
                    shortcut_count: Some(3),
                    read_error: None,
                },
            ],
        }],
        selected: Some(SteamTargetSelection {
            installation_id: "/home/player/.steam/steam".to_owned(),
            account_id: "123456789".to_owned(),
            label: "Player One".to_owned(),
        }),
        warnings: Vec::new(),
    }
}

pub fn sample_catalog_status() -> CatalogStatus {
    CatalogStatus {
        ready: true,
        count: 117_213,
        hash: None,
        checked_at: Some("2026-12-11T09:30:00Z".to_owned()),
        refreshing: false,
        phase: "ready",
        downloaded_bytes: 0,
        total_bytes: None,
        last_error: None,
    }
}

pub fn sample_candidate_artwork(
    candidate_id: &str,
    title: &str,
) -> crate::artwork::model::CandidateArtwork {
    use crate::artwork::model::{
        ArtworkAsset, ArtworkCategory, ArtworkChoice, ArtworkGame, ArtworkProvider,
    };

    let asset = |id, category, width, height, slug| ArtworkChoice {
        category,
        asset: ArtworkAsset {
            id,
            score: 12,
            style: "alternate".to_owned(),
            width,
            height,
            mime: "image/png".to_owned(),
            url: format!("https://cdn2.steamgriddb.com/{slug}.png"),
            thumb_url: format!("https://cdn2.steamgriddb.com/{slug}-thumb.png"),
            author: Some("DeckLink sample".to_owned()),
        },
    };
    crate::artwork::model::CandidateArtwork {
        candidate_id: candidate_id.to_owned(),
        provider: ArtworkProvider::SteamGridDb,
        game: ArtworkGame {
            id: 1234,
            name: title.to_owned(),
            release_date: None,
            types: vec!["steam".to_owned()],
            verified: true,
        },
        choices: vec![
            asset(1, ArtworkCategory::Portrait, 600, 900, "portrait"),
            asset(2, ArtworkCategory::Hero, 1920, 620, "hero"),
            asset(3, ArtworkCategory::Logo, 800, 310, "logo"),
        ],
    }
}

pub fn sample_steam_matches() -> Vec<crate::catalog::matcher::SteamCandidate> {
    vec![
        crate::catalog::matcher::SteamCandidate {
            app_id: 2_900_000_101,
            name: "Aster".to_owned(),
            score: 1.0,
            reason: "Exact title match".to_owned(),
        },
        crate::catalog::matcher::SteamCandidate {
            app_id: 2_900_000_102,
            name: "Aster Classic".to_owned(),
            score: 0.74,
            reason: "Title starts with the query".to_owned(),
        },
        crate::catalog::matcher::SteamCandidate {
            app_id: 2_900_000_103,
            name: "Aster Soundtrack".to_owned(),
            score: 0.51,
            reason: "Related title".to_owned(),
        },
    ]
}

pub fn sample_artwork_games() -> Vec<crate::artwork::model::ArtworkGame> {
    use crate::artwork::model::ArtworkGame;

    vec![
        ArtworkGame {
            id: 1234,
            name: "Aster".to_owned(),
            release_date: Some(1_517_000_000),
            types: vec!["steam".to_owned()],
            verified: true,
        },
        ArtworkGame {
            id: 5678,
            name: "Aster Classic".to_owned(),
            release_date: Some(1_399_000_000),
            types: vec!["steam".to_owned()],
            verified: false,
        },
        ArtworkGame {
            id: 9012,
            name: "Aster Soundtrack".to_owned(),
            release_date: Some(1_517_000_000),
            types: vec!["steam".to_owned()],
            verified: false,
        },
    ]
}

pub fn sample_artwork_assets(
    category: crate::artwork::model::ArtworkCategory,
) -> Vec<crate::artwork::model::ArtworkAsset> {
    use crate::artwork::model::{ArtworkAsset, ArtworkCategory};

    let (width, height, base, slug) = match category {
        ArtworkCategory::Portrait => (600, 900, 100, "portrait"),
        ArtworkCategory::Landscape => (920, 430, 200, "landscape"),
        ArtworkCategory::Hero => (1920, 620, 300, "hero"),
        ArtworkCategory::Logo => (800, 310, 400, "logo"),
        ArtworkCategory::Icon => (256, 256, 500, "icon"),
    };
    const STYLES: [&str; 6] = [
        "official",
        "alternate",
        "white",
        "blurred",
        "no_logo",
        "material",
    ];
    (0..6)
        .map(|index| ArtworkAsset {
            id: base + index,
            score: 30 - index as i64,
            style: STYLES[index as usize].to_owned(),
            width,
            height,
            mime: "image/png".to_owned(),
            url: format!("https://cdn2.steamgriddb.com/decklink-sample-{slug}-{index}.png"),
            thumb_url: format!(
                "https://cdn2.steamgriddb.com/decklink-sample-{slug}-{index}-thumb.png"
            ),
            author: (index % 2 == 0).then(|| "DeckLink sample".to_owned()),
        })
        .collect()
}

pub fn sample_artwork_picker(
    candidate_id: &str,
    title: &str,
) -> crate::app::artwork_ui::ArtworkPicker {
    use std::collections::HashMap;

    use crate::artwork::model::ArtworkCategory;
    use crate::services::artwork::ArtworkKeyStatus;

    let games = sample_artwork_games();
    let game = games[0].clone();
    let cache = rune::ImageCache::new(std::sync::Arc::new(|| {}));
    let image = cache.load(&include_bytes!("../../../../assets/symbols/orbit-original.svg")[..]);
    let mut assets = HashMap::new();
    let mut images = HashMap::new();
    for category in ArtworkCategory::ALL {
        let values = sample_artwork_assets(category);
        for asset in &values {
            images.insert(asset.thumb_url.clone(), image.clone());
        }
        assets.insert(category, values);
    }
    let mut choices = HashMap::new();
    choices.insert(
        ArtworkCategory::Portrait,
        assets[&ArtworkCategory::Portrait][0].clone(),
    );
    choices.insert(
        ArtworkCategory::Hero,
        assets[&ArtworkCategory::Hero][1].clone(),
    );
    crate::app::artwork_ui::ArtworkPicker {
        candidate_id: candidate_id.to_owned(),
        title: title.to_owned(),
        query: rune::TextEdit::new("Aster"),
        query_dirty: false,
        auto_search: false,
        search_due: None,
        search_generation: 1,
        games,
        games_loading: false,
        games_error: None,
        game: Some(game),
        category: ArtworkCategory::Portrait,
        assets,
        choices,
        category_loading: None,
        category_errors: HashMap::new(),
        images,
        images_loading: false,
        key_status: Some(ArtworkKeyStatus {
            configured: true,
            storage: "keyring",
        }),
        key_loading: false,
        key_error: None,
        saving: false,
        save_error: None,
        has_existing: true,
    }
}

pub fn sample_import_review(candidate_id: &str) -> crate::app::import_ui::ImportUi {
    use crate::app::import_ui::{ImportMode, ImportUi};
    use crate::steam::offline_import::{OfflineImportPlan, PlannedShortcut};

    let library = sample_library();
    let candidate = library
        .candidates
        .iter()
        .find(|candidate| candidate.id == candidate_id)
        .expect("sample import candidate");
    let mut import = ImportUi::default();
    import.open = true;
    import.candidate_id = Some(candidate_id.to_owned());
    import.mode = ImportMode::Offline;
    import.status = Some(sample_steam_status());
    import.plan_warnings =
        vec!["Steam is closed, so DeckLink will write and verify Steam files offline.".to_owned()];
    import.plan = Some(OfflineImportPlan {
        target_path: "/home/player/.steam/steam/userdata/123456789/config/shortcuts.vdf".to_owned(),
        expected_fingerprint: "sample-fingerprint".to_owned(),
        shortcuts: vec![PlannedShortcut {
            name: candidate.title.clone(),
            executable: candidate.executable.clone(),
            start_dir: candidate.working_directory.clone(),
            launch_options: candidate.launch_options.clone(),
            stored_executable: format!("\"{}\"", candidate.executable),
            app_id: 3_012_004_200,
            candidate_id: candidate.id.clone(),
        }],
        updates: Vec::new(),
        skipped: Vec::new(),
        warnings: Vec::new(),
        config_path: String::new(),
        expected_config_fingerprint: String::new(),
        compatibility: Vec::new(),
    });
    import
}

pub fn sample_import_close(candidate_id: &str) -> crate::app::import_ui::ImportUi {
    use crate::app::import_ui::ImportMode;
    use crate::steam::live::models::SteamIntegrationMode;

    let mut status = sample_steam_status();
    status.mode = SteamIntegrationMode::RunningDisconnected;
    status.steam_running = true;
    status.debugging_enabled = false;
    status.message = "Steam is running, but live shortcut writes are unavailable.".to_owned();
    let mut import = sample_import_review(candidate_id);
    import.mode = ImportMode::Unavailable;
    import.status = Some(status);
    import.plan = None;
    import.plan_warnings.clear();
    import.error = Some(
        "Steam is running, but live shortcut writes are unavailable. Close Steam to make offline changes."
            .to_owned(),
    );
    import
}

pub fn sample_batch_import() -> crate::app::import_batch::BatchImportState {
    use crate::app::import_batch::{BatchImportState, BatchRow, BatchRowState};
    use crate::app::import_ui::ImportMode;
    use crate::steam::live::models::LiveShortcut;

    let library = sample_library();
    let targets: Vec<_> = library
        .candidates
        .iter()
        .filter(|candidate| {
            candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
        })
        .take(4)
        .cloned()
        .collect();
    let mut batch = BatchImportState::default();
    batch.open = true;
    batch.mode = ImportMode::Offline;
    batch.status = Some(sample_steam_status());
    batch.rows = targets
        .into_iter()
        .map(|candidate| BatchRow {
            candidate,
            state: BatchRowState::Ready,
            label: None,
            detail: String::new(),
            warned: false,
            duplicate: None,
        })
        .collect();
    batch.plan_warnings =
        vec!["Steam is closed, so DeckLink will write and verify Steam files offline.".to_owned()];
    if let Some(row) = batch.rows.get_mut(1) {
        row.state = BatchRowState::Update;
        row.duplicate = Some(LiveShortcut {
            app_id: 2_900_000_003,
            app_name: row.candidate.title.clone(),
            executable: row.candidate.executable.clone(),
            stored_executable: format!("\"{}\"", row.candidate.executable),
            start_dir: row.candidate.working_directory.clone(),
            launch_options: String::new(),
            shortcut_path: "/home/player/.steam/steam/userdata/123456789/config/shortcuts.vdf"
                .to_owned(),
        });
    }
    if let Some(row) = batch.rows.get_mut(2) {
        row.state = BatchRowState::Skipped;
        row.label = Some("Already in Steam".to_owned());
        row.detail =
            "An existing shortcut with the same executable is queued for update.".to_owned();
    }
    batch
}

pub fn sample_batch_import_live() -> crate::app::import_batch::BatchImportState {
    use crate::app::import_ui::ImportMode;

    let mut batch = sample_batch_import();
    batch.mode = ImportMode::Live;
    batch.status = Some(sample_steam_live_status());
    batch.plan = None;
    batch.plan_warnings.clear();
    batch
}

pub fn sample_batch_import_running() -> crate::app::import_batch::BatchImportState {
    use crate::app::import_batch::BatchRowState;
    use crate::app::import_ui::ImportMode;

    let mut batch = sample_batch_import();
    batch.mode = ImportMode::Live;
    batch.status = Some(sample_steam_live_status());
    batch.plan = None;
    batch.plan_warnings.clear();
    batch.running = true;
    batch.total = batch.rows.len();
    batch.finished = 2;
    if let Some(row) = batch.rows.get_mut(0) {
        row.state = BatchRowState::Added;
        row.label = None;
        row.detail.clear();
    }
    if let Some(row) = batch.rows.get_mut(1) {
        row.state = BatchRowState::Updated;
        row.label = None;
        row.detail.clear();
    }
    if let Some(row) = batch.rows.get_mut(2) {
        row.state = BatchRowState::Ready;
        row.label = None;
        row.detail.clear();
    }
    if let Some(row) = batch.rows.get_mut(3) {
        row.state = BatchRowState::Running;
        row.label = None;
        row.detail.clear();
    }
    batch
}

pub fn sample_batch_import_results() -> crate::app::import_batch::BatchImportState {
    use crate::app::import_batch::{BatchOutcome, BatchRowState};
    use crate::app::import_ui::ImportMode;

    let mut batch = sample_batch_import();
    batch.mode = ImportMode::Live;
    batch.status = Some(sample_steam_live_status());
    batch.plan = None;
    batch.plan_warnings.clear();
    batch.running = false;
    batch.done = true;
    batch.total = batch.rows.len();
    batch.finished = batch.rows.len();
    if let Some(row) = batch.rows.get_mut(0) {
        row.state = BatchRowState::Added;
        row.label = None;
        row.detail.clear();
    }
    if let Some(row) = batch.rows.get_mut(1) {
        row.state = BatchRowState::Updated;
        row.label = None;
        row.warned = true;
        row.detail = "Artwork: Steam did not confirm the portrait.".to_owned();
    }
    if let Some(row) = batch.rows.get_mut(2) {
        row.state = BatchRowState::Skipped;
        row.label = Some("Already in Steam".to_owned());
        row.detail.clear();
    }
    if let Some(row) = batch.rows.get_mut(3) {
        row.state = BatchRowState::Failed;
        row.label = None;
        row.detail = "Steam rejected the shortcut.".to_owned();
    }
    batch.outcome = Some(BatchOutcome {
        added: 1,
        updated: 1,
        failed: 1,
        skipped: 1,
        warnings: vec!["Juniper Harbor: Steam did not confirm the portrait.".to_owned()],
    });
    batch
}

pub fn sample_batch_import_close() -> crate::app::import_batch::BatchImportState {
    use crate::app::import_batch::BatchRowState;
    use crate::app::import_ui::ImportMode;
    use crate::steam::live::models::SteamIntegrationMode;

    let mut status = sample_steam_status();
    status.mode = SteamIntegrationMode::RunningDisconnected;
    status.steam_running = true;
    status.debugging_enabled = false;
    status.message = "Steam is running, but live shortcut writes are unavailable.".to_owned();
    let mut batch = sample_batch_import();
    batch.mode = ImportMode::Unavailable;
    batch.status = Some(status);
    batch.error = Some(
        "Steam is running, but live shortcut writes are unavailable. Close Steam to make offline changes.".to_owned(),
    );
    for row in &mut batch.rows {
        row.state = BatchRowState::Conflict;
        row.label = Some("Not ready".to_owned());
        row.detail.clear();
    }
    batch
}

pub fn sample_bulk_artwork() -> crate::app::artwork_bulk::BulkArtworkState {
    use crate::app::artwork_bulk::BulkArtworkScope;

    let mut bulk = crate::app::artwork_bulk::BulkArtworkState::default();
    bulk.open = true;
    bulk.scope = BulkArtworkScope::Missing;
    bulk
}

pub fn sample_bulk_artwork_running() -> crate::app::artwork_bulk::BulkArtworkState {
    use crate::app::artwork_bulk::{BulkArtworkRow, BulkArtworkRowState, BulkArtworkScope};

    let library = sample_library();
    let targets: Vec<_> = library
        .candidates
        .iter()
        .filter(|candidate| {
            candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
        })
        .take(4)
        .collect();
    let mut bulk = crate::app::artwork_bulk::BulkArtworkState::default();
    bulk.open = true;
    bulk.scope = BulkArtworkScope::Missing;
    bulk.running = true;
    bulk.total = targets.len();
    bulk.finished = 2;
    bulk.rows = targets
        .into_iter()
        .enumerate()
        .map(|(index, candidate)| BulkArtworkRow {
            candidate_id: candidate.id.clone(),
            title: candidate.title.clone(),
            state: if index < 2 {
                BulkArtworkRowState::Saved
            } else {
                BulkArtworkRowState::Running
            },
            detail: String::new(),
        })
        .collect();
    bulk
}

pub fn sample_bulk_artwork_results() -> crate::app::artwork_bulk::BulkArtworkState {
    use crate::app::artwork_bulk::{
        BulkArtworkOutcome, BulkArtworkRow, BulkArtworkRowState, BulkArtworkScope,
    };

    let library = sample_library();
    let targets: Vec<_> = library
        .candidates
        .iter()
        .filter(|candidate| {
            candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
        })
        .take(4)
        .collect();
    let mut bulk = crate::app::artwork_bulk::BulkArtworkState::default();
    bulk.open = true;
    bulk.scope = BulkArtworkScope::Missing;
    bulk.total = targets.len();
    bulk.finished = targets.len();
    bulk.done = true;
    bulk.rows = targets
        .into_iter()
        .enumerate()
        .map(|(index, candidate)| BulkArtworkRow {
            candidate_id: candidate.id.clone(),
            title: candidate.title.clone(),
            state: match index {
                0 => BulkArtworkRowState::Saved,
                1 => BulkArtworkRowState::Saved,
                2 => BulkArtworkRowState::NeedsMatch,
                _ => BulkArtworkRowState::Failed,
            },
            detail: match index {
                2 => "Steam needs a confirmed match before artwork can be applied.".to_owned(),
                3 => "The official artwork source returned no usable images.".to_owned(),
                _ => String::new(),
            },
        })
        .collect();
    bulk.outcome = Some(BulkArtworkOutcome {
        saved: 2,
        needs_match: 1,
        failed: 1,
    });
    bulk
}

pub fn sample_scan_job() -> crate::services::discovery::scan::ScanJobView {
    use crate::discovery::scanner::ScanProgress;
    use crate::services::discovery::scan::{ScanJobState, ScanJobView};

    ScanJobView {
        job_id: "sample-scan".to_owned(),
        state: ScanJobState::Running,
        progress: ScanProgress {
            directories_visited: 18,
            entries_visited: 642,
            files_inspected: 412,
            candidates_found: 7,
            elapsed_ms: 2_400,
            directories_skipped: 3,
            metadata_bytes_read: 1_200_000,
        },
        snapshot: None,
        error: None,
    }
}

pub fn sample_empty_library() -> LibrarySnapshot {
    let mut library = sample_library();
    library.candidates.clear();
    library.installations.clear();
    library.shortcuts.clear();
    library.shortcut_matches.clear();
    library.warnings.clear();
    library.scanned_at = None;
    library
}

pub fn sample_import_backups() -> crate::steam::offline_import::ImportBackupList {
    use crate::steam::offline_import::{
        ImportBackupList, ImportBackupSummary, ImportStatus, UnreadableImportBackup,
    };

    ImportBackupList {
        backups: vec![
            ImportBackupSummary {
                id: "1796956800000-1-1".to_owned(),
                created_at_ms: 1_796_956_800_000,
                target_path: "/home/player/.steam/steam/userdata/123456789/config/shortcuts.vdf"
                    .to_owned(),
                status: ImportStatus::Committed,
                has_original: true,
                includes_config: true,
            },
            ImportBackupSummary {
                id: "1796870400000-1-2".to_owned(),
                created_at_ms: 1_796_870_400_000,
                target_path: "/home/player/.steam/steam/userdata/123456789/config/shortcuts.vdf"
                    .to_owned(),
                status: ImportStatus::Restored,
                has_original: true,
                includes_config: false,
            },
        ],
        unreadable: vec![UnreadableImportBackup {
            id: "1796784000000-1-3".to_owned(),
            error: "The recovery journal is incomplete.".to_owned(),
        }],
    }
}
