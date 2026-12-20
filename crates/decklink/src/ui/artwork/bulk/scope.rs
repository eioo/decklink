use rune::{El, col, el, row, text};

use super::game_count;
use crate::app::AppState;
use crate::app::artwork_bulk::{BulkArtworkScope, BulkArtworkState};
use crate::ui::theme::{RADIUS, Theme, type_};

pub(super) fn scope_body(s: &AppState, bulk: &BulkArtworkState, t: &Theme) -> El {
    let (selected, missing, all) = s.bulk_artwork_scope_counts();
    let mut options = col().w_full().gap(8.0);
    if selected > 0 {
        options = options.child(scope_option(
            bulk,
            BulkArtworkScope::Selected,
            "Selected games",
            "May replace saved artwork for selected games.",
            selected,
            t,
        ));
    }
    options = options
        .child(scope_option(
            bulk,
            BulkArtworkScope::Missing,
            "Only games missing artwork",
            "Games with no saved artwork. Leaves partial and custom sets untouched.",
            missing,
            t,
        ))
        .child(scope_option(
            bulk,
            BulkArtworkScope::All,
            "All games",
            "May replace artwork already saved in DeckLink.",
            all,
            t,
        ));
    let mut body = col().w_full().gap(12.0).child(
        text("Library-wide options ignore search and filters.")
            .font(type_::METADATA)
            .color(t.fg_muted)
            .wrap(),
    );
    body = body.child(options);
    if let Some(error) = &bulk.error {
        body = body.child(
            text(error.clone())
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }
    body
}

fn scope_option(
    bulk: &BulkArtworkState,
    scope: BulkArtworkScope,
    label: &'static str,
    detail: &'static str,
    count: usize,
    t: &Theme,
) -> El {
    let active = bulk.scope == scope;
    let mut marker = el()
        .size(16.0, 16.0)
        .center()
        .radius(8.0)
        .border(1.0, if active { t.accent } else { t.line_hover });
    if active {
        marker = marker.child(el().size(8.0, 8.0).radius(4.0).fill(t.accent));
    }
    row()
        .key(format!("bulk-artwork-scope-{}", scope_key(scope)))
        .role("radio")
        .checked(active)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .w_full()
        .gap(10.0)
        .items_start()
        .padding(12.0)
        .radius(RADIUS)
        .fill(if active { t.surface } else { t.sunken })
        .border(1.0, if active { t.accent } else { t.line })
        .hover_fill(t.raised)
        .on_press(move |s: &mut AppState| s.set_bulk_artwork_scope(scope))
        .child(marker)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(label).font(type_::COMPACT).color(t.fg))
                .child(text(detail).font(type_::METADATA).color(t.fg_muted).wrap()),
        )
        .child(
            text(game_count(count))
                .font(type_::METADATA)
                .color(t.fg_faint)
                .max_lines(1),
        )
}

fn scope_key(scope: BulkArtworkScope) -> &'static str {
    match scope {
        BulkArtworkScope::Selected => "selected",
        BulkArtworkScope::Missing => "missing",
        BulkArtworkScope::All => "all",
    }
}
