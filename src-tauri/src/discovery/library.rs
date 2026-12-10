//! Merges scan results with persisted user edits and manual selections.

use std::path::Path;

pub use super::merge::merge_library;

use crate::storage::candidate_overrides::CandidateOverride;
use crate::storage::installation_overrides::InstallationOverride;

use super::candidate::{CandidateStatus, ScanCandidate};
use super::metadata::ExecutableMetadata;
use super::model::{Confidence, Engine, ExecutableRole};

pub fn merge_candidates(
    scan_candidates: &[ScanCandidate],
    overrides: &[CandidateOverride],
) -> Vec<ScanCandidate> {
    let mut candidates = scan_candidates.to_vec();

    for candidate in &mut candidates {
        if let Some(edit) = overrides
            .iter()
            .find(|edit| edit.id == candidate.id || edit.executable == candidate.executable)
        {
            apply_override(candidate, edit);
        }
    }

    for edit in overrides.iter().filter(|edit| edit.manual) {
        if !candidates.iter().any(|candidate| candidate.id == edit.id) {
            candidates.push(manual_candidate(edit));
        }
    }

    candidates.sort_by(|left, right| {
        left.executable
            .cmp(&right.executable)
            .then_with(|| left.title.cmp(&right.title))
    });
    candidates
}

/// Resolves whether an id survives the scan/override merge without building
/// the full library.
///
/// This mirrors what the merge can contribute as a candidate id: scanned
/// candidates keep their id, a manual override adds its own id, and an
/// installation decision synthesizes an unavailable candidate for its
/// preferred target. A non-manual, non-preferred override never creates a
/// candidate.
pub fn candidate_exists(
    scan_candidates: &[ScanCandidate],
    overrides: &[CandidateOverride],
    installation_decisions: &[InstallationOverride],
    id: &str,
) -> bool {
    scan_candidates.iter().any(|candidate| candidate.id == id)
        || overrides.iter().any(|edit| edit.manual && edit.id == id)
        || installation_decisions.iter().any(|decision| {
            decision
                .preferred_target
                .as_ref()
                .is_some_and(|target| target.id == id)
        })
}

fn apply_override(candidate: &mut ScanCandidate, edit: &CandidateOverride) {
    candidate.title = edit.title.clone();
    candidate.executable = edit.executable.clone();
    candidate.working_directory = edit.working_directory.clone();
    candidate.launch_options = edit.launch_options.clone();
    candidate.compatibility_tool = edit.compatibility_tool.clone();
    candidate.kind = edit.kind;
    candidate.manual = edit.manual;

    if edit.manual {
        push_reason(candidate, "Manually selected executable");
    }

    if !Path::new(&edit.executable).is_file() {
        candidate.status = CandidateStatus::Unavailable;
        push_reason(candidate, "Executable is missing or inaccessible");
    } else if !Path::new(&edit.working_directory).is_dir() {
        candidate.status = CandidateStatus::Unavailable;
        push_reason(candidate, "Working directory is missing or inaccessible");
    }
}

fn manual_candidate(edit: &CandidateOverride) -> ScanCandidate {
    let executable_exists = Path::new(&edit.executable).is_file();
    let working_directory_exists = Path::new(&edit.working_directory).is_dir();
    let available = executable_exists && working_directory_exists;

    let mut reasons = vec!["Manually selected executable".to_owned()];
    if !executable_exists {
        reasons.push("Executable is missing or inaccessible".to_owned());
    } else if !working_directory_exists {
        reasons.push("Working directory is missing or inaccessible".to_owned());
    }

    ScanCandidate {
        id: edit.id.clone(),
        root_id: "manual".to_owned(),
        installation_id: "manual".to_owned(),
        installation_root: edit.working_directory.clone(),
        title: edit.title.clone(),
        executable: edit.executable.clone(),
        working_directory: edit.working_directory.clone(),
        relative_path: Path::new(&edit.executable)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned(),
        kind: edit.kind,
        role: ExecutableRole::GameBinary,
        engine: Engine::Unknown,
        recommended: true,
        auxiliary: false,
        ignored: false,
        confidence: Confidence::High,
        root_confidence: Confidence::High,
        selection_confidence: Confidence::High,
        identity_confidence: Confidence::Unknown,
        launch_confidence: Confidence::High,
        evidence: Vec::new(),
        metadata: ExecutableMetadata::default(),
        reasons,
        status: if available {
            CandidateStatus::Discovered
        } else {
            CandidateStatus::Unavailable
        },
        launch_options: edit.launch_options.clone(),
        compatibility_tool: edit.compatibility_tool.clone(),
        manual: true,
    }
}

