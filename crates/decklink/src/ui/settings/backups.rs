use rune::{Color, El, col, row, text};
use time::{OffsetDateTime, UtcOffset};

use crate::app::{AppState, settings as settings_state};
use crate::steam::offline_import::{ImportBackupSummary, ImportStatus};
use crate::ui::components::{Variant, button_compact, status_dot};
use crate::ui::theme::{RADIUS, Theme, type_};

use super::{header_row, section};

pub(super) fn view(s: &AppState, t: &Theme, first: bool) -> El {
    let busy = s.settings.backups.loading() || s.settings.backups.restoring.is_some();
    let mut refresh = button_compact(
        "settings-backups-refresh",
        if s.settings.backups.loading() {
            "Refreshing…"
        } else {
            "Refresh"
        },
        Variant::Secondary,
        t,
    );
    if busy {
        refresh = refresh.disabled(true).opacity(0.6);
    } else {
        refresh = refresh.on_press(|s: &mut AppState| settings_state::refresh_backups(s));
    }

    let mut content =
        col()
            .w_full()
            .gap(10.0)
            .child(header_row(t, "Offline import backups", Some(refresh)));

    if let Some(error) = s
        .settings
        .backups
        .restore
        .error()
        .or(s.settings.backups.error())
    {
        content = content.child(error_banner(
            t,
            "settings-backups-error",
            "Backup operation failed",
            error,
        ));
    }
    if let Some(notice) = &s.settings.backups.notice {
        content = content.child(
            text(notice.clone())
                .key("settings-backups-notice")
                .role("status")
                .font(type_::METADATA)
                .color(t.success),
        );
    }

    match s.settings.backups.value() {
        None if s.settings.backups.loading() => {
            content = content.child(
                text("Loading import backups…")
                    .role("status")
                    .font(type_::BODY)
                    .color(t.fg_faint),
            );
        }
        None => {
            content = content.child(
                text("Import backups have not been checked.")
                    .font(type_::BODY)
                    .color(t.fg_faint),
            );
        }
        Some(listing) if listing.backups.is_empty() && listing.unreadable.is_empty() => {
            content = content.child(
                text("No import backups yet. Offline imports create one automatically before writing.")
                    .font(type_::BODY)
                    .color(t.fg_muted)
                    .wrap(),
            );
        }
        Some(listing) => {
            for entry in &listing.unreadable {
                content = content.child(error_banner(
                    t,
                    format!("settings-backup-unreadable-{}", entry.id),
                    &format!("Damaged import backup: {}", entry.id),
                    &format!("{} This backup cannot be restored.", entry.error),
                ));
            }
            if !listing.backups.is_empty() {
                let mut list = col()
                    .key("settings-backups")
                    .w_full()
                    .radius(RADIUS)
                    .border(1.0, t.line)
                    .fill(t.surface);
                for (index, backup) in listing.backups.iter().enumerate() {
                    let mut line = backup_row(s, t, backup, busy);
                    if index > 0 {
                        line = line.border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle);
                    }
                    list = list.child(line);
                }
                content = content.child(list);
            }
        }
    }

    section(
        t,
        "Import backups",
        "Offline imports create recovery copies before writing Steam shortcuts or compatibility mappings.",
        first,
        vec![content],
    )
}

