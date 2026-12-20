//! Manual executable panel polling.

use crate::app::AppState;

pub(super) fn poll(s: &mut AppState) -> bool {
    if !s.settings.manual.poll() {
        return false;
    }
    if s.settings.manual.error().is_none()
        && let Some(library) = s.settings.manual.value().cloned()
    {
        s.set_library(library);
        s.settings.manual.notice = Some("Executable added to the library.".to_owned());
    }
    true
}

pub fn add(s: &mut AppState, path: String) {
    if s.settings.manual.loading() {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings
            .manual
            .set_error("DeckLink cannot add executables without its app context.".to_owned());
        return;
    };
    s.settings.manual.notice = None;
    s.settings
        .manual
        .begin(move || context.add_manual_executable(path));
}
