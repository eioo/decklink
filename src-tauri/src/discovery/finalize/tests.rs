use super::*;
use crate::discovery::candidate::{CandidateDraft, build_draft};
use crate::discovery::executable::ExecutableKind;
use crate::discovery::metadata::ExecutableMetadata;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn draft(root: &Path, relative: &str) -> CandidateDraft {
    let executable = root.join(relative);
    build_draft(
        root.to_str().expect("utf-8 root"),
        root,
        &executable,
        &executable,
        relative,
        ExecutableKind::LinuxElf,
        ExecutableMetadata::default(),
    )
    .expect("candidate draft")
}

fn analyze(
    root: &Path,
    installation_root: &str,
    relative_paths: &[&str],
) -> (Vec<ScanCandidate>, Installation) {
    let drafts: Vec<CandidateDraft> = relative_paths
        .iter()
        .map(|relative| draft(root, relative))
        .collect();
    let all_paths: Vec<String> = drafts
        .iter()
        .map(|draft| draft.relative_path.clone())
        .collect();
    analyze_installation(
        installation_root.to_owned(),
        drafts,
        &all_paths,
        &LayoutIndex::default(),
    )
}

#[test]
fn recommends_a_playable_target_and_marks_helpers_auxiliary() {
    let directory = TempDir::new().expect("temp directory");
    let (candidates, installation) = analyze(
        directory.path(),
        "Aster",
        &["Aster/Aster.exe", "Aster/unins000.exe"],
    );

    let recommended = candidates
        .iter()
        .find(|candidate| candidate.recommended)
        .expect("recommended candidate");
    assert_eq!(recommended.relative_path, "Aster/Aster.exe");
    assert_eq!(
        installation.recommended_target.as_deref(),
        Some(recommended.id.as_str())
    );
    assert_eq!(installation.targets.len(), 2);
    assert_eq!(installation.launch_confidence, Confidence::High);

    let helper = candidates
        .iter()
        .find(|candidate| candidate.role == ExecutableRole::Uninstaller)
        .expect("uninstaller candidate");
    assert!(helper.auxiliary);
    assert!(!helper.recommended);
    assert_eq!(helper.selection_confidence, Confidence::Low);
}

#[test]
fn assigns_installer_role_and_auxiliary_confidence_from_the_relative_path() {
    let directory = TempDir::new().expect("temp directory");
    let (candidates, installation) = analyze(
        directory.path(),
        "Aster",
        &["Aster/Aster.exe", "Aster/redist/vc_redist.x64.exe"],
    );

    let redist = candidates
        .iter()
        .find(|candidate| candidate.relative_path == "Aster/redist/vc_redist.x64.exe")
        .expect("redistributable candidate");
    assert_eq!(redist.role, ExecutableRole::Installer);
    assert!(redist.auxiliary);
    assert_eq!(redist.launch_confidence, Confidence::Low);
    assert!(
        redist
            .reasons
            .iter()
            .any(|reason| reason.contains("installer"))
    );
    assert_eq!(installation.targets.len(), 2);
}

#[test]
fn reads_installation_identity_from_local_evidence() {
    let directory = TempDir::new().expect("temp directory");
    let game = directory.path().join("Aster");
    fs::create_dir_all(&game).expect("game directory");
    fs::write(game.join("steam_appid.txt"), b"1145360\n").expect("app id hint");

    let drafts = vec![draft(&game, "Aster.exe")];
    let (_, installation) = analyze_installation(
        "Aster".to_owned(),
        drafts,
        &["Aster.exe".to_owned()],
        &LayoutIndex::default(),
    );

    assert_eq!(installation.identity.app_id, Some(1145360));
    assert_eq!(
        installation.identity.app_id_source.as_deref(),
        Some("steam_appid.txt")
    );
    assert_eq!(installation.identity_confidence, Confidence::Medium);
    assert_eq!(
        installation.identity_confidence,
        installation.identity.confidence
    );
    assert_eq!(installation.title, "Aster");
}
