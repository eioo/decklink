//! Ranking and presentation of discovered executables.
//!
//! Heuristics only suggest a title and confidence. They never discard a valid
//! executable and never decide an import automatically.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::executable::ExecutableKind;

const HELPER_STEM_TOKENS: &[&str] = &[
    "setup",
    "install",
    "uninstall",
    "unins",
    "redist",
    "vcredist",
    "dxsetup",
    "directx",
    "crashreport",
    "crashpad",
    "updater",
    "update",
    "benchmark",
    "repair",
];

const HELPER_DIRECTORIES: &[&str] = &[
    "redist",
    "_commonredist",
    "installer",
    "installers",
    "__installer",
    "support",
    "crashpad",
    "dxsetup",
];

const GENERIC_STEMS: &[&str] = &[
    "game",
    "start",
    "run",
    "launch",
    "launcher",
    "play",
    "main",
    "app",
    "application",
    "client",
    "bin",
    "binary",
    "index",
];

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
pub enum Confidence {
    High,
    Medium,
    Low,
}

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
    pub title: String,
    pub executable: String,
    pub working_directory: String,
    pub relative_path: String,
    pub kind: ExecutableKind,
    pub confidence: Confidence,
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
    pub name_match: bool,
    pub helper_match: Option<&'static str>,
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

    let context = nearest_named_folder(working_directory, root);
    let name_match = context
        .as_deref()
        .is_some_and(|folder| normalize(folder) == normalize(stem) && !normalize(stem).is_empty());
    let title = suggested_title(stem, context.as_deref(), name_match);
    let helper_match = helper_match(stem, relative_path);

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
        name_match,
        helper_match,
    })
}

/// Groups drafts by working directory and assigns confidence. Every valid
/// executable is retained so users can choose an alternative.
pub(crate) fn finalize(drafts: Vec<CandidateDraft>) -> Vec<ScanCandidate> {
    let mut groups: BTreeMap<String, Vec<CandidateDraft>> = BTreeMap::new();
    for draft in drafts {
        groups
            .entry(draft.working_directory.clone())
            .or_default()
            .push(draft);
    }

    let mut candidates = Vec::new();

    for (_, drafts) in groups {
        let plausible = drafts
            .iter()
            .filter(|draft| draft.helper_match.is_none())
            .count();

        for draft in drafts {
            let mut reasons = vec![kind_label(draft.kind).to_owned()];
            let confidence = if let Some(token) = draft.helper_match {
                reasons.push(format!(
                    "Name suggests an installer, updater or redistributable ({token})"
                ));
                Confidence::Low
            } else {
                if draft.name_match {
                    reasons.push("Folder and file names agree".to_owned());
                } else if plausible > 1 {
                    reasons.push(format!(
                        "One of {plausible} plausible executables in this folder"
                    ));
                    reasons.push("Review the alternative executables".to_owned());
                }

                if plausible == 1 || draft.name_match {
                    Confidence::High
                } else {
                    Confidence::Medium
                }
            };

            if plausible > 1 && draft.helper_match.is_none() && !draft.name_match {
                reasons.push("Alternative executable in the same folder".to_owned());
            }

            let mut seen = std::collections::HashSet::new();
            reasons.retain(|reason| seen.insert(reason.clone()));

            candidates.push(ScanCandidate {
                id: draft.id,
                root_id: draft.root_id,
                title: draft.title,
                executable: draft.executable,
                working_directory: draft.working_directory,
                relative_path: draft.relative_path,
                kind: draft.kind,
                confidence,
                reasons,
                status: CandidateStatus::Discovered,
                launch_options: String::new(),
                compatibility_tool: None,
                manual: false,
            });
        }
    }

    candidates.sort_by(|left, right| {
        left.executable
            .cmp(&right.executable)
            .then_with(|| left.title.cmp(&right.title))
    });
    candidates
}

fn kind_label(kind: ExecutableKind) -> &'static str {
    match kind {
        ExecutableKind::WindowsPe => "Windows PE executable",
        ExecutableKind::LinuxElf => "Linux ELF executable",
    }
}

