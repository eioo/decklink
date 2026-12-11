//! Import backup listing and restore requests.

use crate::app::AppState;

pub fn refresh(s: &mut AppState) {
    if s.settings.backups_loading || s.settings.backup_restoring.is_some() {
        return;
    }
    let Some(context) = s.context.clone() else {
        s.settings.backups_error =
            Some("DeckLink cannot read import backups without its app context.".to_owned());
        return;
    };
    s.settings.backups_loading = true;
    s.settings.backups_error = None;
    s.settings
        .backups_load
        .request(context, |context| context.import_backups());
}

pub fn begin_restore_backup(s: &mut AppState, backup_id: String) {
    if s.settings.backups_loading || s.settings.backup_restoring.is_some() {
        return;
    }
    s.settings.backups_error = None;
    s.settings.backups_notice = None;
    s.settings.backup_confirm = Some(backup_id);
}

pub fn cancel_restore_backup(s: &mut AppState) {
    s.settings.backup_confirm = None;
}

pub fn restore_backup(s: &mut AppState, backup_id: String) {
    if s.settings.backups_loading || s.settings.backup_restoring.is_some() {
        return;
    }
    s.settings.backup_confirm = None;
    let Some(context) = s.context.clone() else {
        s.settings.backups_error =
            Some("DeckLink cannot restore an import backup without its app context.".to_owned());
        return;
    };
    s.settings.backups_error = None;
    s.settings.backups_notice = None;
    s.settings.backup_restoring = Some(backup_id.clone());
    s.settings
        .backup_restore
        .request((context, backup_id), |(context, backup_id)| {
            context.restore_import_backup(backup_id)
        });
}
