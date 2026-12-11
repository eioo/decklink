use rune::{El, col, el, row, spacer, text};

use super::WIDTH;
use crate::app::AppState;
use crate::app::import_batch::{BatchImportState, BatchRowState};
use crate::app::import_ui::ImportMode;
use crate::ui::components::{Variant, button_with_label, status_dot};
use crate::ui::theme::{RADIUS, Theme, type_};

pub(super) fn progress_bar(batch: &BatchImportState, t: &Theme) -> El {
    let fraction = if batch.total == 0 {
        0.0
    } else {
        (batch.finished as f32 / batch.total as f32).clamp(0.0, 1.0)
    };
    el().key("batch-import-progress")
        .w_full()
        .h(4.0)
        .radius(2.0)
        .fill(t.line)
        .child(
            el().w((WIDTH - 40.0) * fraction)
                .h(4.0)
                .radius(2.0)
                .fill(t.accent),
        )
}

pub(super) fn status_block(batch: &BatchImportState, t: &Theme) -> El {
    let (color, label, copy) = if batch.closing {
        (
            t.accent,
            "Closing Steam",
            "Asking Steam to close gracefully. DeckLink will plan the offline import next and never force-kills Steam."
                .to_owned(),
        )
    } else if batch.reopening {
        (
            t.accent,
            "Reopening Steam",
            "The import finished. DeckLink is starting the selected Steam installation again."
                .to_owned(),
        )
    } else if batch.running {
        (
            t.accent,
            "Writing to Steam",
            "Keep DeckLink open until every shortcut is verified.".to_owned(),
        )
    } else if let Some(outcome) = &batch.outcome {
        if let Some(error) = &batch.reopen_error {
            (
                t.warning,
                "Import complete · Steam did not reopen",
                format!("{} Steam could not reopen: {error}", summary_copy(outcome)),
            )
        } else {
            let mut copy = summary_copy(outcome);
            if batch.reopened {
                copy.push_str(" Steam reopened.");
            }
            (
                if outcome.failed > 0 || !outcome.warnings.is_empty() {
                    t.warning
                } else {
                    t.success
                },
                if outcome.failed > 0 {
                    "Import finished with problems"
                } else if !outcome.warnings.is_empty() {
                    "Import completed with warnings"
                } else {
                    "Import complete"
                },
                copy,
            )
        }
    } else if let Some(error) = &batch.error {
        let mut copy = error.clone();
        if let Some(reopen) = &batch.reopen_error {
            copy.push_str(&format!(" Steam could not reopen: {reopen}"));
        } else if batch.reopened {
            copy.push_str(" Steam was reopened.");
        }
        (
            t.warning,
            if batch.mode == ImportMode::Unavailable {
                "Import unavailable"
            } else {
                "Import blocked"
            },
            copy,
        )
    } else if batch.checking {
        if batch.mode == ImportMode::Offline {
            (
                t.fg_faint,
                "Planning offline import",
                "Steam is closed. DeckLink is preparing one backed-up shortcuts file.".to_owned(),
            )
        } else {
            (
                t.fg_faint,
                "Checking Steam",
                "Checking the live client, duplicate shortcuts and offline fallback.".to_owned(),
            )
        }
    } else {
        match batch.mode {
            ImportMode::Live => (
                t.success,
                "Live Steam",
                format!(
                    "Writing through {} · Steam verifies the result.",
                    batch
                        .status
                        .as_ref()
                        .and_then(|status| status.target_title.clone())
                        .unwrap_or_else(|| "the running client".to_owned())
                ),
            ),
            ImportMode::Offline => (
                t.success,
                if batch.only_updates() {
                    "Offline update"
                } else {
                    "Offline import"
                },
                "Steam is closed · shortcuts are backed up and verified.".to_owned(),
            ),
            ImportMode::Unavailable => (
                t.warning,
                "Import unavailable",
                batch
                    .error
                    .clone()
                    .or_else(|| batch.status.as_ref().map(|status| status.message.clone()))
                    .unwrap_or_else(|| "Steam cannot import these games right now.".to_owned()),
            ),
            ImportMode::Checking => (
                t.fg_faint,
                "Checking Steam",
                "DeckLink is checking the available import mode.".to_owned(),
            ),
        }
    };
    row()
        .key("batch-import-status")
        .w_full()
        .gap(8.0)
        .items_start()
        .padding(12.0)
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line_subtle)
        .child(row().pt(4.0).child(status_dot(color)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(label).font(type_::COMPACT).color(t.fg))
                .child(
                    text(copy)
                        .font(type_::METADATA)
                        .color(t.fg_muted)
                        .wrap_anywhere(),
                ),
        )
}

