use rune::{El, col, row, text};

use crate::app::import_ui::{ImportMode, ImportUi};
use crate::ui::components::status_dot;
use crate::ui::theme::{RADIUS, Theme, type_};

pub(super) fn status_block(import: &ImportUi, t: &Theme) -> El {
    let updating = import.updates_existing()
        || import
            .outcome
            .as_ref()
            .is_some_and(|outcome| outcome.updated);
    let change = if updating { "update" } else { "import" };
    let (color, label, copy) = if import.closing {
        (
            t.accent,
            "Closing Steam",
            format!(
                "Asking Steam to close gracefully. DeckLink will plan the offline {change} next and never force-kills Steam."
            ),
        )
    } else if import.reopening {
        (
            t.accent,
            "Reopening Steam",
            format!(
                "The {change} finished. DeckLink is starting the selected Steam installation again."
            ),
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
                if updating {
                    "Update complete · Steam did not reopen"
                } else {
                    "Import complete · Steam did not reopen"
                },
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
                    if updating {
                        "Update complete"
                    } else {
                        "Import complete"
                    }
                } else if updating {
                    "Update completed with warnings"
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
                if updating {
                    "Update unavailable"
                } else {
                    "Import unavailable"
                }
            } else if updating {
                "Update blocked"
            } else {
                "Import blocked"
            },
            copy,
        )
    } else if import.checking {
        if import.mode == ImportMode::Offline {
            (
                t.fg_faint,
                if updating {
                    "Planning offline update"
                } else {
                    "Planning offline import"
                },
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
                if updating {
                    "Update unavailable"
                } else {
                    "Import unavailable"
                },
                import
                    .error
                    .clone()
                    .or_else(|| import.status.as_ref().map(|status| status.message.clone()))
                    .unwrap_or_else(|| {
                        if updating {
                            "Steam cannot update this game right now.".to_owned()
                        } else {
                            "Steam cannot import this game right now.".to_owned()
                        }
                    }),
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

fn outcome_copy(outcome: &crate::app::import_ui::ImportOutcome) -> String {
    if outcome.updated {
        "The existing Steam shortcut was updated.".to_owned()
    } else {
        "The shortcut was added to your Steam library.".to_owned()
    }
}
