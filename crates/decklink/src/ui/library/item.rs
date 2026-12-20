use crate::app::AppState;
use crate::app::library_view::LibraryGroup;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::ui::game_status::{self, GameStatus};
use crate::ui::theme::Theme;

/// The selection/status fields shared by grid cards and list rows.
pub(super) struct GameItem<'a> {
    pub target: &'a ScanCandidate,
    pub selected: bool,
    pub selectable: bool,
    pub active: bool,
    pub status: GameStatus,
}

pub(super) fn project<'a>(s: &AppState, t: &Theme, group: &'a LibraryGroup) -> GameItem<'a> {
    let target = &group.target;
    let selected = s.selected.contains(&target.id);
    let selectable = target.status == CandidateStatus::Discovered;
    let matched = s.library.as_ref().and_then(|library| {
        library
            .shortcut_matches
            .iter()
            .find(|matched| matched.candidate_id == target.id)
    });
    GameItem {
        target,
        selected,
        selectable,
        active: s.selection_mode && selectable,
        status: game_status::candidate(target, matched, t),
    }
}
