//! Installation-level merge of scan results and persisted user decisions.

use std::collections::HashSet;
use std::path::Path;

use crate::storage::candidate_overrides::CandidateOverride;
use crate::storage::installation_overrides::{InstallationOverride, TargetAnchor};

use super::candidate::{CandidateStatus, ScanCandidate};
use super::library::merge_candidates;
use super::metadata::ExecutableMetadata;
use super::model::{Confidence, Engine, ExecutableRole, Installation};

pub fn merge_library(
    scan_candidates: &[ScanCandidate],
    scan_installations: &[Installation],
    candidate_overrides: &[CandidateOverride],
    installation_overrides: &[InstallationOverride],
) -> (Vec<ScanCandidate>, Vec<Installation>) {
    let mut candidates = merge_candidates(scan_candidates, candidate_overrides);
    let mut installations = scan_installations.to_vec();

    for decision in installation_overrides {
        let installation_index = installations
            .iter()
            .position(|installation| installation.id == decision.id);
        let installation_index = match installation_index {
            Some(index) => index,
            None => {
                installations.push(unavailable_installation(decision));
                installations.len() - 1
            }
        };

        if let Some(title) = &decision.title {
            installations[installation_index].title = title.clone();
            for candidate in &mut candidates {
                if candidate.installation_id == decision.id
                    && !has_candidate_override(candidate, candidate_overrides)
                {
                    candidate.title = title.clone();
                }
            }
        }
        if decision.confirmed {
            installations[installation_index].provisional = false;
            installations[installation_index].root_confidence = Confidence::High;
            push_unique(
                &mut installations[installation_index].evidence,
                "Installation confirmed by the user".to_owned(),
            );
        }
        if let Some(app_id) = decision.app_id {
            installations[installation_index].identity.app_id = Some(app_id);
            installations[installation_index].identity.app_id_source =
                Some("user-confirmed".to_owned());
            installations[installation_index].identity.confidence = Confidence::High;
            installations[installation_index].identity_confidence = Confidence::High;
            push_unique(
                &mut installations[installation_index].evidence,
                "Local App ID confirmed by the user".to_owned(),
            );
        }
        if let Some(sgdb_game_id) = decision.sgdb_game_id {
            installations[installation_index].identity.sgdb_game_id = Some(sgdb_game_id);
            installations[installation_index].identity.sgdb_name = decision.sgdb_name.clone();
        }

        let installation_id = installations[installation_index].id.clone();
        let root = installations[installation_index].root.clone();
        let root_id = installations[installation_index].root_id.clone();
        let preferred_id = decision
            .preferred_target
            .as_ref()
            .map(|target| target.id.clone());

        if let Some(target) = &decision.preferred_target {
            if !candidates.iter().any(|candidate| {
                candidate.id == target.id && candidate.installation_id == installation_id
            }) {
                candidates.push(unavailable_target(
                    target,
                    &installation_id,
                    &root_id,
                    &root,
                ));
            }
            for candidate in &mut candidates {
                if candidate.installation_id == installation_id {
                    candidate.recommended = candidate.id == target.id;
                    if candidate.id == target.id {
                        candidate.ignored = false;
                        candidate.auxiliary = false;
                        push_reason(candidate, "Preferred launch target selected by the user");
                    }
                }
            }
            installations[installation_index].recommended_target = Some(target.id.clone());
            installations[installation_index].launch_confidence = candidates
                .iter()
                .find(|candidate| candidate.id == target.id)
                .map(|candidate| candidate.launch_confidence)
                .unwrap_or(Confidence::Unknown);
        }

        for target_id in &decision.alternative_target_ids {
            if Some(target_id) == preferred_id.as_ref() {
                continue;
            }
            if let Some(candidate) = candidates.iter_mut().find(|candidate| {
                candidate.id == *target_id && candidate.installation_id == installation_id
            }) {
                candidate.recommended = false;
                candidate.auxiliary = false;
                candidate.ignored = false;
                push_reason(candidate, "Kept as an alternative by the user");
            }
        }

        for target_id in &decision.ignored_target_ids {
            if Some(target_id) == preferred_id.as_ref() {
                continue;
            }
            if let Some(candidate) = candidates.iter_mut().find(|candidate| {
                candidate.id == *target_id && candidate.installation_id == installation_id
            }) {
                candidate.recommended = false;
                candidate.auxiliary = true;
                candidate.ignored = true;
                push_reason(
                    candidate,
                    "Ignored by the user; still available for manual selection",
                );
            }
        }

        installations[installation_index].targets = candidates
            .iter()
            .filter(|candidate| candidate.installation_id == installation_id)
            .map(|candidate| candidate.id.clone())
            .collect();
    }

    // A candidate-only rename from an older build is still the user's latest
    // intent. When no installation title was set explicitly, promote the
    // recommended target's edited title so the card, inspector and display
    // name agree, and keep the repair stable across rebuilds until saved.
    let explicitly_titled: HashSet<&str> = installation_overrides
        .iter()
        .filter(|decision| decision.title.is_some())
        .map(|decision| decision.id.as_str())
        .collect();
    for installation in &mut installations {
        if explicitly_titled.contains(installation.id.as_str()) {
            continue;
        }
        let Some(target) = candidates.iter().find(|candidate| {
            candidate.installation_id == installation.id
                && candidate.recommended
                && !candidate.auxiliary
                && !candidate.ignored
        }) else {
            continue;
        };
        if target.title != installation.title {
            installation.title = target.title.clone();
        }
    }

    candidates.sort_by(|left, right| {
        left.executable
            .cmp(&right.executable)
            .then_with(|| left.title.cmp(&right.title))
    });
    installations.sort_by(|left, right| left.title.cmp(&right.title));
    (candidates, installations)
}