fn backup_row(s: &AppState, t: &Theme, backup: &ImportBackupSummary, busy: bool) -> El {
    let (status, color) = status_label(backup.status, t);
    let restoring = s.settings.backups.restoring.as_deref() == Some(backup.id.as_str());
    let confirming = s.settings.backups.confirm.as_deref() == Some(backup.id.as_str());
    let restored = backup.status == ImportStatus::Restored;

    let action = if restoring {
        button_compact(
            format!("settings-backup-restore-{}", backup.id),
            "Restoring…",
            Variant::Danger,
            t,
        )
        .disabled(true)
        .opacity(0.6)
    } else if confirming {
        let mut cancel = button_compact(
            format!("settings-backup-cancel-{}", backup.id),
            "Cancel",
            Variant::Secondary,
            t,
        );
        let mut restore = button_compact(
            format!("settings-backup-confirm-{}", backup.id),
            "Restore",
            Variant::Danger,
            t,
        );
        if busy {
            cancel = cancel.disabled(true).opacity(0.6);
            restore = restore.disabled(true).opacity(0.6);
        } else {
            cancel =
                cancel.on_press(move |s: &mut AppState| settings_state::cancel_restore_backup(s));
            let id = backup.id.clone();
            restore = restore
                .on_press(move |s: &mut AppState| settings_state::restore_backup(s, id.clone()));
        }
        col()
            .items_end()
            .gap(4.0)
            .child(
                text(if backup.includes_config {
                    "Replace current shortcuts and compatibility mappings?"
                } else {
                    "Replace current shortcuts?"
                })
                .font(type_::METADATA)
                .color(t.warning),
            )
            .child(row().gap(8.0).flex_wrap().child(cancel).child(restore))
    } else {
        let mut button = button_compact(
            format!("settings-backup-restore-{}", backup.id),
            if restored { "Restored" } else { "Restore" },
            Variant::Secondary,
            t,
        );
        if busy || restored {
            button = button.disabled(true).opacity(0.6);
        } else {
            let id = backup.id.clone();
            button = button.on_press(move |s: &mut AppState| {
                settings_state::begin_restore_backup(s, id.clone())
            });
        }
        button
    };

    let mut details = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            text(created_at(backup.created_at_ms))
                .font(type_::COMPACT)
                .color(t.fg),
        )
        .child(
            text(backup.target_path.clone())
                .font(type_::MONO)
                .color(t.fg_faint)
                .wrap_anywhere(),
        )
        .child({
            let mut status_line = row().gap(6.0).center_y().child(status_dot(color)).child(
                text(status)
                    .key(format!("settings-backup-status-{}", backup.id))
                    .font(type_::METADATA)
                    .color(color),
            );
            if backup.includes_config {
                status_line = status_line.child(
                    text("· includes config.vdf")
                        .font(type_::METADATA)
                        .color(t.fg_faint),
                );
            }
            status_line
        });
    if !backup.has_original {
        details = details.child(
            text(
                "No earlier shortcuts file existed. Restoring removes the imported shortcuts file.",
            )
            .font(type_::METADATA)
            .color(t.fg_faint)
            .wrap_anywhere(),
        );
    }

    row()
        .key(format!("settings-backup-{}", backup.id))
        .w_full()
        .px(14.0)
        .py(10.0)
        .gap(12.0)
        .items_start()
        .flex_wrap()
        .child(details)
        .child(action)
}

fn error_banner(t: &Theme, key: impl Into<String>, title: &str, message: &str) -> El {
    col()
        .key(key.into())
        .w_full()
        .radius(RADIUS)
        .border(1.0, t.danger.alpha(0.3))
        .fill(t.danger.alpha(0.1))
        .px(12.0)
        .py(10.0)
        .gap(3.0)
        .child(
            text(title.to_owned())
                .role("alert")
                .font(type_::COMPACT)
                .color(t.danger),
        )
        .child(
            text(message.to_owned())
                .font(type_::METADATA)
                .color(t.fg_muted)
                .wrap_anywhere(),
        )
}

fn status_label(status: ImportStatus, t: &Theme) -> (&'static str, Color) {
    match status {
        ImportStatus::Prepared => ("Interrupted", t.warning),
        ImportStatus::Committed => ("Committed", t.success),
        ImportStatus::Failed => ("Failed and rolled back", t.danger),
        ImportStatus::NeedsRecovery => ("Needs manual recovery", t.danger),
        ImportStatus::Restored => ("Restored", t.fg_muted),
    }
}

fn created_at(created_at_ms: u64) -> String {
    let Ok(utc) = OffsetDateTime::from_unix_timestamp((created_at_ms / 1_000) as i64) else {
        return "Unknown time".to_owned();
    };
    let offset = UtcOffset::local_offset_at(utc).unwrap_or(UtcOffset::UTC);
    let local = utc.to_offset(offset);
    let zone = if local.offset() == UtcOffset::UTC {
        " UTC"
    } else {
        ""
    };
    format!(
        "{}-{:02}-{:02} {:02}:{:02}{zone}",
        local.year(),
        local.month() as u8,
        local.day(),
        local.hour(),
        local.minute()
    )
}

#[cfg(test)]
mod tests {
    use super::created_at;

    #[test]
    fn formats_backup_times_with_a_utc_fallback() {
        assert!(created_at(1_796_956_800_000).starts_with("2026-12-11"));
        assert!(created_at(0).starts_with("1970-01-01 "));
    }
}
