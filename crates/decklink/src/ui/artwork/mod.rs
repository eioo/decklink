//! Artwork dialog composition.
//!
//! Feature modules render the dialogs; this layer owns their stacking order
//! and the bulk dialog entry point used by the library overlay host.

mod bulk;
mod match_dialog;
mod picker;
mod saved;

use rune::El;

use crate::app::AppState;
use crate::ui::theme::Theme;

pub fn bulk_dialog(s: &AppState, t: &Theme, height: f32) -> Option<El> {
    bulk::dialog(s, t, height)
}

pub fn dialogs(s: &AppState, t: &Theme, height: f32) -> Vec<El> {
    let mut dialogs = Vec::new();
    if s.artwork_ui.saved_dialog_open
        && let Some(dialog) = saved::view(s, t, height)
    {
        dialogs.push(dialog);
    }
    if let Some(dialog) = match_dialog::view(s, t) {
        dialogs.push(dialog);
    }
    if let Some(dialog) = picker::view(s, t, height) {
        dialogs.push(dialog);
    }
    dialogs
}
