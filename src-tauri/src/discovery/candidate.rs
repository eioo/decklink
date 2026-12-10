//! Ranking and presentation of discovered installations and launch targets.
//!
//! Heuristics only suggest a recommended target and confidence. They never
//! discard a valid executable and never decide an import automatically.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::executable::ExecutableKind;
pub(crate) use super::finalize::finalize;
use super::metadata::ExecutableMetadata;
pub use super::model::Confidence;
use super::model::{Engine, Evidence, ExecutableRole, Installation};
use super::roles::clean_title;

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
    #[serde(default)]
    pub ignored: bool,
    pub root_confidence: Confidence,
    pub selection_confidence: Confidence,
    pub identity_confidence: Confidence,
    pub launch_confidence: Confidence,
    pub evidence: Vec<Evidence>,
    pub metadata: ExecutableMetadata,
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
    pub root_path: String,
    pub metadata: ExecutableMetadata,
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
    metadata: ExecutableMetadata,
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
        root_path: root.to_str()?.to_owned(),
        metadata,
    })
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
            ExecutableMetadata::default(),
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
            &crate::discovery::layout::LayoutIndex::default(),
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
                .any(|candidate| candidate.selection_confidence == Confidence::Medium)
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
    fn serializes_only_the_retained_confidence_fields() {
        let result = finalize_paths(&["Aster/Aster.exe", "Aster/unins000.exe"]);
        let recommended = result
            .candidates
            .iter()
            .find(|candidate| candidate.recommended)
            .expect("recommended candidate");
        let recommended_json =
            serde_json::to_value(recommended).expect("serialize recommended candidate");
        let recommended_object = recommended_json.as_object().expect("candidate object");

        assert!(!recommended_object.contains_key("confidence"));
        assert_eq!(recommended_json["selectionConfidence"], "high");
        assert_eq!(recommended_json["launchConfidence"], "high");
        assert_eq!(recommended_json["rootConfidence"], "high");
        assert_eq!(recommended_json["identityConfidence"], "unknown");
        assert_eq!(
            result.installations[0].recommended_target.as_deref(),
            Some(recommended.id.as_str())
        );

        let auxiliary = result
            .candidates
            .iter()
            .find(|candidate| candidate.auxiliary)
            .expect("auxiliary candidate");
        let auxiliary_json =
            serde_json::to_value(auxiliary).expect("serialize auxiliary candidate");

        assert!(
            !auxiliary_json
                .as_object()
                .expect("candidate object")
                .contains_key("confidence")
        );
        assert_eq!(auxiliary_json["selectionConfidence"], "low");
        assert_eq!(auxiliary_json["launchConfidence"], "low");
        assert_eq!(auxiliary_json["recommended"], false);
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
