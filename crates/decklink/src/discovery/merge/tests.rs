use super::*;
use crate::discovery::executable::ExecutableKind;

fn scanned(id: &str) -> ScanCandidate {
    ScanCandidate {
        id: id.to_owned(),
        root_id: "/games".to_owned(),
        installation_id: "aster".to_owned(),
        installation_root: "/games/Aster".to_owned(),
        title: "Suggested".to_owned(),
        executable: id.to_owned(),
        working_directory: "/games".to_owned(),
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
        reasons: vec!["Windows PE executable".to_owned()],
        status: CandidateStatus::Discovered,
        launch_options: String::new(),
        compatibility_tool: None,
        manual: false,
    }
}

fn installation() -> Installation {
    Installation {
        id: "aster".to_owned(),
        root_id: "/games".to_owned(),
        root: "Aster".to_owned(),
        title: "Aster".to_owned(),
        engine: Engine::Unknown,
        root_confidence: Confidence::Medium,
        identity_confidence: Confidence::Unknown,
        identity: super::super::model::LocalIdentity::default(),
        launch_confidence: Confidence::Medium,
        recommended_target: Some("/games/Aster/Aster.exe".to_owned()),
        targets: vec!["/games/Aster/Aster.exe".to_owned()],
        evidence: Vec::new(),
        provisional: true,
    }
}

fn edited_candidate(id: &str, executable: &str, title: &str) -> CandidateOverride {
    CandidateOverride {
        id: id.to_owned(),
        title: title.to_owned(),
        executable: executable.to_owned(),
        working_directory: "/games".to_owned(),
        launch_options: String::new(),
        compatibility_tool: None,
        kind: ExecutableKind::WindowsPe,
        manual: false,
    }
}

fn titled_installation(title: &str) -> InstallationOverride {
    InstallationOverride {
        id: "aster".to_owned(),
        root_id: "/games".to_owned(),
        root: "Aster".to_owned(),
        title: Some(title.to_owned()),
        preferred_target: None,
        alternative_target_ids: Vec::new(),
        ignored_target_ids: Vec::new(),
        app_id: None,
        sgdb_game_id: None,
        sgdb_name: None,
        confirmed: false,
    }
}

#[test]
fn installation_titles_win_and_mirror_every_candidate_title() {
    let scan = vec![
        scanned("/games/Aster/Aster.exe"),
        scanned("/games/Aster/Other.exe"),
    ];
    let installations = vec![installation()];
    let edits = vec![
        edited_candidate(
            "/games/Aster/Aster.exe",
            "/games/Aster/Aster.exe",
            "Edited Aster",
        ),
        edited_candidate("override-other", "/games/Aster/Other.exe", "Edited Other"),
    ];

    let (candidates, installations) = merge_library(
        &scan,
        &installations,
        &edits,
        &[titled_installation("Confirmed Aster")],
    );

    assert_eq!(installations[0].title, "Confirmed Aster");
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate.title == "Confirmed Aster")
    );
}

#[test]
fn a_candidate_only_rename_is_promoted_when_no_installation_title_was_set() {
    let scan = vec![scanned("/games/Aster/Aster.exe")];
    let installations = vec![installation()];
    let edits = vec![edited_candidate(
        "/games/Aster/Aster.exe",
        "/games/Aster/Aster.exe",
        "Edited Aster",
    )];

    let (_, installations) = merge_library(&scan, &installations, &edits, &[]);
    assert_eq!(installations[0].title, "Edited Aster");

    let (_, installations) = merge_library(
        &scan,
        &installations,
        &edits,
        &[titled_installation("Explicit Aster")],
    );
    assert_eq!(installations[0].title, "Explicit Aster");
}

#[test]
fn a_launch_option_only_edit_does_not_promote_the_scan_title() {
    let scan = vec![scanned("/games/Aster/Aster.exe")];
    let installations = vec![installation()];
    let mut edit = edited_candidate(
        "/games/Aster/Aster.exe",
        "/games/Aster/Aster.exe",
        "Suggested",
    );
    edit.launch_options = "-windowed".to_owned();

    let (_, installations) = merge_library(&scan, &installations, &[edit], &[]);
    assert_eq!(installations[0].title, "Aster");
}

#[test]
fn installation_titles_still_apply_without_candidate_overrides() {
    let scan = vec![
        scanned("/games/Aster/Aster.exe"),
        scanned("/games/Aster/Other.exe"),
    ];
    let installations = vec![installation()];

    let (candidates, installations) = merge_library(
        &scan,
        &installations,
        &[],
        &[titled_installation("Confirmed Aster")],
    );

    assert_eq!(installations[0].title, "Confirmed Aster");
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate.title == "Confirmed Aster")
    );
}

#[test]
fn applies_installation_decisions_and_keeps_missing_preferred_targets() {
    let scan = vec![scanned("/games/Aster/Aster.exe"), {
        let mut other = scanned("/games/Aster/Other.exe");
        other.id = "/games/Aster/Other.exe".to_owned();
        other.recommended = false;
        other
    }];
    let installations = vec![installation()];
    let decision = InstallationOverride {
        id: "aster".to_owned(),
        root_id: "/games".to_owned(),
        root: "Aster".to_owned(),
        title: Some("Confirmed Aster".to_owned()),
        preferred_target: Some(TargetAnchor {
            id: "/games/Aster/Aster.exe".to_owned(),
            executable: "/games/Aster/Aster.exe".to_owned(),
            working_directory: "/games/Aster".to_owned(),
            kind: ExecutableKind::WindowsPe,
            title: Some("Aster".to_owned()),
        }),
        alternative_target_ids: vec!["/games/Aster/Other.exe".to_owned()],
        ignored_target_ids: Vec::new(),
        app_id: Some(1145360),
        sgdb_game_id: Some(1234),
        sgdb_name: Some("Aster".to_owned()),
        confirmed: true,
    };

    let (candidates, installations) =
        merge_library(&scan, &installations, &[], std::slice::from_ref(&decision));
    assert_eq!(installations[0].title, "Confirmed Aster");
    assert_eq!(installations[0].identity.app_id, Some(1145360));
    assert_eq!(installations[0].identity.sgdb_game_id, Some(1234));
    assert!(!installations[0].provisional);
    assert!(
        candidates
            .iter()
            .any(|candidate| candidate.id == "/games/Aster/Aster.exe" && candidate.recommended)
    );
    assert!(
        candidates
            .iter()
            .any(|candidate| candidate.id == "/games/Aster/Other.exe" && !candidate.ignored)
    );

    let mut missing = decision;
    missing.preferred_target = Some(TargetAnchor {
        id: "/games/Aster/Missing.exe".to_owned(),
        executable: "/games/Aster/Missing.exe".to_owned(),
        working_directory: "/games/Aster".to_owned(),
        kind: ExecutableKind::WindowsPe,
        title: Some("Missing".to_owned()),
    });
    let (candidates, installations) = merge_library(&scan, &installations, &[], &[missing]);
    assert_eq!(
        installations[0].recommended_target.as_deref(),
        Some("/games/Aster/Missing.exe")
    );
    assert!(candidates.iter().any(|candidate| {
        candidate.id == "/games/Aster/Missing.exe"
            && candidate.status == CandidateStatus::Unavailable
            && candidate.recommended
    }));
    assert!(
        candidates.iter().all(|candidate| {
            candidate.id == "/games/Aster/Missing.exe" || !candidate.recommended
        })
    );
}
