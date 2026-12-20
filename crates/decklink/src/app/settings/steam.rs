//! Steam target panel polling.

use crate::app::AppState;

pub(super) fn poll(s: &mut AppState) -> bool {
    let mut changed = s.settings.steam.poll();
    if let Some(result) = s.settings.steam.target_select.take() {
        s.settings.steam.target_busy = false;
        match result {
            Ok(overview) => {
                s.settings.steam.replace(overview);
                s.refresh_library();
            }
            Err(error) => s.settings.steam.set_error(error),
        }
        changed = true;
    }
    changed
}

pub fn refresh(s: &mut AppState) {
    if s.settings.steam.loading() || s.settings.steam.target_busy {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings
            .steam
            .set_error("DeckLink cannot inspect Steam without its app context.".to_owned());
        return;
    };
    s.settings.steam.begin(move || context.steam_targets());
}

pub fn select(s: &mut AppState, installation_id: String, account_id: String) {
    if s.settings.steam.target_busy || s.settings.steam.loading() {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.steam.set_error(
            "DeckLink cannot confirm a Steam target without its app context.".to_owned(),
        );
        return;
    };
    s.settings.steam.target_busy = true;
    s.settings.steam.target_select.request(
        (context, installation_id, account_id),
        |(context, install, account)| context.set_steam_target(install, account),
    );
}