fn has_candidate_override(candidate: &ScanCandidate, overrides: &[CandidateOverride]) -> bool {
    overrides
        .iter()
        .any(|edit| edit.id == candidate.id || edit.executable == candidate.executable)
}

fn push_reason(candidate: &mut ScanCandidate, reason: &str) {
    if !candidate.reasons.iter().any(|existing| existing == reason) {
        candidate.reasons.push(reason.to_owned());
    }
}

fn unavailable_installation(decision: &InstallationOverride) -> Installation {
    Installation {
        id: decision.id.clone(),
        root_id: decision.root_id.clone(),
        root: decision.root.clone(),
        title: decision.title.clone().unwrap_or_else(|| {
            decision
                .root
                .rsplit('/')
                .next()
                .unwrap_or(&decision.root)
                .to_owned()
        }),
        engine: Engine::Unknown,
        root_confidence: if decision.confirmed {
            Confidence::High
        } else {
            Confidence::Medium
        },
        identity_confidence: if decision.app_id.is_some() {
            Confidence::High
        } else {
            Confidence::Unknown
        },
        identity: super::model::LocalIdentity {
            app_id: decision.app_id,
            app_id_source: decision.app_id.map(|_| "user-confirmed".to_owned()),
            sgdb_game_id: decision.sgdb_game_id,
            sgdb_name: decision.sgdb_name.clone(),
            confidence: if decision.app_id.is_some() {
                Confidence::High
            } else {
                Confidence::Unknown
            },
            ..super::model::LocalIdentity::default()
        },
        launch_confidence: Confidence::Unknown,
        recommended_target: decision
            .preferred_target
            .as_ref()
            .map(|target| target.id.clone()),
        targets: Vec::new(),
        evidence: vec!["Confirmed installation is missing from the latest scan".to_owned()],
        provisional: !decision.confirmed,
    }
}

fn unavailable_target(
    target: &TargetAnchor,
    installation_id: &str,
    root_id: &str,
    installation_root: &str,
) -> ScanCandidate {
    ScanCandidate {
        id: target.id.clone(),
        root_id: root_id.to_owned(),
        installation_id: installation_id.to_owned(),
        installation_root: installation_root.to_owned(),
        title: target
            .title
            .clone()
            .unwrap_or_else(|| installation_root.to_owned()),
        executable: target.executable.clone(),
        working_directory: target.working_directory.clone(),
        relative_path: Path::new(&target.executable)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned(),
        kind: target.kind,
        role: ExecutableRole::GameBinary,
        engine: Engine::Unknown,
        recommended: true,
        auxiliary: false,
        ignored: false,
        root_confidence: Confidence::High,
        selection_confidence: Confidence::Low,
        identity_confidence: Confidence::Unknown,
        launch_confidence: Confidence::Low,
        evidence: Vec::new(),
        metadata: ExecutableMetadata::default(),
        reasons: vec![
            "Preferred executable is missing or inaccessible".to_owned(),
            "Not replaced automatically".to_owned(),
        ],
        status: CandidateStatus::Unavailable,
        launch_options: String::new(),
        compatibility_tool: None,
        manual: false,
    }
}

fn push_unique(values: &mut Vec<String>, value: String) {
    if !values.iter().any(|existing| existing == &value) {
        values.push(value);
    }
}

#[cfg(test)]
mod tests {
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
    fn candidate_titles_take_precedence_over_installation_titles() {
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
        assert_eq!(
            candidates
                .iter()
                .find(|candidate| candidate.id == "/games/Aster/Aster.exe")
                .expect("id-matched candidate")
                .title,
            "Edited Aster"
        );
        assert_eq!(
            candidates
                .iter()
                .find(|candidate| candidate.id == "/games/Aster/Other.exe")
                .expect("executable-matched candidate")
                .title,
            "Edited Other"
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
        assert!(candidates.iter().all(|candidate| {
            candidate.id == "/games/Aster/Missing.exe" || !candidate.recommended
        }));
    }
}
