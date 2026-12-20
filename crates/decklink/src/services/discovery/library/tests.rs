use std::sync::Arc;

use tempfile::TempDir;

use super::*;
use crate::discovery::candidate::CandidateStatus;
use crate::discovery::metadata::ExecutableMetadata;
use crate::discovery::model::{Confidence, Engine, ExecutableRole};
use crate::discovery::scanner::{DiscoverySnapshot, ScanStats};
use crate::services::context::{AppContext, AppPaths};
use crate::services::discovery::save_cached_snapshot;
use crate::storage::scan_roots::{SCAN_ROOTS_FILE_NAME, ScanRoot, save_scan_roots};

fn write_pe(path: &Path) {
    let mut bytes = vec![0_u8; 256];
    bytes[0..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());
    bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("parent directory");
    std::fs::write(path, bytes).expect("PE fixture");
}

struct EditFixture {
    _temp: TempDir,
    context: Arc<AppContext>,
    game: String,
    aster: String,
    other: String,
}

fn edit_fixture() -> EditFixture {
    let temp = TempDir::new().expect("temp directory");
    let games = temp.path().join("games");
    let game = games.join("Aster");
    let aster = game.join("Aster.exe");
    let other = game.join("Other.exe");
    write_pe(&aster);
    write_pe(&other);

    let root = std::fs::canonicalize(&games).expect("canonical root");
    let game_dir = std::fs::canonicalize(&game).expect("canonical game");
    let aster = std::fs::canonicalize(&aster).expect("canonical executable");
    let other = std::fs::canonicalize(&other).expect("canonical executable");
    let root_text = root.to_str().expect("utf-8").to_owned();
    let game_text = game_dir.to_str().expect("utf-8").to_owned();
    let aster_text = aster.to_str().expect("utf-8").to_owned();
    let other_text = other.to_str().expect("utf-8").to_owned();

    let context = Arc::new(
        AppContext::new(AppPaths {
            config: temp.path().join("config"),
            data: temp.path().join("data"),
            cache: temp.path().join("cache"),
        })
        .expect("context"),
    );
    save_scan_roots(
        &context
            .path()
            .app_config_dir()
            .expect("config dir")
            .join(SCAN_ROOTS_FILE_NAME),
        &[ScanRoot {
            id: root_text.clone(),
            path: root_text.clone(),
        }],
    )
    .expect("scan roots");

    let candidate = |id: &str, title: &str, recommended: bool| ScanCandidate {
        id: id.to_owned(),
        root_id: root_text.clone(),
        installation_id: game_text.clone(),
        installation_root: game_text.clone(),
        title: title.to_owned(),
        executable: id.to_owned(),
        working_directory: game_text.clone(),
        relative_path: Path::new(id)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned(),
        kind: ExecutableKind::WindowsPe,
        role: ExecutableRole::GameBinary,
        engine: Engine::Unknown,
        recommended,
        auxiliary: false,
        ignored: false,
        root_confidence: Confidence::High,
        selection_confidence: Confidence::High,
        identity_confidence: Confidence::Unknown,
        launch_confidence: Confidence::High,
        evidence: Vec::new(),
        metadata: ExecutableMetadata::default(),
        reasons: Vec::new(),
        status: CandidateStatus::Discovered,
        launch_options: String::new(),
        compatibility_tool: None,
        manual: false,
    };
    save_cached_snapshot(
        &context,
        &DiscoverySnapshot {
            scanned_at: "now".to_owned(),
            root_ids: vec![root_text.clone()],
            candidates: vec![
                candidate(&aster_text, "Suggested", true),
                candidate(&other_text, "Other", false),
            ],
            installations: vec![Installation {
                id: game_text.clone(),
                root_id: root_text,
                root: game_text.clone(),
                title: "Aster".to_owned(),
                engine: Engine::Unknown,
                root_confidence: Confidence::High,
                identity_confidence: Confidence::Unknown,
                identity: Default::default(),
                launch_confidence: Confidence::High,
                recommended_target: Some(aster_text.clone()),
                targets: vec![aster_text.clone(), other_text.clone()],
                evidence: Vec::new(),
                provisional: true,
            }],
            warnings: Vec::new(),
            truncated: false,
            cancelled: false,
            stats: ScanStats::default(),
        },
    )
    .expect("snapshot");

    EditFixture {
        _temp: temp,
        context,
        game: game_text,
        aster: aster_text,
        other: other_text,
    }
}

fn edit(id: &str, title: &str, launch_options: &str, fixture: &EditFixture) -> CandidateEdit {
    CandidateEdit {
        id: id.to_owned(),
        title: title.to_owned(),
        executable: id.to_owned(),
        working_directory: fixture.game.clone(),
        launch_options: launch_options.to_owned(),
        compatibility_tool: String::new(),
    }
}

