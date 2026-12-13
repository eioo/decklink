//! Scan roots panel polling.

use crate::app::AppState;

pub(super) fn poll(s: &mut AppState) -> bool {
    if !s.settings.roots.poll() {
        return false;
    }
    if s.settings.roots.error().is_none()
        && let Some(roots) = s.settings.roots.value().cloned()
    {
        s.roots.replace(roots);
        s.scan_started = false;
        s.scan_notice = None;
        s.maybe_start_scan();
    }
    true
}

pub fn add(s: &mut AppState, path: String) {
    if s.settings.roots.loading() {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings
            .roots
            .set_error("DeckLink cannot save folders without its app context.".to_owned());
        return;
    };
    s.settings.roots.begin(move || context.add_scan_root(path));
}

pub fn remove(s: &mut AppState, id: String) {
    if s.settings.roots.loading() {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings
            .roots
            .set_error("DeckLink cannot save folders without its app context.".to_owned());
        return;
    };
    s.settings.roots.begin(move || context.remove_scan_root(id));
}

pub fn set_error(s: &mut AppState, message: String) {
    s.settings.roots.set_error(message);
}
