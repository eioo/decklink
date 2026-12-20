use rune::{Color, Cursor, El, col, el, icon, row, spacer, text};

mod results;
mod scope;

use self::results::{progress_bar, results_body, summary};
use self::scope::scope_body;
use crate::app::AppState;
use crate::ui::components::{Variant, button_with_label};
use crate::ui::icons::CLOSE;
use crate::ui::theme::{CONTROL, RADIUS, RADIUS_CARD, Theme, type_};

const SCOPE_WIDTH: f32 = 480.0;
const RESULTS_WIDTH: f32 = 560.0;

pub fn dialog(s: &AppState, t: &Theme, window_height: f32) -> Option<El> {
    let bulk = &s.bulk_artwork;
    if !bulk.open {
        return None;
    }
    let started = !bulk.rows.is_empty();
    let width = if started { RESULTS_WIDTH } else { SCOPE_WIDTH };
    let busy = bulk.running;
    let done = bulk.done;

    let mut close = el()
        .key("bulk-artwork-close")
        .role("button")
        .label("Close official artwork")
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
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_bulk_artwork(tx));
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
                    text("Apply official artwork")
                        .font(type_::TITLE)
                        .color(t.fg),
                )
                .child(
                    text(if started {
                        format!(
                            "{} · Nothing is changed in Steam.",
                            game_count(bulk.rows.len())
                        )
                    } else {
                        "Choose a scope. Nothing is changed in Steam.".to_owned()
                    })
                    .font(type_::BODY)
                    .color(t.fg_muted)
                    .wrap(),
                ),
        )
        .child(close);

    let body = if started {
        results_body(s, bulk, t, window_height)
    } else {
        scope_body(s, bulk, t)
    };

    let mut actions = row().w_full().gap(8.0).flex_wrap().center_y();
    if started {
        actions = actions.child(text(summary(bulk)).font(type_::METADATA).color(
            if bulk.failed_count() > 0 {
                t.warning
            } else {
                t.fg_muted
            },
        ));
    }
    actions = actions.child(spacer());
    let mut cancel = button_with_label(
        if done {
            "bulk-artwork-done"
        } else {
            "bulk-artwork-cancel"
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
        cancel = cancel.on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_bulk_artwork(tx));
    }
    actions = actions.child(cancel);

    if !done && !started {
        let count = s.bulk_artwork_targets().len();
        let mut run = button_with_label(
            "bulk-artwork-run",
            format!(
                "Apply to {} {}",
                count,
                if count == 1 { "game" } else { "games" }
            ),
            Variant::Primary,
            t,
        );
        if count == 0 {
            run = run.disabled(true).opacity(0.6);
        } else {
            run = run.on_press(|s: &mut AppState| s.run_bulk_artwork());
        }
        actions = actions.child(run);
    }

    let mut panel = col()
        .key("bulk-artwork-dialog")
        .role("dialog")
        .label("Apply official artwork")
        .directional_focus()
        .modal_tx(true, |s: &mut AppState, tx| s.close_bulk_artwork(tx))
        .w(width)
        .padding(20.0)
        .gap(16.0)
        .radius(RADIUS_CARD)
        .fill(t.surface)
        .border(1.0, t.line)
        .shadow(18.0, 48.0, t.window.alpha(0.6))
        .child(header)
        .child(body);
    if busy && bulk.total > 0 {
        panel = panel.child(progress_bar(bulk, t, width));
    }
    let panel = panel.child(actions);

    Some(
        el().key("bulk-artwork-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.55))
            .center()
            .child(panel),
    )
}

fn game_count(count: usize) -> String {
    format!("{count} {}", if count == 1 { "game" } else { "games" })
}
