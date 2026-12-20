use rune::{Align, Color, Cursor, El, ScrollSpec, col, el, icon, row, spacer, text, text_input};

use crate::app::AppState;
use crate::ui::components::{Variant, button, button_with_label};
use crate::ui::icons::{CHECK, CLOSE};
use crate::ui::theme::{CONTROL, RADIUS, RADIUS_CARD, Theme, type_};

pub fn view(s: &AppState, t: &Theme) -> Option<El> {
    let dialog = s.artwork_ui.match_dialog.as_ref()?;
    let group = s.inspected_group()?;
    let busy = s.artwork_ui.match_busy;

    let mut close = el()
        .key("steam-match-close")
        .role("button")
        .label("Close Steam match")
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
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_steam_match_dialog(tx));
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
                .child(text("Choose Steam match").font(type_::TITLE).color(t.fg))
                .child(
                    text(format!(
                        "Pick the Steam App ID for {}. DeckLink uses it for official artwork.",
                        group.title
                    ))
                    .font(type_::BODY)
                    .color(t.fg_muted)
                    .wrap(),
                ),
        )
        .child(close);

    let query = text_input(&dialog.query, type_::BODY)
        .align_y(Align::Center)
        .key("steam-match-query")
        .label("Steam game name")
        .single_line()
        .disabled(busy)
        .h(CONTROL)
        .px(12.0)
        .radius(RADIUS)
        .fill(t.window)
        .border(1.0, t.line)
        .on_edit(|s: &mut AppState| {
            &mut s
                .artwork_ui
                .match_dialog
                .as_mut()
                .expect("match dialog is mounted")
                .query
        });
    let can_search = !busy && !dialog.query.text.trim().is_empty();
    let mut search = button_with_label(
        "steam-match-search",
        if busy { "Searching…" } else { "Search" },
        Variant::Secondary,
        t,
    )
    .disabled(!can_search)
    .opacity(if can_search { 1.0 } else { 0.6 });
    if can_search {
        search = search.on_press(|s: &mut AppState| s.search_steam_matches());
    }
    let search_row = row()
        .w_full()
        .gap(8.0)
        .child(query.grow(1.0).min_w(0.0))
        .child(search);

    let mut results = col().w_full().gap(6.0);
    if dialog.candidates.is_empty() {
        results = results.child(
            text("No Steam match yet. Search again with a different name.")
                .font(type_::BODY)
                .color(t.fg_faint)
                .wrap(),
        );
    } else {
        for candidate in dialog.candidates.iter().take(5) {
            let mut row = el()
                .key(format!("steam-match-{}", candidate.app_id))
                .role("button")
                .label(format!(
                    "Use Steam match {} with App ID {}",
                    candidate.name, candidate.app_id
                ))
                .focusable(true)
                .press_on_return()
                .focus_ring(2.0, -2.0, t.focus)
                .w_full()
                .min_h(48.0)
                .px(12.0)
                .py(8.0)
                .gap(12.0)
                .center_y()
                .radius(RADIUS_CARD)
                .fill(t.window)
                .border(1.0, t.line)
                .hover_border(t.line_hover)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(candidate.name.clone())
                                .font(type_::COMPACT)
                                .color(t.fg)
                                .max_lines(1),
                        )
                        .child(
                            text(candidate.reason.clone())
                                .font(type_::METADATA)
                                .color(t.fg_faint)
                                .max_lines(1),
                        ),
                )
                .child(
                    text(format!("App {}", candidate.app_id))
                        .font(type_::MONO)
                        .color(t.fg_muted),
                );
            if busy {
                row = row.disabled(true).opacity(0.6);
            } else {
                let candidate = candidate.clone();
                row = row
                    .cursor(Cursor::Pointer)
                    .on_press(move |s: &mut AppState| {
                        s.choose_steam_match(candidate.clone());
                    });
            }
            results = results.child(row);
        }
    }

    let mut update = row()
        .key("steam-match-update-name")
        .role("checkbox")
        .label("Also update the game name")
        .checked(dialog.update_name)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .h(CONTROL)
        .px(4.0)
        .gap(10.0)
        .center_y()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .child(
            el().size(18.0, 18.0)
                .center()
                .radius(4.0)
                .fill(if dialog.update_name {
                    t.accent
                } else {
                    t.window
                })
                .border(1.0, if dialog.update_name { t.accent } else { t.line })
                .children(if dialog.update_name {
                    vec![icon(&CHECK, 14.0).color(t.accent_ink)]
                } else {
                    Vec::new()
                }),
        )
        .child(
            text("Also update the game name")
                .font(type_::BODY)
                .color(t.fg_muted),
        );
    if busy {
        update = update.disabled(true).opacity(0.6);
    } else {
        update = update
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut AppState| s.toggle_steam_match_update_name());
    }

    let mut body = col()
        .key("steam-match-body")
        .w_full()
        .gap(12.0)
        .max_h(320.0)
        .scroll(ScrollSpec::default())
        .child(search_row);
    if let Some(error) = &dialog.error {
        body = body.child(
            text(error.clone())
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }
    body = body.child(results).child(update);
    let body = crate::ui::scroll::scroll_area(body, "steam-match-body", t).w_full();

    let footer = row().w_full().gap(8.0).center_y().child(spacer()).child(
        button("steam-match-cancel", "Cancel", Variant::Ghost, t)
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_steam_match_dialog(tx)),
    );

    let panel = col()
        .key("steam-match-dialog")
        .role("dialog")
        .label("Choose Steam match")
        .directional_focus()
        .modal_tx(true, |s: &mut AppState, tx| s.close_steam_match_dialog(tx))
        .w(480.0)
        .padding(20.0)
        .gap(16.0)
        .radius(RADIUS_CARD)
        .fill(t.surface)
        .border(1.0, t.line)
        .shadow(18.0, 48.0, t.window.alpha(0.6))
        .child(header)
        .child(body)
        .child(footer);

    Some(
        el().key("steam-match-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.5))
            .center()
            .child(panel),
    )
}