fn helper_match(stem: &str, relative_path: &str) -> Option<&'static str> {
    let stem_lower = stem.to_ascii_lowercase();
    if let Some(token) = HELPER_STEM_TOKENS
        .iter()
        .find(|token| stem_lower.contains(**token))
    {
        return Some(token);
    }

    let parent = Path::new(relative_path).parent()?;
    parent.components().find_map(|component| {
        let name = component.as_os_str().to_str()?.to_ascii_lowercase();
        HELPER_DIRECTORIES
            .iter()
            .find(|token| name == **token)
            .copied()
    })
}

fn suggested_title(stem: &str, context: Option<&str>, name_match: bool) -> String {
    if let Some(context) = context
        && (name_match || is_generic_stem(stem))
    {
        return humanize(context);
    }

    humanize(stem)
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

fn is_generic_stem(stem: &str) -> bool {
    let normalized = normalize(stem);
    GENERIC_STEMS
        .iter()
        .any(|candidate| normalize(candidate) == normalized)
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

fn humanize(value: &str) -> String {
    let mut spaced = String::with_capacity(value.len() + 4);
    let mut previous: Option<char> = None;

    for character in value.chars() {
        if character == '_' || character == '-' {
            if !spaced.ends_with(' ') {
                spaced.push(' ');
            }
            previous = Some(' ');
            continue;
        }

        if character.is_uppercase()
            && previous.is_some_and(|previous| previous.is_lowercase())
            && !spaced.ends_with(' ')
        {
            spaced.push(' ');
        }

        spaced.push(character);
        previous = Some(character);
    }

    let mut words = spaced.split_whitespace();
    let Some(first) = words.next() else {
        return value.to_owned();
    };

    let mut title = String::with_capacity(spaced.len());
    let mut first_characters = first.chars();
    if let Some(first_character) = first_characters.next() {
        title.extend(first_character.to_uppercase());
        title.push_str(first_characters.as_str());
    }
    for word in words {
        title.push(' ');
        title.push_str(word);
    }
    title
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

    #[test]
    fn suggests_titles_from_folders_and_file_names() {
        let root = Path::new("/games");

        assert_eq!(
            draft("/games/Aster/Aster.exe", "Aster/Aster.exe", root).title,
            "Aster"
        );
        assert_eq!(
            draft(
                "/games/Velvet Comet/VelvetComet",
                "Velvet Comet/VelvetComet",
                root
            )
            .title,
            "Velvet Comet"
        );
        assert_eq!(
            draft(
                "/games/Orbital Orchard/Game/orbitalorchard.exe",
                "Orbital Orchard/Game/orbitalorchard.exe",
                root
            )
            .title,
            "Orbital Orchard"
        );
    }

    #[test]
    fn ranks_helper_executables_low_without_discarding_them() {
        let root = Path::new("/games");
        let candidates = finalize(vec![
            draft("/games/Aster/Aster.exe", "Aster/Aster.exe", root),
            draft("/games/Aster/unins000.exe", "Aster/unins000.exe", root),
            draft(
                "/games/Aster/redist/vc_redist.x64.exe",
                "Aster/redist/vc_redist.x64.exe",
                root,
            ),
        ]);

        assert_eq!(candidates.len(), 3);
        assert_eq!(candidates[0].confidence, Confidence::High);
        assert!(
            candidates
                .iter()
                .filter(|candidate| candidate.confidence == Confidence::Low)
                .count()
                >= 2
        );
    }

    #[test]
    fn keeps_alternatives_and_downgrades_ambiguous_choices() {
        let root = Path::new("/games");
        let candidates = finalize(vec![
            draft("/games/Quest/quest.exe", "Quest/quest.exe", root),
            draft("/games/Quest/other.exe", "Quest/other.exe", root),
        ]);

        assert_eq!(candidates.len(), 2);
        assert!(
            candidates
                .iter()
                .all(|candidate| candidate.confidence == Confidence::High
                    || candidate.confidence == Confidence::Medium)
        );
        assert!(candidates.iter().any(|candidate| {
            candidate
                .reasons
                .iter()
                .any(|reason| reason.contains("Alternative executable"))
        }));
        assert!(
            candidates
                .iter()
                .any(|candidate| candidate.confidence == Confidence::Medium)
        );
    }

    #[test]
    fn humanizes_separators_and_camel_case() {
        assert_eq!(humanize("Copper_Armada"), "Copper Armada");
        assert_eq!(humanize("VelvetComet"), "Velvet Comet");
        assert_eq!(humanize("orbitalorchard"), "Eldenring");
    }
}
