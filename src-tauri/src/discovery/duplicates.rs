//! Matches discovered launch targets against existing non-Steam shortcuts.
//!
//! A path match means the shortcut already exists. A name-only match is a
//! conflict that requires a different display title or an explicit update. The
//! matcher never removes a candidate and never writes to Steam.

use std::path::Path;

use serde::Serialize;

use crate::steam::targets::SteamShortcut;

use super::candidate::{CandidateStatus, ScanCandidate};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ShortcutMatchKind {
    Executable,
    Name,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutMatch {
    pub candidate_id: String,
    pub kind: ShortcutMatchKind,
    pub app_id: u32,
    pub app_name: String,
    pub executable: String,
    pub start_dir: String,
}

pub fn match_shortcuts(
    candidates: &mut [ScanCandidate],
    shortcuts: &[SteamShortcut],
) -> Vec<ShortcutMatch> {
    let mut matches = Vec::new();

    for candidate in candidates {
        if candidate.status != CandidateStatus::Discovered {
            continue;
        }

        let candidate_paths = [path_key(&candidate.id), path_key(&candidate.executable)];
        if let Some(shortcut) = shortcuts.iter().find(|shortcut| {
            let shortcut_path = path_key(&shortcut.executable);
            !shortcut_path.is_empty()
                && candidate_paths
                    .iter()
                    .any(|candidate_path| candidate_path == &shortcut_path)
        }) {
            candidate.status = CandidateStatus::InSteam;
            push_reason(
                candidate,
                format!(
                    "Already in Steam as {} (App ID {})",
                    shortcut.app_name, shortcut.app_id
                ),
            );
            matches.push(match_for(
                candidate,
                shortcut,
                ShortcutMatchKind::Executable,
            ));
            continue;
        }

        let candidate_name = normalized_name(&candidate.title);
        if candidate_name.is_empty() {
            continue;
        }
        if let Some(shortcut) = shortcuts
            .iter()
            .find(|shortcut| normalized_name(&shortcut.app_name) == candidate_name)
        {
            candidate.status = CandidateStatus::Conflict;
            push_reason(
                candidate,
                format!(
                    "A Steam shortcut already uses the name {}; choose another title or update the existing shortcut",
                    shortcut.app_name
                ),
            );
            matches.push(match_for(candidate, shortcut, ShortcutMatchKind::Name));
        }
    }

    matches
}

fn match_for(
    candidate: &ScanCandidate,
    shortcut: &SteamShortcut,
    kind: ShortcutMatchKind,
) -> ShortcutMatch {
    ShortcutMatch {
        candidate_id: candidate.id.clone(),
        kind,
        app_id: shortcut.app_id,
        app_name: shortcut.app_name.clone(),
        executable: shortcut.executable.clone(),
        start_dir: shortcut.start_dir.clone(),
    }
}

fn push_reason(candidate: &mut ScanCandidate, reason: String) {
    if !candidate.reasons.iter().any(|existing| existing == &reason) {
        candidate.reasons.push(reason);
    }
}

fn normalized_name(value: &str) -> String {
    value.trim().to_lowercase()
}

fn path_key(value: &str) -> String {
    let value = value.trim();
    let value = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(value);
    if value.is_empty() {
        return String::new();
    }

    if let Ok(canonical) = Path::new(value).canonicalize()
        && let Some(text) = canonical.to_str()
    {
        return text.to_owned();
    }

    if is_windows_path(value) {
        return value.replace('\\', "/").to_ascii_lowercase();
    }

    value.to_owned()
}

fn is_windows_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    (bytes.len() >= 2 && bytes[1] == b':') || value.starts_with("\\\\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::metadata::ExecutableMetadata;
    use crate::discovery::model::{Confidence, Engine, ExecutableRole};

    fn candidate(id: &str, title: &str, executable: &str) -> ScanCandidate {
        ScanCandidate {
            id: id.to_owned(),
            root_id: "/games".to_owned(),
            installation_id: "aster".to_owned(),
            installation_root: "/games/Aster".to_owned(),
            title: title.to_owned(),
            executable: executable.to_owned(),
            working_directory: "/games/Aster".to_owned(),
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
            reasons: Vec::new(),
            status: CandidateStatus::Discovered,
            launch_options: String::new(),
            compatibility_tool: None,
            manual: false,
        }
    }

    fn shortcut(app_id: u32, name: &str, executable: &str) -> SteamShortcut {
        SteamShortcut {
            app_id,
            app_name: name.to_owned(),
            executable: executable.to_owned(),
            start_dir: "/games/Aster".to_owned(),
            launch_options: String::new(),
        }
    }

    #[test]
    fn marks_an_existing_executable_in_steam() {
        let mut candidates = vec![candidate(
            "/games/Aster/Aster.exe",
            "Aster",
            "/games/Aster/Aster.exe",
        )];

        let matches = match_shortcuts(
            &mut candidates,
            &[shortcut(7, "Aster", "\"/games/Aster/Aster.exe\"")],
        );

        assert_eq!(candidates[0].status, CandidateStatus::InSteam);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].kind, ShortcutMatchKind::Executable);
        assert_eq!(matches[0].app_id, 7);
        assert!(
            candidates[0]
                .reasons
                .iter()
                .any(|reason| reason.contains("Already in Steam"))
        );
    }

    #[test]
    fn marks_a_name_only_match_as_a_conflict() {
        let mut candidates = vec![candidate(
            "/games/Aster/Aster.exe",
            "Aster",
            "/games/Aster/Aster.exe",
        )];

        let matches = match_shortcuts(
            &mut candidates,
            &[shortcut(7, "aster", "/games/Other/Other.exe")],
        );

        assert_eq!(candidates[0].status, CandidateStatus::Conflict);
        assert_eq!(matches[0].kind, ShortcutMatchKind::Name);
        assert!(
            candidates[0]
                .reasons
                .iter()
                .any(|reason| reason.contains("already uses the name"))
        );
    }

    #[test]
    fn does_not_replace_unavailable_status() {
        let mut unavailable =
            candidate("/games/Aster/Aster.exe", "Aster", "/games/Aster/Aster.exe");
        unavailable.status = CandidateStatus::Unavailable;

        let matches = match_shortcuts(
            &mut [unavailable],
            &[shortcut(7, "Aster", "/games/Aster/Aster.exe")],
        );

        assert!(matches.is_empty());
    }

    #[test]
    fn normalises_windows_separators_and_case() {
        let mut candidates = vec![candidate(
            "C:/Games/Aster/Aster.exe",
            "Aster",
            "C:\\Games\\Aster\\Aster.exe",
        )];

        let matches = match_shortcuts(
            &mut candidates,
            &[shortcut(7, "Aster", "c:\\games\\aster\\aster.exe")],
        );

        assert_eq!(candidates[0].status, CandidateStatus::InSteam);
        assert_eq!(matches.len(), 1);
    }
}