fn push_reason(candidate: &mut ScanCandidate, reason: &str) {
    if !candidate.reasons.iter().any(|existing| existing == reason) {
        candidate.reasons.push(reason.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::executable::ExecutableKind;
    use crate::storage::installation_overrides::TargetAnchor;
    use tempfile::TempDir;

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
            confidence: Confidence::High,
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

    fn edit(id: &str, executable: &str, working_directory: &str) -> CandidateOverride {
        CandidateOverride {
            id: id.to_owned(),
            title: "Edited title".to_owned(),
            executable: executable.to_owned(),
            working_directory: working_directory.to_owned(),
            launch_options: "-windowed".to_owned(),
            compatibility_tool: Some("proton_9".to_owned()),
            kind: ExecutableKind::WindowsPe,
            manual: false,
        }
    }

    #[test]
    fn applies_edits_to_matching_scan_results_and_keeps_missing_files_visible() {
        let directory = TempDir::new().expect("temp directory");
        let executable = directory.path().join("Aster.exe");
        std::fs::write(&executable, b"fixture").expect("executable fixture");

        let path = executable.to_str().expect("utf-8");
        let candidates = merge_candidates(
            &[scanned("/games/Aster/Aster.exe")],
            &[edit(
                "/games/Aster/Aster.exe",
                path,
                directory.path().to_str().expect("utf-8"),
            )],
        );

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].title, "Edited title");
        assert_eq!(candidates[0].launch_options, "-windowed");
        assert_eq!(candidates[0].status, CandidateStatus::Discovered);
        assert!(!candidates[0].manual);

        let unavailable = merge_candidates(
            &[scanned("/games/Aster/Aster.exe")],
            &[edit(
                "/games/Aster/Aster.exe",
                "/missing/Aster.exe",
                "/missing",
            )],
        );
        assert_eq!(unavailable[0].status, CandidateStatus::Unavailable);
        assert!(
            unavailable[0]
                .reasons
                .iter()
                .any(|reason| reason.contains("missing"))
        );
    }

    #[test]
    fn adds_unmatched_manual_candidates_only() {
        let directory = TempDir::new().expect("temp directory");
        let executable = directory.path().join("Manual.exe");
        std::fs::write(&executable, b"fixture").expect("executable fixture");

        let mut manual = edit(
            "/chosen/Manual.exe",
            executable.to_str().expect("utf-8"),
            directory.path().to_str().expect("utf-8"),
        );
        manual.manual = true;
        let mut scan_only = edit("/games/scan.exe", "/missing", "/missing");

        let candidates = merge_candidates(&[], &[manual, scan_only.clone()]);
        assert_eq!(candidates.len(), 1);
        assert!(candidates[0].manual);
        assert_eq!(candidates[0].id, "/chosen/Manual.exe");
        assert_eq!(candidates[0].status, CandidateStatus::Discovered);

        scan_only.manual = false;
        let missing_manual = merge_candidates(&[], &[scan_only]);
        assert!(missing_manual.is_empty());
    }

    #[test]
    fn resolves_candidate_existence_without_building_the_library() {
        let scan_edit = edit("/games/Aster/Aster.exe", "/games/Aster/Aster.exe", "/games");
        let mut manual = edit("/chosen/Manual.exe", "/chosen/Manual.exe", "/chosen");
        manual.manual = true;
        let unmatched = edit(
            "/not/scanned/Edit.exe",
            "/not/scanned/Edit.exe",
            "/not/scanned",
        );
        let scan = [scanned("/games/Aster/Aster.exe")];
        let overrides = [scan_edit, manual, unmatched];

        assert!(candidate_exists(
            &scan,
            &overrides,
            &[],
            "/games/Aster/Aster.exe"
        ));
        assert!(candidate_exists(&[], &overrides, &[], "/chosen/Manual.exe"));
        assert!(!candidate_exists(
            &[],
            &overrides,
            &[],
            "/not/scanned/Edit.exe"
        ));
        assert!(!candidate_exists(
            &scan,
            &overrides,
            &[],
            "/missing/Aster.exe"
        ));
    }

    #[test]
    fn an_override_does_not_create_a_second_id_for_a_scanned_candidate() {
        let scan = [scanned("/games/Aster/Aster.exe")];
        let overrides = [edit("override-only-id", "/games/Aster/Aster.exe", "/games")];

        assert!(candidate_exists(
            &scan,
            &overrides,
            &[],
            "/games/Aster/Aster.exe"
        ));
        assert!(!candidate_exists(
            &scan,
            &overrides,
            &[],
            "override-only-id"
        ));
    }

    #[test]
    fn installation_preferred_targets_exist_without_a_scanned_candidate() {
        let decisions = [InstallationOverride {
            id: "aster".to_owned(),
            root_id: "/games".to_owned(),
            root: "/games/Aster".to_owned(),
            title: Some("Aster".to_owned()),
            preferred_target: Some(TargetAnchor {
                id: "/games/Aster/Missing.exe".to_owned(),
                executable: "/games/Aster/Missing.exe".to_owned(),
                working_directory: "/games/Aster".to_owned(),
                kind: ExecutableKind::WindowsPe,
                title: Some("Aster".to_owned()),
            }),
            alternative_target_ids: Vec::new(),
            ignored_target_ids: Vec::new(),
            app_id: None,
            sgdb_game_id: None,
            sgdb_name: None,
            confirmed: true,
        }];

        assert!(candidate_exists(
            &[],
            &[],
            &decisions,
            "/games/Aster/Missing.exe"
        ));
        assert!(!candidate_exists(
            &[],
            &[],
            &decisions,
            "/games/Aster/Other.exe"
        ));
        assert!(!candidate_exists(&[], &[], &[], "/games/Aster/Missing.exe"));
    }

    #[test]
    fn marks_a_manual_selection_unavailable_when_its_files_disappear() {
        let mut manual = edit("/chosen/Manual.exe", "/missing/Manual.exe", "/missing");
        manual.manual = true;

        let candidates = merge_candidates(&[], &[manual]);

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].status, CandidateStatus::Unavailable);
        assert!(
            candidates[0]
                .reasons
                .iter()
                .any(|reason| reason.contains("missing"))
        );
    }
}
