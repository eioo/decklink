mod batch;
mod body;
mod status;

use rune::{Color, Cursor, El, ScrollSpec, col, el, icon, row, spacer, text};

use self::body::{details_block, review_row};
use self::status::status_block;
use crate::app::AppState;
use crate::app::import_ui::ImportMode;
use crate::ui::components::{Variant, button_with_label};
use crate::ui::icons::CLOSE;
use crate::ui::theme::{CONTROL, RADIUS, RADIUS_CARD, Theme, type_};

const WIDTH: f32 = 640.0;

pub fn batch_dialog(s: &AppState, t: &Theme, window_height: f32) -> Option<El> {
    batch::dialog(s, t, window_height)
}

pub fn dialog(s: &AppState, t: &Theme, window_height: f32) -> Option<El> {
    let import = &s.import;
    if !import.open {
        return None;
    }
    let candidate_id = import.candidate_id.as_ref()?;
    let library = s.library.as_ref()?;
    let candidate = library
        .candidates
        .iter()
        .find(|candidate| candidate.id == *candidate_id)?;
    let busy = import.busy();
    let done = import.outcome.is_some();
    let updating = import.updates_existing();

    let mut close = el()
        .key("import-close")
        .role("button")
        .label("Close review")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .size(CONTROL, CONTROL)
        .center()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .child(icon(&CLOSE, 18.0).color(t.fg_muted));
    if busy {
        close = close.disabled(true).opacity(0.6);
    } else {
        close = close
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_import_review(tx));
    }

    let header = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(
                    text(if import.closing {
                        "Closing Steam"
                    } else if import.reopening {
                        "Reopening Steam"
                    } else if done {
                        if import
                            .outcome
                            .as_ref()
                            .is_some_and(|outcome| outcome.updated)
                        {
                            "Update complete"
                        } else {
                            "Import complete"
                        }
                    } else if updating {
                        "Review Steam update"
                    } else {
                        "Review Steam import"
                    })
                    .font(type_::TITLE)
                    .color(t.fg),
                )
                .child(
                    text(format!(
                        "{} · DeckLink checks every shortcut before writing.",
                        candidate.title
                    ))
                    .font(type_::BODY)
                    .color(t.fg_muted)
                    .wrap(),
                ),
        )
        .child(close);

    let status = status_block(import, t);
    let review = review_row(s, t, import, candidate);
    let details = details_block(t, import, candidate);

    let body = crate::ui::scroll::scroll_area(
        col()
            .key("import-body")
            .w_full()
            .gap(14.0)
            .max_h((window_height - 280.0).clamp(220.0, 440.0))
            .scroll(ScrollSpec::default())
            .child(status)
            .child(review)
            .child(details),
        "import-body",
        t,
    )
    .w_full();

    let mut actions = row().w_full().gap(8.0).flex_wrap().center_y();
    if !busy && !done && (import.error.is_some() || import.mode == ImportMode::Unavailable) {
        actions = actions.child(
            button_with_label("import-check-again", "Check again", Variant::Secondary, t)
                .on_press(|s: &mut AppState| s.check_import_status()),
        );
    }
    actions = actions.child(spacer());
    let mut cancel = button_with_label(
        if done { "import-done" } else { "import-cancel" },
        if done { "Done" } else { "Cancel" },
        if done {
            Variant::Primary
        } else {
            Variant::Ghost
        },
        t,
    );
    if busy {
        cancel = cancel.disabled(true).opacity(0.6);
    } else {
        cancel = cancel.on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_import_review(tx));
    }
    actions = actions.child(cancel);

    if !done && !busy {
        if import.can_close_steam() {
            actions = actions.child(
                button_with_label(
                    "import-close-steam",
                    if updating {
                        "Close Steam and update"
                    } else {
                        "Close Steam and import"
                    },
                    Variant::Primary,
                    t,
                )
                .on_press(|s: &mut AppState| s.start_import_close_steam()),
            );
        } else {
            let label = if import.running {
                if updating {
                    "Updating…"
                } else {
                    "Importing…"
                }
            } else if import.mode == ImportMode::Offline {
                if import.updates_existing() {
                    "Update offline"
                } else {
                    "Import offline"
                }
            } else if import.updates_existing() {
                "Update in Steam"
            } else {
                "Import to Steam"
            };
            let can_run = import.can_run();
            let mut run = button_with_label("import-run", label, Variant::Primary, t);
            if !can_run {
                run = run.disabled(true).opacity(0.6);
            } else {
                run = run.on_press(|s: &mut AppState| s.run_import());
            }
            actions = actions.child(run);
        }
    }

    let panel = col()
        .key("import-dialog")
        .role("dialog")
        .label("Review Steam change")
        .directional_focus()
        .modal_tx(true, |s: &mut AppState, tx| s.close_import_review(tx))
        .w(WIDTH)
        .padding(20.0)
        .gap(16.0)
        .radius(RADIUS_CARD)
        .fill(t.surface)
        .border(1.0, t.line)
        .shadow(18.0, 48.0, t.window.alpha(0.6))
        .child(header)
        .child(body)
        .child(actions);

    Some(
        el().key("import-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.55))
            .center()
            .child(panel),
    )
}