#[test]
fn candidate_rename_updates_the_installation_title() {
    let temp = TempDir::new().expect("temp directory");
    let games = temp.path().join("games");
    let game = games.join("Aster");
    let executable = game.join("Aster.exe");
    write_pe(&executable);

    let root_text = std::fs::canonicalize(&games)
        .expect("canonical root")
        .to_str()
        .expect("utf-8")
        .to_owned();
    let game_text = std::fs::canonicalize(&game)
        .expect("canonical game")
        .to_str()
        .expect("utf-8")
        .to_owned();
    let executable_text = std::fs::canonicalize(&executable)
        .expect("canonical executable")
        .to_str()
        .expect("utf-8")
        .to_owned();

    let context = Arc::new(
        AppContext::new(AppPaths {
            config: temp.path().join("config"),
            data: temp.path().join("data"),
            cache: temp.path().join("cache"),
        })
        .expect("context"),
    );
    save_scan_roots(
        &context
            .path()
            .app_config_dir()
            .expect("config dir")
            .join(SCAN_ROOTS_FILE_NAME),
        &[ScanRoot {
            id: root_text.clone(),
            path: root_text.clone(),
        }],
    )
    .expect("scan roots");

    let candidate = ScanCandidate {
        id: executable_text.clone(),
        root_id: root_text.clone(),
        installation_id: game_text.clone(),
        installation_root: game_text.clone(),
        title: "Aster".to_owned(),
        executable: executable_text.clone(),
        working_directory: game_text.clone(),
        relative_path: "Aster/Aster.exe".to_owned(),
        kind: ExecutableKind::WindowsPe,
        role: ExecutableRole::GameBinary,
        engine: Engine::Unknown,
        recommended: true,
        auxiliary: false,
        ignored: false,
        root_confidence: Confidence::High,
        selection_confidence: Confidence::High,
        identity_confidence: Confidence::Unknown,
        launch_confidence: Confidence::High,
        evidence: Vec::new(),
        metadata: ExecutableMetadata::default(),
        reasons: Vec::new(),
        status: CandidateStatus::Discovered,
        launch_options: String::new(),
        compatibility_tool: None,
        manual: false,
    };
    let installation = Installation {
        id: game_text.clone(),
        root_id: root_text.clone(),
        root: game_text.clone(),
        title: "Aster".to_owned(),
        engine: Engine::Unknown,
        root_confidence: Confidence::High,
        identity_confidence: Confidence::Unknown,
        identity: Default::default(),
        launch_confidence: Confidence::High,
        recommended_target: Some(executable_text.clone()),
        targets: vec![executable_text.clone()],
        evidence: Vec::new(),
        provisional: true,
    };
    save_cached_snapshot(
        &context,
        &DiscoverySnapshot {
            scanned_at: "now".to_owned(),
            root_ids: vec![root_text],
            candidates: vec![candidate],
            installations: vec![installation],
            warnings: Vec::new(),
            truncated: false,
            cancelled: false,
            stats: ScanStats::default(),
        },
    )
    .expect("snapshot");

    let updated = context
        .update_candidate(CandidateEdit {
            id: executable_text.clone(),
            title: "Aster Prime".to_owned(),
            executable: executable_text,
            working_directory: game_text,
            launch_options: String::new(),
            compatibility_tool: String::new(),
        })
        .expect("candidate update");

    assert_eq!(updated.candidates[0].title, "Aster Prime");
    assert_eq!(updated.installations[0].title, "Aster Prime");
}

#[test]
fn renaming_a_non_preferred_target_renames_the_game_and_mirrors_titles() {
    let fixture = edit_fixture();
    let updated = fixture
        .context
        .update_candidate(edit(&fixture.other, "Other Prime", "", &fixture))
        .expect("candidate update");

    assert_eq!(updated.installations[0].title, "Other Prime");
    assert!(
        updated
            .candidates
            .iter()
            .all(|candidate| candidate.title == "Other Prime")
    );
}

#[test]
fn a_launch_option_only_save_keeps_the_installation_title() {
    let fixture = edit_fixture();
    let updated = fixture
        .context
        .update_candidate(edit(&fixture.aster, "Aster", "-windowed", &fixture))
        .expect("candidate update");

    assert_eq!(updated.installations[0].title, "Aster");
    assert_eq!(
        updated
            .candidates
            .iter()
            .find(|candidate| candidate.id == fixture.aster)
            .expect("edited candidate")
            .launch_options,
        "-windowed"
    );
}

#[test]
fn candidate_save_with_identity_updates_identity_and_preserves_target_decisions() {
    let fixture = edit_fixture();
    fixture
        .context
        .update_installation(InstallationEdit {
            id: fixture.game.clone(),
            title: Some("Aster".to_owned()),
            preferred_target: Some(TargetAnchor {
                id: fixture.other.clone(),
                executable: fixture.other.clone(),
                working_directory: fixture.game.clone(),
                kind: ExecutableKind::WindowsPe,
                title: Some("Other".to_owned()),
            }),
            alternative_target_ids: vec![fixture.aster.clone()],
            ignored_target_ids: Vec::new(),
            app_id: None,
            sgdb_game_id: None,
            sgdb_name: None,
            confirmed: true,
        })
        .expect("installation decision");

    let updated = fixture
        .context
        .update_candidate_with_identity(
            edit(&fixture.aster, "Aster", "", &fixture),
            Some(IdentityEdit {
                app_id: Some(504_230),
                sgdb_game_id: Some(12_345),
                sgdb_name: Some("  Aster SGDB  ".to_owned()),
            }),
        )
        .expect("identity update");

    let installation = updated
        .installations
        .iter()
        .find(|installation| installation.id == fixture.game)
        .expect("installation");
    assert_eq!(installation.identity.app_id, Some(504_230));
    assert_eq!(
        installation.identity.app_id_source.as_deref(),
        Some("user-confirmed")
    );
    assert_eq!(installation.identity.sgdb_game_id, Some(12_345));
    assert_eq!(
        installation.identity.sgdb_name.as_deref(),
        Some("Aster SGDB")
    );
    assert_eq!(
        installation.recommended_target.as_deref(),
        Some(fixture.other.as_str())
    );
    assert!(!installation.provisional);
}
