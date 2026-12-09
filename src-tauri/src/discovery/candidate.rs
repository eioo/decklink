//! Ranking and presentation of discovered installations and launch targets.
//!
//! Heuristics only suggest a recommended target and confidence. They never
//! discard a valid executable and never decide an import automatically.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::executable::ExecutableKind;
use super::grouping;
pub use super::model::Confidence;
use super::model::{Engine, Evidence, ExecutableRole, Installation};
use super::roles::{
    classify_role, clean_title, detect_engine, stem_matches_installation, wrapper_directory_match,
};

const GENERIC_DIRECTORIES: &[&str] = &[
    "bin",
    "binaries",
    "game",
    "games",
    "linux",
    "linux64",
    "windows",
    "win64",
    "win32",
    "x64",
    "x86",
    "data",
    "build",
    "release",
    "debug",
    "support",
    "tools",
    "redist",
    "_commonredist",
    "installer",
    "installers",
    "__installer",
    "crashpad",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CandidateStatus {
    Discovered,
    InSteam,
    Conflict,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanCandidate {
    /// Canonical executable path. Stable identity for comparisons.
    pub id: String,
    pub root_id: String,
    pub installation_id: String,
    pub installation_root: String,
    pub title: String,
    pub executable: String,
    pub working_directory: String,
    pub relative_path: String,
    pub kind: ExecutableKind,
    pub role: ExecutableRole,
    pub engine: Engine,
    pub recommended: bool,
    pub auxiliary: bool,
    pub confidence: Confidence,
    pub root_confidence: Confidence,
    pub selection_confidence: Confidence,
    pub identity_confidence: Confidence,
    pub launch_confidence: Confidence,
    pub evidence: Vec<Evidence>,
    pub reasons: Vec<String>,
    pub status: CandidateStatus,
    pub launch_options: String,
    pub compatibility_tool: Option<String>,
    pub manual: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct CandidateDraft {
    pub id: String,
    pub root_id: String,
    pub title: String,
    pub executable: String,
    pub working_directory: String,
    pub relative_path: String,
    pub kind: ExecutableKind,
    pub context: String,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct FinalizedDiscovery {
    pub candidates: Vec<ScanCandidate>,
    pub installations: Vec<Installation>,
}

/// Builds a draft from a validated executable path. All paths must already be
/// UTF-8; callers report unsupported paths separately.
pub(crate) fn build_draft(
    root_id: &str,
    root: &Path,
    executable: &Path,
    canonical: &Path,
    relative_path: &str,
    kind: ExecutableKind,
) -> Option<CandidateDraft> {
    let file_name = executable.file_name()?.to_str()?;
    let stem = executable.file_stem()?.to_str()?;
    let working_directory = executable.parent()?;
    let working_directory_text = working_directory.to_str()?.to_owned();
    let executable_text = executable.to_str()?.to_owned();
    let id = canonical.to_str()?.to_owned();
    let context = nearest_named_folder(working_directory, root).unwrap_or_default();
    let title = if context.is_empty() {
        clean_title(stem)
    } else {
        clean_title(&context)
    };

    if file_name.is_empty() {
        return None;
    }

    Some(CandidateDraft {
        id,
        root_id: root_id.to_owned(),
        title,
        executable: executable_text,
        working_directory: working_directory_text,
        relative_path: relative_path.to_owned(),
        kind,
        context,
    })
}

/// Groups drafts by physical installation, assigns roles and independent
/// confidence dimensions, and selects one recommended target per installation.
pub(crate) fn finalize(drafts: Vec<CandidateDraft>) -> FinalizedDiscovery {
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
        let title = grouping::root_title(&installation_root, clean_title);
        let paths: Vec<String> = drafts
            .iter()
            .map(|draft| draft.relative_path.clone())
            .collect();
        let engine = detect_engine(&paths);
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

            let name_match = stem_matches_installation(stem, &title, &draft.context);
            if name_match {
                evidence.push(Evidence::positive("name", "Folder and file names agree", 4));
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
            } else if recommended && (analyzed.name_match || analyzed.wrapper_match.is_some()) {
                Confidence::High
            } else if playable_count == 1 {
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
                confidence: legacy_confidence,
                root_confidence,
                selection_confidence,
                identity_confidence: Confidence::Unknown,
                launch_confidence,
                evidence: analyzed.evidence,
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
            identity_confidence: Confidence::Unknown,
            launch_confidence,
            recommended_target,
            targets,
            evidence: vec![
                format!("{} executable(s)", group_candidates.len()),
                engine.label().to_owned(),
            ],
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
    }
}

fn nearest_named_folder(start: &Path, root: &Path) -> Option<String> {
    let mut current = Some(start);

    while let Some(directory) = current {
        if directory == root {
            break;
        }

        if let Some(name) = directory.file_name().and_then(|name| name.to_str())
            && !is_generic_directory(name)
        {
            return Some(name.to_owned());
        }

        current = directory.parent();
    }

    None
}

fn is_generic_directory(name: &str) -> bool {
    let normalized = normalize(name);
    GENERIC_DIRECTORIES
        .iter()
        .any(|candidate| normalize(candidate) == normalized)
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn deduplicate(reasons: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    reasons.retain(|reason| seen.insert(reason.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(path: &str, relative: &str, root: &Path) -> CandidateDraft {
        build_draft(
            "/games",
            root,
            Path::new(path),
            Path::new(path),
            relative,
            ExecutableKind::LinuxElf,
        )
        .expect("draft")
    }

    fn finalize_paths(paths: &[&str]) -> FinalizedDiscovery {
        let root = Path::new("/games");
        finalize(
            paths
                .iter()
                .map(|path| draft(&format!("/games/{path}"), path, root))
                .collect(),
        )
    }

    #[test]
    fn suggests_titles_from_folders_and_file_names() {
        let result = finalize_paths(&[
            "Aster/Aster.exe",
            "Velvet Comet/VelvetComet",
            "Orbital Orchard/Game/orbitalorchard.exe",
        ]);

        assert!(
            result
                .candidates
                .iter()
                .any(|candidate| candidate.title == "Aster")
        );
        assert!(
            result
                .candidates
                .iter()
                .any(|candidate| candidate.title == "Velvet Comet")
        );
        assert!(
            result
                .candidates
                .iter()
                .any(|candidate| candidate.title == "Orbital Orchard")
        );
    }

    #[test]
    fn ranks_helper_executables_auxiliary_without_discarding_them() {
        let result = finalize_paths(&[
            "Aster/Aster.exe",
            "Aster/unins000.exe",
            "Aster/redist/vc_redist.x64.exe",
        ]);

        assert_eq!(result.candidates.len(), 3);
        assert!(
            result
                .candidates
                .iter()
                .any(|candidate| candidate.relative_path == "Aster/Aster.exe"
                    && candidate.recommended)
        );
        assert!(
            result
                .candidates
                .iter()
                .filter(|candidate| candidate.auxiliary)
                .count()
                >= 2
        );
    }

    #[test]
    fn keeps_alternatives_and_downgrades_ambiguous_choices() {
        let result = finalize_paths(&["Quest/quest.exe", "Quest/other.exe"]);

        assert_eq!(result.candidates.len(), 2);
        assert_eq!(
            result
                .candidates
                .iter()
                .filter(|candidate| candidate.recommended)
                .count(),
            1
        );
        assert!(result.candidates.iter().any(|candidate| {
            candidate.reasons.iter().any(|reason| {
                reason.contains("Alternative executable")
                    || reason.contains("plausible executables")
            })
        }));
        assert!(
            result
                .candidates
                .iter()
                .any(|candidate| candidate.confidence == Confidence::Medium)
        );
    }

    #[test]
    fn detects_wrapper_launchers_and_keeps_the_inner_binary() {
        let result =
            finalize_paths(&["Obra Dinn/ObraDinn.exe", "Obra Dinn/Obra Dinn/ObraDinn.exe"]);

        assert_eq!(result.installations.len(), 1);
        assert!(
            result
                .candidates
                .iter()
                .any(
                    |candidate| candidate.relative_path == "Obra Dinn/ObraDinn.exe"
                        && candidate.role == ExecutableRole::BootstrapLauncher
                        && candidate.recommended
                )
        );
        assert!(
            result
                .candidates
                .iter()
                .any(|candidate| candidate.relative_path == "Obra Dinn/Obra Dinn/ObraDinn.exe")
        );
    }

    #[test]
    fn groups_steamapps_wrappers_under_the_game_directory() {
        let result = finalize_paths(&[
            "Wrapper/steamapps/common/Game/Game.exe",
            "Wrapper/steamapps/common/Game/UnityCrashHandler64.exe",
        ]);

        assert_eq!(result.installations.len(), 1);
        assert_eq!(
            result.installations[0].root,
            "Wrapper/steamapps/common/Game"
        );
        assert_eq!(result.installations[0].engine, Engine::Unity);
    }
}
