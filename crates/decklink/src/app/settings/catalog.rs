//! Catalog startup, refresh and progress polling.

use crate::app::AppState;
use crate::catalog::CatalogStatus;

const POLL_SECONDS: f64 = 0.35;

pub(super) fn refresh_status(s: &mut AppState) {
    let Some(context) = s.context.clone() else {
        return;
    };
    s.settings.catalog.loading = true;
    s.settings.catalog.error = None;
    s.settings
        .catalog
        .load
        .request(context, |context| context.catalog_status());
}

pub(super) fn bootstrap(s: &mut AppState) {
    if s.settings.catalog.bootstrap {
        return;
    }
    s.settings.catalog.bootstrap = true;
    if s.settings.catalog.loading {
        return;
    }
    refresh_status(s);
}

pub(super) fn refresh(s: &mut AppState) {
    start_refresh(s, true);
}

fn start_refresh(s: &mut AppState, force: bool) -> bool {
    if s.settings.catalog.loading {
        return false;
    }
    let Some(context) = s.context.clone() else {
        s.settings.catalog.error =
            Some("DeckLink cannot refresh the catalog without its app context.".to_owned());
        return false;
    };
    s.settings.catalog.loading = true;
    s.settings.catalog.error = None;
    s.settings.catalog.last_poll = 0.0;
    s.settings.catalog.poll_load.cancel();
    let status = s.settings.catalog.status.get_or_insert(CatalogStatus {
        ready: false,
        count: 0,
        hash: None,
        checked_at: None,
        refreshing: true,
        phase: "checking",
        downloaded_bytes: 0,
        total_bytes: None,
        last_error: None,
    });
    status.refreshing = true;
    status.phase = "checking";
    status.downloaded_bytes = 0;
    status.total_bytes = None;
    status.last_error = None;
    s.settings.catalog.refresh.request(context, move |context| {
        if force {
            context.refresh_catalog()
        } else {
            context.refresh_catalog_in_background()
        }
    });
    true
}

pub(super) fn poll(s: &mut AppState, now: f64) -> bool {
    let mut changed = false;
    let mut finish_bootstrap = false;

    if let Some(status) = s.settings.catalog.load.take() {
        s.settings.catalog.status = Some(status);
        s.settings.catalog.loading = false;
        finish_bootstrap = std::mem::take(&mut s.settings.catalog.bootstrap);
        changed = true;
    }

    if let Some(status) = s.settings.catalog.poll_load.take() {
        s.settings.catalog.status = Some(status);
        changed = true;
    }

    if let Some(result) = s.settings.catalog.refresh.take() {
        s.settings.catalog.loading = false;
        s.settings.catalog.poll_load.cancel();
        match result {
            Ok(status) => {
                s.settings.catalog.status = Some(status);
                s.settings.catalog.error = None;
            }
            Err(error) => {
                if let Some(status) = &mut s.settings.catalog.status {
                    status.refreshing = false;
                    status.phase = "error";
                    status.last_error = Some(error.clone());
                }
                s.settings.catalog.error = Some(error);
            }
        }
        changed = true;
    }

    if finish_bootstrap {
        changed |= start_refresh(s, false);
    }

    if s.settings.catalog.loading
        && s.settings.catalog.status.is_some()
        && now - s.settings.catalog.last_poll >= POLL_SECONDS
        && let Some(context) = s.context.clone()
    {
        s.settings.catalog.last_poll = now;
        s.settings
            .catalog
            .poll_load
            .request(context, |context| context.catalog_status());
    }

    changed
}
