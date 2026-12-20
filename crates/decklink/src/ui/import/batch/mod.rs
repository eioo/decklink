use rune::{Color, Cursor, El, ScrollSpec, col, el, icon, row, spacer, text};

mod rows;
mod status;

use self::rows::row_view;
use self::status::{action_label, progress_bar, status_block, summary, warnings};
use crate::app::AppState;
use crate::app::import_batch::BatchImportState;
use crate::app::import_ui::ImportMode;
use crate::ui::components::{Variant, button_with_label};
use crate::ui::icons::CLOSE;
use crate::ui::theme::{CONTROL, RADIUS, RADIUS_CARD, Theme, type_};

const WIDTH: f32 = 640.0;

pub fn dialog(s: &AppState, t: &Theme, window_height: f32) -> Option<El> {
    let batch = &s.batch;
    if !batch.open {
        return None;
    }
    let busy = batch.busy();
    let done = batch.done;
    let updating = batch.only_updates();

    let mut close = el()
        .key("batch-import-close")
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
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_batch_import(tx));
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
                .child(text(title(batch)).font(type_::TITLE).color(t.fg))
                .child(
                    text(subtitle(batch))
                        .font(type_::BODY)
                        .color(t.fg_muted)
                        .wrap(),
                ),
        )
        .child(close);

    let status = status_block(batch, t);
    let mut body = col()
        .key("batch-import-body")
        .w_full()
        .gap(10.0)
        .max_h((window_height - 300.0).clamp(200.0, 400.0))
        .scroll(ScrollSpec::default());
    body = body.child(
        col().w_full().gap(6.0).children(
            batch
                .rows
                .iter()
                .enumerate()
                .map(|(index, row)| row_view(s, t, row, index)),
        ),
    );
    let warnings = warnings(batch);
    if !warnings.is_empty() {
        body = body.child(
            col()
                .w_full()
                .gap(3.0)
                .padding(10.0)
                .radius(RADIUS)
                .fill(t.warning.alpha(0.08))
                .border(1.0, t.warning.alpha(0.35))
                .child(text("Warnings").font(type_::LABEL).color(t.fg_muted))
                .children(warnings.into_iter().map(|warning| {
                    text(warning)
                        .font(type_::METADATA)
                        .color(t.warning)
                        .wrap_anywhere()
                })),
        );
    }
    let body = crate::ui::scroll::scroll_area(body, "batch-import-body", t).w_full();
    let note = text(
        "DeckLink checks every shortcut before writing, never writes Steam files while Steam is running, and never force-kills Steam.",
    )
    .key("batch-import-note")
    .font(type_::METADATA)
    .color(t.fg_faint)
    .wrap();

    let mut actions = row().w_full().gap(8.0).flex_wrap().center_y();
    if !busy
        && (batch.error.is_some()
            || batch.mode == ImportMode::Unavailable
            || batch.failed_count() > 0)
    {
        actions = actions.child(
            button_with_label(
                "batch-import-check-again",
                "Check again",
                Variant::Secondary,
                t,
            )
            .on_press(|s: &mut AppState| s.check_batch_import()),
        );
    }
    actions = actions
        .child(
            text(summary(batch))
                .font(type_::METADATA)
                .color(if batch.failed_count() > 0 {
                    t.warning
                } else {
                    t.fg_muted
                }),
        )
        .child(spacer());
    let mut cancel = button_with_label(
        if done {
            "batch-import-done"
        } else {
            "batch-import-cancel"
        },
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
        cancel = cancel.on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_batch_import(tx));
    }
    actions = actions.child(cancel);

    if !done && !busy {
        if batch.can_close_steam() {
            actions = actions.child(
                button_with_label(
                    "batch-import-close-steam",
                    if updating {
                        "Close Steam and update"
                    } else {
                        "Close Steam and import"
                    },
                    Variant::Primary,
                    t,
                )
                .on_press(|s: &mut AppState| s.start_batch_close_steam()),
            );
        } else {
            let mut run =
                button_with_label("batch-import-run", action_label(batch), Variant::Primary, t);
            if !batch.can_run() {
                run = run.disabled(true).opacity(0.6);
            } else {
                run = run.on_press(|s: &mut AppState| s.run_batch_import());
            }
            actions = actions.child(run);
        }
    }

    let mut panel = col()
        .key("batch-import-dialog")
        .role("dialog")
        .label("Review Steam changes")
        .directional_focus()
        .modal_tx(true, |s: &mut AppState, tx| s.close_batch_import(tx))
        .w(WIDTH)
        .padding(20.0)
        .gap(16.0)
        .radius(RADIUS_CARD)
        .fill(t.surface)
        .border(1.0, t.line)
        .shadow(18.0, 48.0, t.window.alpha(0.6))
        .child(header)
        .child(status)
        .child(body)
        .child(note);
    if batch.running && batch.mode == ImportMode::Live && batch.total > 0 {
        panel = panel.child(progress_bar(batch, t));
    }
    let panel = panel.child(actions);

    Some(
        el().key("batch-import-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.55))
            .center()
            .child(panel),
    )
}

fn title(batch: &BatchImportState) -> &'static str {
    if batch.closing {
        "Closing Steam"
    } else if batch.reopening {
        "Reopening Steam"
    } else if batch.running {
        "Reviewing Steam changes"
    } else if let Some(outcome) = &batch.outcome {
        if outcome.failed > 0 {
            if batch.only_updates() {
                "Update finished with problems"
            } else {
                "Import finished with problems"
            }
        } else if !outcome.warnings.is_empty() {
            if batch.only_updates() {
                "Update completed with warnings"
            } else {
                "Import completed with warnings"
            }
        } else if batch.only_updates() {
            "Update complete"
        } else {
            "Import complete"
        }
    } else if batch.mode == ImportMode::Unavailable && !batch.can_close_steam() {
        if batch.only_updates() {
            "Update unavailable"
        } else {
            "Import unavailable"
        }
    } else if batch.only_updates() {
        "Review update"
    } else {
        "Review import"
    }
}

fn subtitle(batch: &BatchImportState) -> String {
    let count = batch.rows.len();
    let games = if count == 1 {
        "1 game".to_owned()
    } else {
        format!("{count} games")
    };
    if batch.done {
        games
    } else {
        format!("{games} · DeckLink checks every shortcut before writing.")
    }
}
