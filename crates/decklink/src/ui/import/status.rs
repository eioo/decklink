use rune::{El, col, row, spacer, text};

use crate::app::AppState;
use crate::app::import_ui::{ImportMode, ImportUi};
use crate::ui::components::{Variant, button_with_label, status_dot};
use crate::ui::theme::{RADIUS, Theme, type_};

pub(super) fn status_block(import: &ImportUi, t: &Theme) -> El {
    let (color, label, copy) = if import.closing {
        (
            t.accent,
            "Closing Steam",
            "Asking Steam to close gracefully. DeckLink will plan the offline import next and never force-kills Steam."
                .to_owned(),
        )
    } else if import.reopening {
        (
            t.accent,
            "Reopening Steam",
            "The import finished. DeckLink is starting the selected Steam installation again."
                .to_owned(),
        )
    } else if import.running {
        (
            t.accent,
            "Writing to Steam",
            "Keep DeckLink open until the shortcut is verified.".to_owned(),
        )
    } else if let Some(outcome) = &import.outcome {
        if let Some(error) = &import.reopen_error {
            (
                t.warning,
                "Import complete · Steam did not reopen",
                format!("{} Steam could not reopen: {error}", outcome_copy(outcome)),
            )
        } else {
            let mut copy = outcome_copy(outcome);
            if import.reopened {
                copy.push_str(" Steam reopened.");
            }
            (
                if outcome.warnings.is_empty() {
                    t.success
                } else {
                    t.warning
                },
                if outcome.warnings.is_empty() {
                    "Import complete"
                } else {
                    "Import completed with warnings"
                },
                copy,
            )
        }
    } else if let Some(error) = &import.error {
        let mut copy = error.clone();
        if let Some(reopen) = &import.reopen_error {
            copy.push_str(&format!(" Steam could not reopen: {reopen}"));
        } else if import.reopened {
            copy.push_str(" Steam was reopened.");
        }
        (
            t.warning,
            if import.mode == ImportMode::Unavailable {
                "Import unavailable"
            } else {
                "Import blocked"
            },
            copy,
        )
    } else if import.checking {
        if import.mode == ImportMode::Offline {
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
        match import.mode {
            ImportMode::Live => (
                t.success,
                "Live Steam",
                format!(
                    "Writing through {} · Steam verifies the result.",
                    import
                        .status
                        .as_ref()
                        .and_then(|status| status.target_title.clone())
                        .unwrap_or_else(|| "the running client".to_owned())
                ),
            ),
            ImportMode::Offline => (
                t.success,
                if import.updates_existing() {
                    "Offline update"
                } else {
                    "Offline import"
                },
                "Steam is closed · shortcuts are backed up and verified.".to_owned(),
            ),
            ImportMode::Unavailable => (
                t.warning,
                "Import unavailable",
                import
                    .error
                    .clone()
                    .or_else(|| import.status.as_ref().map(|status| status.message.clone()))
                    .unwrap_or_else(|| "Steam cannot import this game right now.".to_owned()),
            ),
            ImportMode::Checking => (
                t.fg_faint,
                "Checking Steam",
                "DeckLink is checking the available import mode.".to_owned(),
            ),
        }
    };
    row()
        .key("import-status")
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
        .key("import-close-confirm")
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
                "DeckLink can close Steam gracefully, import the game offline, then reopen Steam. Downloads or a running game may be interrupted.",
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
                        "import-close-cancel",
                        "Keep Steam open",
                        Variant::Ghost,
                        t,
                    )
                    .on_press(|s: &mut AppState| s.cancel_import_close_steam()),
                )
                .child(
                    button_with_label(
                        "import-close-steam-confirm",
                        "Close Steam and import",
                        Variant::Primary,
                        t,
                    )
                    .on_press(|s: &mut AppState| s.start_import_close_steam()),
                ),
        )
}

fn outcome_copy(outcome: &crate::app::import_ui::ImportOutcome) -> String {
    if outcome.updated {
        "The existing Steam shortcut was updated.".to_owned()
    } else {
        "The shortcut was added to your Steam library.".to_owned()
    }
}
