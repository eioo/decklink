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
        ("Hollow Knight", CandidateStatus::InSteam, Engine::Unity),
        ("Celeste", CandidateStatus::Discovered, Engine::Native),
        ("Hades", CandidateStatus::InSteam, Engine::Unity),
        ("Outer Wilds", CandidateStatus::Discovered, Engine::Unreal),
        ("Signalis", CandidateStatus::Conflict, Engine::Unity),
        ("Tunic", CandidateStatus::Discovered, Engine::Unity),
        ("Animal Well", CandidateStatus::Discovered, Engine::Native),
        ("Dredge", CandidateStatus::InSteam, Engine::Unity),
        ("Cocoon", CandidateStatus::Discovered, Engine::Unreal),
        ("Inscryption", CandidateStatus::Unavailable, Engine::Unity),
        ("Pentiment", CandidateStatus::Discovered, Engine::Unity),
        (
            "Chants of Sennaar",
            CandidateStatus::Discovered,
            Engine::Unity,
        ),
    ];

    let candidates = TITLES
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
                manual: false,
            }
        })
        .collect();

    LibrarySnapshot {
        target: LibraryTarget {
            installation_id: "local".to_owned(),
            account_id: "local".to_owned(),
            label: "Local folders".to_owned(),
            confirmed: false,
        },
        candidates,
        installations: Vec::new(),
        shortcuts: Vec::new(),
        shortcut_matches: Vec::new(),
        scanned_at: Some("Today".to_owned()),
        warnings: Vec::new(),
    }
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
