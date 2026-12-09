//! Installation grouping and launch-target finalization.

use std::collections::BTreeMap;
use std::path::Path;

use super::candidate::{CandidateDraft, CandidateStatus, FinalizedDiscovery, ScanCandidate};
use super::executable::ExecutableKind;
use super::grouping;
use super::identity;
use super::layout::{self, LayoutIndex};
use super::model::{Confidence, Engine, Evidence, ExecutableRole, Installation};
use super::roles::{
    classify_role, clean_title, stem_matches_installation, wrapper_directory_match,
};

pub(crate) fn finalize(drafts: Vec<CandidateDraft>, layout: &LayoutIndex) -> FinalizedDiscovery {
    let all_paths: Vec<String> = drafts
        .iter()
        .map(|draft| draft.relative_path.clone())
        .collect();
    let mut groups: BTreeMap<String, Vec<CandidateDraft>> = BTreeMap::new();

    for draft in drafts {
        let root = grouping::installation_root_for(&draft.relative_path, &all_paths);
        groups.entry(root).or_default().push(draft);
    }

    let mut candidates = Vec::new();
    let mut installations = Vec::new();

    for (installation_root, drafts) in groups {
        let installation_id = grouping::installation_id(&installation_root);
        let root_title = grouping::root_title(&installation_root, clean_title);
        let paths: Vec<String> = drafts
            .iter()
            .map(|draft| draft.relative_path.clone())
            .collect();
        let metadata_refs: Vec<&super::metadata::ExecutableMetadata> =
            drafts.iter().map(|draft| &draft.metadata).collect();
        let (engine, engine_evidence) =
            layout::detect_engine(layout, &installation_root, &paths, &metadata_refs);
        let identity = identity::inspect_installation(
            Path::new(&drafts[0].root_path),
            &installation_root,
            &root_title,
            &paths,
            &metadata_refs,
        );
        let identity_confidence = identity.confidence;
        let identity_evidence: Vec<String> = identity
            .evidence
            .iter()
            .map(|evidence| evidence.detail.clone())
            .collect();
        let title = identity.title.clone().unwrap_or(root_title);
        let root_confidence = if installation_root.contains("steamapps/common/")
            || !installation_root.contains('/')
        {
            Confidence::High
        } else {
            Confidence::Medium
        };

        let mut analyzed = Vec::with_capacity(drafts.len());
        for draft in drafts {
            let (mut role, mut evidence) = classify_role(&draft.relative_path, &installation_root);
            if let Some((metadata_role, metadata_evidence)) = metadata_role(&draft.metadata)
                && role.is_playable()
                && metadata_role.is_auxiliary()
            {
                role = metadata_role;
                evidence.push(metadata_evidence);
            }
            let stem = Path::new(&draft.relative_path)
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or(&draft.relative_path);
            let parent = Path::new(&draft.relative_path)
                .parent()
                .and_then(|parent| parent.to_str())
                .unwrap_or("");
            let wrapper = if parent == installation_root {
                wrapper_directory_match(stem, &installation_root, &all_paths)
            } else {
                None
            };
            if wrapper.is_some() && role.is_playable() {
                role = ExecutableRole::BootstrapLauncher;
                evidence.push(Evidence::positive(
                    "wrapper",
                    "Root executable matches a nested game directory",
                    5,
                ));
            }

            let mut name_match = stem_matches_installation(stem, &title, &draft.context)
                || draft
                    .metadata
                    .identity_names()
                    .iter()
                    .any(|name| stem_matches_installation(name, &title, &draft.context));
            if name_match {
                evidence.push(Evidence::positive("name", "Folder and file names agree", 4));
            }
            if draft
                .metadata
                .identity_names()
                .iter()
                .any(|name| stem_matches_installation(stem, name, ""))
            {
                name_match = true;
                evidence.push(Evidence::positive(
                    "metadata",
                    "Executable metadata agrees with its name",
                    3,
                ));
            }
            analyzed.push(AnalyzedDraft {
                draft,
                role,
                evidence,
                name_match,
                wrapper_match: wrapper,
            });
        }

        let playable_count = analyzed
            .iter()
            .filter(|draft| draft.role.is_playable())
            .count();
        let recommended_index = choose_recommended(&analyzed);
        let candidate_start = candidates.len();

        for (index, analyzed) in analyzed.into_iter().enumerate() {
            let recommended = recommended_index == Some(index);
            let auxiliary = analyzed.role.is_auxiliary();
            let selection_confidence = if auxiliary {
                Confidence::Low
            } else if (recommended && (analyzed.name_match || analyzed.wrapper_match.is_some()))
                || playable_count == 1
            {
                Confidence::High
            } else {
                Confidence::Medium
            };
            let launch_confidence = if auxiliary {
                Confidence::Low
            } else if recommended && selection_confidence == Confidence::High {
                Confidence::High
            } else {
                Confidence::Medium
            };
            let legacy_confidence = if auxiliary {
                Confidence::Low
            } else if recommended && selection_confidence == Confidence::High {
                Confidence::High
            } else {
                Confidence::Medium
            };

            let mut reasons = vec![kind_label(analyzed.draft.kind).to_owned()];
            if analyzed.role != ExecutableRole::GameBinary {
                reasons.push(analyzed.role.label().to_owned());
            }
            if engine != Engine::Unknown {
                reasons.push(format!("{} evidence", engine.label()));
            }
            for item in &analyzed.evidence {
                if item.detail != "Executable is a plausible game binary" {
                    reasons.push(item.detail.clone());
                }
            }
            if analyzed.name_match {
                reasons.push("Folder and file names agree".to_owned());
            }
            if playable_count > 1 && !analyzed.name_match {
                reasons.push(format!(
                    "One of {playable_count} plausible executables in this installation"
                ));
                reasons.push("Review the alternative executables".to_owned());
            }
            if recommended {
                reasons.push("Recommended launch target".to_owned());
            } else if auxiliary {
                reasons.push("Hidden from the default recommendation".to_owned());
            }
            deduplicate(&mut reasons);

            candidates.push(ScanCandidate {
                id: analyzed.draft.id,
                root_id: analyzed.draft.root_id,
                installation_id: installation_id.clone(),
                installation_root: installation_root.clone(),
                title: title.clone(),
                executable: analyzed.draft.executable,
                working_directory: analyzed.draft.working_directory,
                relative_path: analyzed.draft.relative_path,
                kind: analyzed.draft.kind,
                role: analyzed.role,
                engine,
                recommended,
                auxiliary,
                ignored: false,
                confidence: legacy_confidence,
                root_confidence,
                selection_confidence,
                identity_confidence,
                launch_confidence,
                evidence: analyzed.evidence,
                metadata: analyzed.draft.metadata,
                reasons,
                status: CandidateStatus::Discovered,
                launch_options: String::new(),
                compatibility_tool: None,
                manual: false,
            });
        }

        let group_candidates = &candidates[candidate_start..];
        let recommended_target = recommended_index
            .and_then(|index| group_candidates.get(index))
            .map(|candidate| candidate.id.clone());
        let targets = group_candidates
            .iter()
            .map(|candidate| candidate.id.clone())
            .collect();
        let launch_confidence = recommended_target
            .as_ref()
            .and_then(|id| {
                group_candidates
                    .iter()
                    .find(|candidate| &candidate.id == id)
                    .map(|candidate| candidate.launch_confidence)
            })
            .unwrap_or(Confidence::Unknown);
        installations.push(Installation {
            id: installation_id,
            root_id: group_candidates
                .first()
                .map(|candidate| candidate.root_id.clone())
                .unwrap_or_default(),
            root: installation_root,
            title,
            engine,
            root_confidence,
            identity_confidence,
            identity,
            launch_confidence,
            recommended_target,
            targets,
            evidence: std::iter::once(format!("{} executable(s)", group_candidates.len()))
                .chain(std::iter::once(engine.label().to_owned()))
                .chain(engine_evidence)
                .chain(identity_evidence)
                .collect(),
            provisional: true,
        });
    }

    candidates.sort_by(|left, right| {
        right
            .recommended
            .cmp(&left.recommended)
            .then_with(|| left.title.cmp(&right.title))
            .then_with(|| left.relative_path.cmp(&right.relative_path))
    });
    installations.sort_by(|left, right| left.title.cmp(&right.title));

    FinalizedDiscovery {
        candidates,
        installations,
    }
}

