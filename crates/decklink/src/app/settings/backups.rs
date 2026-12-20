//! Import backup listing and restore requests.

use crate::app::AppState;

pub fn refresh(s: &mut AppState) {
    if s.settings.backups.loading() || s.settings.backups.restoring.is_some() {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings
            .backups
            .set_error("DeckLink cannot read import backups without its app context.".to_owned());
        return;
    };
    s.settings.backups.begin(move || context.import_backups());
}

pub fn begin_restore_backup(s: &mut AppState, backup_id: String) {
    if s.settings.backups.loading() || s.settings.backups.restoring.is_some() {
        return;
    }
    s.settings.backups.restore.clear();
    s.settings.backups.notice = None;
    s.settings.backups.confirm = Some(backup_id);
}

pub fn cancel_restore_backup(s: &mut AppState) {
    s.settings.backups.confirm = None;
}

pub fn restore_backup(s: &mut AppState, backup_id: String) {
    if s.settings.backups.loading() || s.settings.backups.restoring.is_some() {
        return;
    }
    s.settings.backups.confirm = None;
    let Some(context) = s.context.clone() else {
        s.settings.backups.restore.set_error(
            "DeckLink cannot restore an import backup without its app context.".to_owned(),
        );
        return;
    };
    s.settings.backups.notice = None;
    s.settings.backups.restoring = Some(backup_id.clone());
    s.settings
        .backups
        .restore
        .begin(move || context.restore_import_backup(backup_id));
}

pub(super) fn poll(s: &mut AppState) -> bool {
    let mut changed = s.settings.backups.poll();
    if s.settings.backups.restore.poll() {
        s.settings.backups.restoring = None;
        s.settings.backups.confirm = None;
        if s.settings.backups.restore.error().is_none() {
            s.settings.backups.notice = Some("Backup restored.".to_owned());
            refresh(s);
            s.refresh_library();
            super::refresh_steam(s);
        }
        changed = true;
    }
    changed
}
