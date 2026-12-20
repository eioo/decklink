use rune::{Color, El, row};

use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::discovery::duplicates::{ShortcutMatch, ShortcutMatchKind};
use crate::ui::components::status_badge;
use crate::ui::theme::Theme;

/// One status dot and label.
pub struct StatusLabel {
    pub color: Color,
    pub label: &'static str,
}

/// The status labels for a candidate, including a sync warning beside `In Steam`.
pub struct GameStatus {
    pub color: Color,
    pub label: &'static str,
    pub sync: Option<StatusLabel>,
}

pub fn candidate(
    candidate: &ScanCandidate,
    matched: Option<&ShortcutMatch>,
    t: &Theme,
) -> GameStatus {
    let (color, label) = match candidate.status {
        CandidateStatus::Discovered => (t.fg_muted, "Not imported"),
        CandidateStatus::InSteam => (t.success, "In Steam"),
        CandidateStatus::Conflict => (t.warning, "Steam name conflict"),
        CandidateStatus::Unavailable => (t.danger, "Executable unavailable"),
    };
    let needs_sync = candidate.status == CandidateStatus::InSteam
        && matched.is_some_and(|matched| {
            matched.kind == ShortcutMatchKind::Executable && matched.needs_sync
        });
    GameStatus {
        color,
        label,
        sync: needs_sync.then_some(StatusLabel {
            color: t.warning,
            label: "Needs sync",
        }),
    }
}

pub fn view(status: &GameStatus) -> El {
    let mut line = row()
        .gap(8.0)
        .center_y()
        .child(status_badge(status.color, status.label));
    if let Some(sync) = &status.sync {
        line = line.child(status_badge(sync.color, sync.label));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::duplicates::ShortcutMatchKind;
    use crate::discovery::executable::ExecutableKind;
    use crate::discovery::metadata::ExecutableMetadata;
    use crate::discovery::model::{Confidence, Engine, ExecutableRole};

    fn scan_candidate(status: CandidateStatus) -> ScanCandidate {
        ScanCandidate {
            id: "/games/Aster/Aster.exe".to_owned(),
            root_id: "/games".to_owned(),
            installation_id: "/games/Aster".to_owned(),
            installation_root: "/games/Aster".to_owned(),
            title: "Aster".to_owned(),
            executable: "/games/Aster/Aster.exe".to_owned(),
            working_directory: "/games/Aster".to_owned(),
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
            reasons: Vec::new(),
            status,
            launch_options: String::new(),
            compatibility_tool: None,
            manual: false,
        }
    }

    fn matched(needs_sync: bool) -> ShortcutMatch {
        ShortcutMatch {
            candidate_id: "/games/Aster/Aster.exe".to_owned(),
            kind: ShortcutMatchKind::Executable,
            app_id: 7,
            app_name: "Aster".to_owned(),
            executable: "/games/Aster/Aster.exe".to_owned(),
            start_dir: "/games/Aster".to_owned(),
            launch_options: String::new(),
            compatibility_tool: None,
            needs_sync,
        }
    }

    #[test]
    fn adds_needs_sync_beside_in_steam_only_when_matched_and_changed() {
        let theme = Theme::dark();
        let synced = scan_candidate(CandidateStatus::InSteam);
        let status = candidate(&synced, Some(&matched(false)), &theme);
        assert_eq!(status.label, "In Steam");
        assert!(status.sync.is_none());

        let status = candidate(&synced, Some(&matched(true)), &theme);
        assert_eq!(status.label, "In Steam");
        assert_eq!(status.color, theme.success);
        let sync = status.sync.expect("sync label");
        assert_eq!(sync.label, "Needs sync");
        assert_eq!(sync.color, theme.warning);

        let conflict = scan_candidate(CandidateStatus::Conflict);
        assert!(
            candidate(&conflict, Some(&matched(true)), &theme)
                .sync
                .is_none()
        );
        assert!(
            candidate(&scan_candidate(CandidateStatus::Discovered), None, &theme)
                .sync
                .is_none()
        );
    }
}
