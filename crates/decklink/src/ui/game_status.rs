use rune::Color;

use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::ui::theme::Theme;

/// The single status colour and label for a candidate.
pub struct GameStatus {
    pub color: Color,
    pub label: &'static str,
}

pub fn candidate(candidate: &ScanCandidate, t: &Theme) -> GameStatus {
    match candidate.status {
        CandidateStatus::Discovered => GameStatus {
            color: t.fg_muted,
            label: "Not imported",
        },
        CandidateStatus::InSteam => GameStatus {
            color: t.success,
            label: "In Steam",
        },
        CandidateStatus::Conflict => GameStatus {
            color: t.warning,
            label: "Steam name conflict",
        },
        CandidateStatus::Unavailable => GameStatus {
            color: t.danger,
            label: "Executable unavailable",
        },
    }
}
