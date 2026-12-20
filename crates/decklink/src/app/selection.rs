//! Selection-mode state and visible-id helpers.

use crate::app::AppState;
use crate::app::library_view::LibraryFilter;
use crate::discovery::candidate::CandidateStatus;

impl AppState {
    pub fn toggle_selection_mode(&mut self, tx: &mut rune::Tx) {
        self.selection_mode = !self.selection_mode;
        if !self.selection_mode {
            self.selected.clear();
            tx.return_focus("selection-toggle", true);
        }
    }

    pub fn toggle_selection(&mut self, id: &str) {
        if !self.selection_mode {
            return;
        }
        let selectable = self.library.as_ref().is_some_and(|library| {
            library.candidates.iter().any(|candidate| {
                candidate.id == id && candidate.status == CandidateStatus::Discovered
            })
        });
        if !selectable {
            return;
        }
        if !self.selected.insert(id.to_owned()) {
            self.selected.remove(id);
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    pub fn visible_selectable_ids(&self) -> Vec<String> {
        let groups = self.groups();
        groups
            .iter()
            .flat_map(|group| group.targets.iter())
            .filter(|candidate| candidate.status == CandidateStatus::Discovered)
            .map(|candidate| candidate.id.clone())
            .collect()
    }

    pub fn all_visible_selected(&self) -> bool {
        let ids = self.visible_selectable_ids();
        !ids.is_empty() && ids.iter().all(|id| self.selected.contains(id))
    }

    pub fn toggle_visible_selection(&mut self) {
        if !self.selection_mode {
            return;
        }
        let ids = self.visible_selectable_ids();
        if ids.is_empty() {
            return;
        }
        if self.all_visible_selected() {
            for id in ids {
                self.selected.remove(&id);
            }
        } else {
            self.selected.extend(ids);
        }
    }

    pub fn hidden_selected_count(&self) -> usize {
        if self.selected.is_empty() {
            return 0;
        }
        let groups = self.groups();
        let visible: std::collections::HashSet<&str> = groups
            .iter()
            .flat_map(|group| {
                std::iter::once(group.id.as_str())
                    .chain(group.targets.iter().map(|target| target.id.as_str()))
            })
            .collect();
        self.selected
            .iter()
            .filter(|id| !visible.contains(id.as_str()))
            .count()
    }

    pub fn show_all_selected(&mut self) {
        self.query = rune::TextEdit::new("");
        self.set_filter(LibraryFilter::All);
    }
}
