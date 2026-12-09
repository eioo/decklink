//! Optional PICS enrichment for a discovered snapshot.
//!
//! Local App IDs remain hints until this module validates them. Launch options
//! are matched by safe relative paths; arguments are retained as evidence and
//! never applied to a shortcut.

use std::collections::BTreeMap;

use crate::artwork::steam_store::SteamProductInfo;

use super::model::{Confidence, Evidence, PicsLaunchOptionSummary};
use super::scanner::DiscoverySnapshot;

/// Applies PICS product info to matching installations and returns the number
/// of validated installations.
pub fn apply_products(
    snapshot: &mut DiscoverySnapshot,
    products: &BTreeMap<u64, SteamProductInfo>,
) -> usize {
    let mut validated = 0;

    for installation_index in 0..snapshot.installations.len() {
        let app_id = snapshot.installations[installation_index].identity.app_id;
        let Some(app_id) = app_id else {
            continue;
        };
        let Some(product) = products.get(&app_id) else {
            snapshot.installations[installation_index]
                .identity
                .evidence
                .push(Evidence::negative(
                    "pics",
                    "PICS did not return product info for this App ID",
                    2,
                ));
            continue;
        };

        let installation_id = snapshot.installations[installation_index].id.clone();
        let installation_root = snapshot.installations[installation_index].root.clone();
        let candidate_indices: Vec<usize> = snapshot
            .candidates
            .iter()
            .enumerate()
            .filter(|(_, candidate)| candidate.installation_id == installation_id)
            .map(|(index, _)| index)
            .collect();
        let candidate_paths: Vec<String> = candidate_indices
            .iter()
            .map(|index| snapshot.candidates[*index].relative_path.clone())
            .collect();
        let candidate_ids: Vec<String> = candidate_indices
            .iter()
            .map(|index| snapshot.candidates[*index].id.clone())
            .collect();

        let mut summaries = Vec::new();
        let mut default_match: Option<usize> = None;
        let mut any_match = false;
        for option in &product.launch_options {
            let matched = option.match_candidate(&installation_root, &candidate_paths);
            let matched_global = matched.map(|index| candidate_indices[index]);
            if option.is_default() && default_match.is_none() {
                default_match = matched_global;
            }
            if let Some(global_index) = matched_global {
                any_match = true;
                let candidate = &mut snapshot.candidates[global_index];
                candidate.launch_confidence = Confidence::High;
                candidate.selection_confidence = Confidence::High;
                candidate.reasons.push(format!(
                    "PICS launch option {} matches this executable",
                    option.key
                ));
                candidate.evidence.push(Evidence::positive(
                    "pics-launch",
                    "PICS launch executable matches the local relative path",
                    7,
                ));
            }
            summaries.push(PicsLaunchOptionSummary {
                key: option.key.clone(),
                executable: option.executable.clone(),
                arguments: option.arguments.clone(),
                description: option.description.clone(),
                option_type: option.option_type.clone(),
                default: option.is_default(),
                matched_target_id: matched_global.map(|index| candidate_ids[index].clone()),
                matched_relative_path: matched_global
                    .map(|index| snapshot.candidates[index].relative_path.clone()),
            });
        }

        if let Some(global_index) = default_match {
            for index in &candidate_indices {
                snapshot.candidates[*index].recommended = *index == global_index;
            }
            snapshot.installations[installation_index].recommended_target =
                Some(snapshot.candidates[global_index].id.clone());
            snapshot.installations[installation_index].launch_confidence = Confidence::High;
        } else if any_match {
            snapshot.installations[installation_index].launch_confidence = Confidence::High;
        }

        let identity = &mut snapshot.installations[installation_index].identity;
        identity.pics_validated = true;
        identity.pics_name = product.name.clone();
        identity.pics_app_type = product.app_type.clone();
        identity.pics_launch_options = summaries;
        identity.confidence = Confidence::High;
        identity.evidence.push(Evidence::positive(
            "pics",
            "PICS validated the local App ID and product identity",
            8,
        ));
        if any_match {
            identity.evidence.push(Evidence::positive(
                "pics-launch",
                "At least one PICS launch option matched a local target",
                7,
            ));
        }
        snapshot.installations[installation_index].identity_confidence = Confidence::High;
        if let Some(name) = &product.name {
            snapshot.installations[installation_index]
                .evidence
                .push(format!("PICS name: {name}"));
        }
        validated += 1;
    }

    validated
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artwork::steam_store::{SteamLaunchOption, SteamProductInfo};
    use crate::discovery::candidate::{
        CandidateStatus, Confidence as CandidateConfidence, ScanCandidate,
    };
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::metadata::ExecutableMetadata;
    use crate::discovery::model::{Engine, ExecutableRole, Installation, LocalIdentity};
    use crate::discovery::scanner::ScanStats;

    fn candidate() -> ScanCandidate {
        ScanCandidate {
            id: "/games/Aster/Aster.exe".to_owned(),
            root_id: "/games".to_owned(),
            installation_id: "aster".to_owned(),
            installation_root: "Aster".to_owned(),
            title: "Aster".to_owned(),
            executable: "/games/Aster/Aster.exe".to_owned(),
            working_directory: "/games/Aster".to_owned(),
            relative_path: "Aster/Aster.exe".to_owned(),
            kind: ExecutableKind::WindowsPe,
            role: ExecutableRole::GameBinary,
            engine: Engine::Unknown,
            recommended: false,
            auxiliary: false,
            ignored: false,
            confidence: CandidateConfidence::Medium,
            root_confidence: CandidateConfidence::High,
            selection_confidence: CandidateConfidence::Medium,
            identity_confidence: CandidateConfidence::Medium,
            launch_confidence: CandidateConfidence::Medium,
            evidence: Vec::new(),
            metadata: ExecutableMetadata::default(),
            reasons: Vec::new(),
            status: CandidateStatus::Discovered,
            launch_options: String::new(),
            compatibility_tool: None,
            manual: false,
        }
    }

    #[test]
    fn applies_pics_identity_and_default_launch_target_without_arguments() {
        let mut snapshot = DiscoverySnapshot {
            scanned_at: String::new(),
            root_ids: vec!["/games".to_owned()],
            candidates: vec![candidate()],
            installations: vec![Installation {
                id: "aster".to_owned(),
                root_id: "/games".to_owned(),
                root: "Aster".to_owned(),
                title: "Aster".to_owned(),
                engine: Engine::Unknown,
                root_confidence: CandidateConfidence::High,
                identity_confidence: CandidateConfidence::Medium,
                identity: LocalIdentity {
                    app_id: Some(1145360),
                    confidence: CandidateConfidence::Medium,
                    ..LocalIdentity::default()
                },
                launch_confidence: CandidateConfidence::Medium,
                recommended_target: None,
                targets: vec!["/games/Aster/Aster.exe".to_owned()],
                evidence: Vec::new(),
                provisional: true,
            }],
            warnings: Vec::new(),
            truncated: false,
            cancelled: false,
            stats: ScanStats::default(),
        };
        let product = SteamProductInfo {
            app_id: 1145360,
            name: Some("Aster".to_owned()),
            app_type: Some("Game".to_owned()),
            launch_options: vec![SteamLaunchOption {
                key: "0".to_owned(),
                executable: Some("Aster.exe".to_owned()),
                arguments: Some("-windowed".to_owned()),
                description: None,
                option_type: Some("default".to_owned()),
                config: None,
            }],
        };
        let products = BTreeMap::from([(1145360, product)]);

        assert_eq!(apply_products(&mut snapshot, &products), 1);
        assert!(snapshot.installations[0].identity.pics_validated);
        assert_eq!(
            snapshot.installations[0].recommended_target.as_deref(),
            Some("/games/Aster/Aster.exe")
        );
        assert!(snapshot.candidates[0].recommended);
        assert_eq!(
            snapshot.candidates[0].launch_confidence,
            CandidateConfidence::High
        );
        assert_eq!(
            snapshot.installations[0].identity.pics_launch_options[0]
                .arguments
                .as_deref(),
            Some("-windowed")
        );
        assert!(snapshot.candidates[0].launch_options.is_empty());
    }
}