struct AnalyzedDraft {
    draft: CandidateDraft,
    role: ExecutableRole,
    evidence: Vec<Evidence>,
    name_match: bool,
    wrapper_match: Option<String>,
}

fn choose_recommended(drafts: &[AnalyzedDraft]) -> Option<usize> {
    drafts
        .iter()
        .enumerate()
        .filter(|(_, draft)| !draft.role.is_auxiliary())
        .max_by(|(left_index, left), (right_index, right)| {
            role_priority(left.role)
                .cmp(&role_priority(right.role))
                .then_with(|| left.name_match.cmp(&right.name_match))
                .then_with(|| {
                    left.wrapper_match
                        .is_some()
                        .cmp(&right.wrapper_match.is_some())
                })
                .then_with(|| right.draft.relative_path.cmp(&left.draft.relative_path))
                .then_with(|| right_index.cmp(left_index))
        })
        .map(|(index, _)| index)
}

fn metadata_role(
    metadata: &super::metadata::ExecutableMetadata,
) -> Option<(ExecutableRole, Evidence)> {
    let description = metadata.description_lower();
    if description.contains("uninstall") {
        return Some((
            ExecutableRole::Uninstaller,
            Evidence::negative("metadata", "Version metadata describes an uninstaller", 8),
        ));
    }
    if description.contains("crash") && description.contains("handler") {
        return Some((
            ExecutableRole::CrashReporter,
            Evidence::negative("metadata", "Version metadata describes a crash handler", 8),
        ));
    }
    if description.contains("installer") || description.contains("setup") {
        return Some((
            ExecutableRole::Installer,
            Evidence::negative("metadata", "Version metadata describes an installer", 8),
        ));
    }
    if description.contains("editor") {
        return Some((
            ExecutableRole::Editor,
            Evidence::negative("metadata", "Version metadata describes an editor", 6),
        ));
    }
    if description.contains("dedicated server") || description.ends_with(" server") {
        return Some((
            ExecutableRole::DedicatedServer,
            Evidence::negative(
                "metadata",
                "Version metadata describes a dedicated server",
                6,
            ),
        ));
    }
    if description.contains("updater") {
        return Some((
            ExecutableRole::Updater,
            Evidence::negative("metadata", "Version metadata describes an updater", 6),
        ));
    }
    None
}

fn role_priority(role: ExecutableRole) -> u8 {
    match role {
        ExecutableRole::BootstrapLauncher => 5,
        ExecutableRole::GameLauncher => 4,
        ExecutableRole::GameBinary => 3,
        ExecutableRole::AlternativeEdition => 2,
        ExecutableRole::Unknown => 1,
        _ => 0,
    }
}

fn kind_label(kind: ExecutableKind) -> &'static str {
    match kind {
        ExecutableKind::WindowsPe => "Windows PE executable",
        ExecutableKind::LinuxElf => "Linux ELF executable",
        ExecutableKind::AppImage => "Linux AppImage",
        ExecutableKind::Script => "Script launcher",
    }
}

fn deduplicate(reasons: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    reasons.retain(|reason| seen.insert(reason.clone()));
}
