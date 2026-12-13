//! Overlay precedence and Escape handling.
//!
//! Feature states still own their content and close paths. This module owns only
//! which overlay is on top, so adding a dialog does not require editing every
//! other dialog's guard.

use rune::Tx;

use crate::app::AppState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    BulkArtwork,
    BatchImport,
    Import,
    ArtworkPicker,
    SteamMatch,
    SavedArtwork,
    Inspector,
    Report,
}

pub fn top(state: &AppState) -> Option<Overlay> {
    if state.bulk_artwork.open {
        Some(Overlay::BulkArtwork)
    } else if state.batch.open {
        Some(Overlay::BatchImport)
    } else if state.import.open {
        Some(Overlay::Import)
    } else if state.artwork_ui.picker.is_some() {
        Some(Overlay::ArtworkPicker)
    } else if state.artwork_ui.match_dialog.is_some() {
        Some(Overlay::SteamMatch)
    } else if state.artwork_ui.saved_dialog_open {
        Some(Overlay::SavedArtwork)
    } else if state.inspector.is_open() {
        Some(Overlay::Inspector)
    } else if state.report.open {
        Some(Overlay::Report)
    } else {
        None
    }
}

impl Overlay {
    /// Shared open gates. Feature-specific target validation stays in the open
    /// method, but concurrent overlays and dirty drafts are decided here.
    pub fn can_open(self, state: &AppState) -> bool {
        match self {
            Self::BulkArtwork => {
                !(state.bulk_artwork.open
                    || state.batch.open
                    || state.import.open
                    || state.report.open
                    || state.inspector.saving
                    || state.artwork_ui.busy())
            }
            Self::BatchImport => {
                !(state.batch.open
                    || state.import.open
                    || state.report.open
                    || state.inspector.saving
                    || state.inspector_dirty())
            }
            Self::Import => {
                !(state.import.open || state.inspector.saving || state.inspector_dirty())
            }
            Self::ArtworkPicker => {
                !(state.artwork_ui.picker.is_some() || state.artwork_ui.official_busy)
            }
            Self::Inspector | Self::Report | Self::SteamMatch | Self::SavedArtwork => true,
        }
    }

    /// Whether the close path may run now. Busy work keeps its overlay open;
    /// Escape is still consumed so it cannot leak into the screen behind it.
    pub fn can_close(self, state: &AppState) -> bool {
        match self {
            Self::BulkArtwork => !state.bulk_artwork.running,
            Self::BatchImport => !state.batch.busy(),
            Self::Import => !state.import.busy(),
            Self::ArtworkPicker => {
                state
                    .artwork_ui
                    .picker
                    .as_ref()
                    .is_none_or(|picker| !picker.saving)
                    && !state.artwork_ui.delete_busy
            }
            Self::SteamMatch => !state.artwork_ui.match_busy,
            Self::SavedArtwork | Self::Report => true,
            Self::Inspector => {
                !(state.inspector.saving
                    || state.inspector.removing_manual
                    || state.import.running
                    || state.artwork_ui.busy())
            }
        }
    }
}

impl AppState {
    pub fn top_overlay(&self) -> Option<Overlay> {
        top(self)
    }

    pub fn can_close_overlay(&self, overlay: Overlay) -> bool {
        overlay.can_close(self)
    }

    pub fn can_open_overlay(&self, overlay: Overlay) -> bool {
        overlay.can_open(self)
    }

    /// Handles Escape in one place: an open popup menu first, then the top
    /// overlay, then selection mode. Menus stay a separate host because they
    /// resolve through `Tx`.
    pub fn handle_escape(&mut self, tx: &mut Tx) -> bool {
        if self.menu.request.is_some() {
            self.menu.close();
            tx.resolve_popup_menu(None);
            return true;
        }
        self.close_top_overlay(tx)
    }

    /// Closes the top overlay, then selection mode. Returns whether Escape was
    /// consumed.
    pub fn close_top_overlay(&mut self, tx: &mut Tx) -> bool {
        let Some(overlay) = self.top_overlay() else {
            if self.selection_mode {
                self.toggle_selection_mode(tx);
                return true;
            }
            return false;
        };
        if !self.can_close_overlay(overlay) {
            return true;
        }
        match overlay {
            Overlay::BulkArtwork => self.close_bulk_artwork(tx),
            Overlay::BatchImport => self.close_batch_import(tx),
            Overlay::Import => self.close_import_review(tx),
            Overlay::ArtworkPicker => self.close_artwork_picker(tx),
            Overlay::SteamMatch => self.close_steam_match_dialog(tx),
            Overlay::SavedArtwork => self.close_saved_artwork(tx),
            Overlay::Inspector => self.request_close_inspector(),
            Overlay::Report => self.close_report(tx),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_precedence_puts_blocking_work_above_the_inspector() {
        let mut state = AppState::default();
        assert_eq!(state.top_overlay(), None);
        state.report.open = true;
        assert_eq!(state.top_overlay(), Some(Overlay::Report));
        state.inspector.candidate_id = Some("/games/Aster/Aster.exe".to_owned());
        assert_eq!(state.top_overlay(), Some(Overlay::Inspector));
        state.bulk_artwork.open = true;
        assert_eq!(state.top_overlay(), Some(Overlay::BulkArtwork));
        state.bulk_artwork.open = false;
        state.batch.open = true;
        assert_eq!(state.top_overlay(), Some(Overlay::BatchImport));
        state.batch.open = false;
        state.import.open = true;
        assert_eq!(state.top_overlay(), Some(Overlay::Import));
    }

    #[test]
    fn busy_work_blocks_its_close_path() {
        let mut state = AppState::default();
        state.bulk_artwork.open = true;
        state.bulk_artwork.running = true;
        assert!(!state.can_close_overlay(Overlay::BulkArtwork));
        state.bulk_artwork.running = false;
        assert!(state.can_close_overlay(Overlay::BulkArtwork));

        state.import.open = true;
        state.import.running = true;
        assert!(!state.can_close_overlay(Overlay::Import));
        state.inspector.candidate_id = Some("/games/Aster/Aster.exe".to_owned());
        assert!(!state.can_close_overlay(Overlay::Inspector));
        state.import.running = false;
        assert!(state.can_close_overlay(Overlay::Import));
        assert!(state.can_close_overlay(Overlay::Inspector));

        state.artwork_ui.official_busy = true;
        assert!(!state.can_close_overlay(Overlay::Inspector));
        state.artwork_ui.official_busy = false;
        assert!(state.can_close_overlay(Overlay::Inspector));
    }
}