pub(super) fn close_confirm_block(t: &Theme) -> El {
    col()
        .key("batch-import-close-confirm")
        .w_full()
        .gap(8.0)
        .padding(12.0)
        .radius(RADIUS)
        .fill(t.warning.alpha(0.08))
        .border(1.0, t.warning.alpha(0.35))
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(status_dot(t.warning))
                .child(
                    text("Steam is running")
                        .font(type_::COMPACT)
                        .color(t.fg),
                ),
        )
        .child(
            text(
                "DeckLink can close Steam gracefully, import the games offline, then reopen Steam. Downloads or a running game may be interrupted.",
            )
            .font(type_::METADATA)
            .color(t.fg_muted)
            .wrap(),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .flex_wrap()
                .center_y()
                .child(spacer())
                .child(
                    button_with_label(
                        "batch-import-close-cancel",
                        "Keep Steam open",
                        Variant::Ghost,
                        t,
                    )
                    .on_press(|s: &mut AppState| s.cancel_batch_close_steam()),
                )
                .child(
                    button_with_label(
                        "batch-import-close-confirm",
                        "Close Steam and import",
                        Variant::Primary,
                        t,
                    )
                    .on_press(|s: &mut AppState| s.start_batch_close_steam()),
                ),
        )
}

pub(super) fn action_label(batch: &BatchImportState) -> String {
    if batch.running {
        return "Importing…".to_owned();
    }
    let additions = batch.additions();
    let updates = batch.updates();
    let offline = batch.mode == ImportMode::Offline;
    match (additions, updates) {
        (0, 0) => "Nothing to import".to_owned(),
        (0, updates) => {
            if offline {
                format!("Update {updates} games offline")
            } else {
                format!("Update {updates} games in Steam")
            }
        }
        (additions, 0) => {
            if offline {
                format!("Add {additions} games offline")
            } else {
                format!("Add {additions} games to Steam")
            }
        }
        (additions, updates) => {
            if offline {
                format!("Add {additions} and update {updates} offline")
            } else {
                format!("Add {additions} and update {updates} in Steam")
            }
        }
    }
}

pub(super) fn summary(batch: &BatchImportState) -> String {
    if batch.closing {
        return "Closing Steam…".to_owned();
    }
    if batch.reopening {
        return "Reopening Steam…".to_owned();
    }
    if batch.close_confirm || batch.can_close_steam() {
        return "Close Steam to import offline.".to_owned();
    }
    if let Some(outcome) = &batch.outcome {
        return summary_copy(outcome);
    }
    if batch.running {
        return if batch.total > 0 {
            format!("{} of {} finished", batch.finished, batch.total)
        } else {
            "Preparing import…".to_owned()
        };
    }
    if batch.checking {
        return "Checking shortcuts…".to_owned();
    }
    if batch.error.is_some() {
        return "Nothing will be written.".to_owned();
    }
    let actionable = batch.actionable_count();
    let skipped = batch
        .rows
        .iter()
        .filter(|row| row.state == BatchRowState::Skipped || row.state == BatchRowState::Conflict)
        .count();
    if skipped > 0 {
        format!("{actionable} ready · {skipped} skipped")
    } else if actionable == 1 {
        "1 game ready".to_owned()
    } else {
        format!("{actionable} games ready")
    }
}

fn summary_copy(outcome: &crate::app::import_batch::BatchOutcome) -> String {
    let mut parts = Vec::new();
    if outcome.added > 0 {
        parts.push(format!("{} added", outcome.added));
    }
    if outcome.updated > 0 {
        parts.push(format!("{} updated", outcome.updated));
    }
    if outcome.skipped > 0 {
        parts.push(format!("{} skipped", outcome.skipped));
    }
    if outcome.failed > 0 {
        parts.push(format!("{} failed", outcome.failed));
    }
    if parts.is_empty() {
        "No shortcuts changed.".to_owned()
    } else {
        format!("{}.", parts.join(" · "))
    }
}

pub(super) fn warnings(batch: &BatchImportState) -> Vec<String> {
    let mut values = batch.plan_warnings.clone();
    if let Some(outcome) = &batch.outcome {
        for warning in &outcome.warnings {
            if !values.contains(warning) {
                values.push(warning.clone());
            }
        }
    }
    values
}
