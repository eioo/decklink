use std::rc::Rc;

use rune::{El, ScrollSpec, col, row, text};

use self::card::{grid, grid_plain, list, list_plain};
use crate::app::AppState;
use crate::discovery::candidate::CandidateStatus;
use crate::ui::components::{Variant, button, button_with_label, status_dot};
use crate::ui::theme::{Theme, type_};

mod card;
mod errors;
mod footer;
mod item;
mod report;
mod status;
mod toolbar;

pub fn view(s: &AppState, t: &Theme, narrow: bool, width: f32) -> El {
    let groups = s.groups();
    let total = s.total_group_count();
    let roots = s.roots.value().map_or(0, Vec::len);
    let scanning = s.scan.is_some();

    let mut screen = col()
        .key("library-content")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(if narrow { 16.0 } else { 24.0 })
        .gap(if narrow { 12.0 } else { 16.0 })
        .child(header(s, t, total, roots, scanning))
        .child(status::rail(s, t));
    if let Some(banners) = errors::view(s, t) {
        screen = screen.child(banners);
    }
    screen = screen
        .child(toolbar::view(s, t, narrow, groups.len(), scanning))
        .child(body(s, t, groups, total, roots, shelf_width(width, narrow)));

    let mut outer = col().key("library-screen").w_full().h_full().child(screen);
    if s.selection_mode {
        outer = outer.child(footer::view(s, t, narrow));
    }
    outer
}

fn header(s: &AppState, t: &Theme, total: usize, roots: usize, scanning: bool) -> El {
    let count = match total {
        1 => "1 game".to_owned(),
        count => format!("{count} games"),
    };
    let roots_label = match roots {
        1 => "1 scan folder".to_owned(),
        count => format!("{count} scan folders"),
    };
    let selectable = s.library.as_ref().is_some_and(|library| {
        library
            .candidates
            .iter()
            .any(|candidate| candidate.status == CandidateStatus::Discovered)
    });

    let mut actions = row().gap(8.0).center_y().flex_wrap();
    if selectable || s.selection_mode {
        actions = actions.child(
            button(
                "selection-toggle",
                if s.selection_mode {
                    "Exit selection"
                } else {
                    "Select games"
                },
                Variant::Secondary,
                t,
            )
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.toggle_selection_mode(tx)),
        );
    }
    if scanning {
        actions = actions.child(
            button("cancel-scan", "Cancel scan", Variant::Secondary, t)
                .on_press(|s: &mut AppState| s.cancel_scan()),
        );
    } else {
        actions = actions.child(
            button("rescan", "Rescan", Variant::Secondary, t)
                .on_press(|s: &mut AppState| s.rescan()),
        );
    }
    let artwork_count = total;
    let mut artwork = button(
        "apply-official-artwork",
        "Apply official artwork",
        Variant::Secondary,
        t,
    );
    if artwork_count == 0
        || s.report.open
        || s.batch.open
        || s.bulk_artwork.open
        || s.artwork_ui.busy()
        || s.artwork_ui.selections.loading()
    {
        artwork = artwork.disabled(true).opacity(0.6);
    } else {
        artwork = artwork.on_press(|s: &mut AppState| s.open_bulk_artwork());
    }
    actions = actions.child(artwork);

    let selected_count = s.selected_count();
    let review_label = match selected_count {
        0 => "Import all".to_owned(),
        1 => "Import 1 game".to_owned(),
        count => format!("Import {count} games"),
    };
    let review_count = s.review_import_count();
    let mut review = button_with_label("review-import", review_label, Variant::Primary, t);
    if review_count == 0 || s.report.open || s.batch.open {
        review = review.disabled(true).opacity(0.6);
    } else {
        review = review.on_press(|s: &mut AppState| s.open_batch_import_review());
    }
    actions = actions.child(review);

    row()
        .w_full()
        .gap(16.0)
        .items_end()
        .child(
            col()
                .key("library-title")
                .gap(4.0)
                .grow(1.0)
                .min_w(0.0)
                .child(text("Library").font(type_::PAGE).color(t.fg))
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(text(count).font(type_::METADATA).color(t.fg_muted))
                        .child(status_dot(t.line_hover))
                        .child(text(roots_label).font(type_::METADATA).color(t.fg_muted)),
                ),
        )
        .child(actions)
}

fn shelf_width(width: f32, narrow: bool) -> f32 {
    let rail = if width < 768.0 { 0.0 } else { 56.0 };
    let padding = if narrow { 16.0 } else { 24.0 };
    // The shelf's scroll area reserves its bar gutter from the viewport, so the
    // virtual grid must size its columns to that reduced width.
    (width - rail - padding * 2.0 - crate::ui::scroll::GUTTER).max(1.0)
}

fn body(
    s: &AppState,
    t: &Theme,
    groups: Rc<Vec<crate::app::library_view::LibraryGroup>>,
    total: usize,
    roots: usize,
    shelf_width: f32,
) -> El {
    if let Some(error) = &s.startup_error {
        return error_state(t, "DeckLink could not start", error);
    }
    if s.library_loading && s.library.is_none() {
        return skeleton(t);
    }
    if roots == 0 && total == 0 {
        return empty_state(
            t,
            "Add a folder to find games",
            "DeckLink scans approved folders for local games.",
            "+",
        )
        .child(
            button("open-settings", "Open Settings", Variant::Primary, t)
                .on_press(|s: &mut AppState| s.open_settings()),
        );
    }
    if total == 0 {
        return empty_state(
            t,
            "No games found",
            "Rescan, or add another folder with games.",
            "0",
        );
    }
    if groups.is_empty() {
        return empty_state(
            t,
            "No games match your filters",
            "Clear the search or choose another filter.",
            "?",
        );
    }

    let content = match s.view_mode() {
        crate::app::library_view::LibraryView::Grid if s.report.open => grid_plain(s, t, &groups),
        crate::app::library_view::LibraryView::Grid => grid(s, t, groups, shelf_width),
        crate::app::library_view::LibraryView::List if s.report.open => list_plain(s, t, &groups),
        crate::app::library_view::LibraryView::List => list(t, groups),
    };
    let mut shelf = col()
        .key("library-shelf")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default());
    if s.report.open {
        shelf = shelf.child(report::view(s, t));
    }
    crate::ui::scroll::scroll_area(shelf.child(content), "library-shelf", t)
        .w_full()
        .min_w(0.0)
        .grow(1.0)
        .min_h(0.0)
}

fn skeleton(t: &Theme) -> El {
    let cards: Vec<El> = (0..10).map(|index| el_card_skeleton(index, t)).collect();
    col()
        .key("library-skeleton")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(
            rune::el()
                .key("library-skeleton-grid")
                .w_full()
                .auto_fill_columns(196.0)
                .gaps(20.0, 16.0)
                .children(cards),
        )
}

fn el_card_skeleton(index: usize, t: &Theme) -> El {
    rune::el()
        .key(format!("skeleton-{index}"))
        .w_full()
        .aspect_ratio(2.0 / 3.0)
        .radius(crate::ui::theme::RADIUS_CARD)
        .fill(t.raised)
}

fn empty_state(t: &Theme, title: &str, detail: &str, glyph: &str) -> El {
    col()
        .key("library-empty")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .center()
        .gap(12.0)
        .child(
            rune::el()
                .size(44.0, 44.0)
                .center()
                .radius(8.0)
                .fill(t.raised)
                .child(text(glyph).font(type_::TITLE).color(t.fg_faint)),
        )
        .child(text(title).font(type_::TITLE).color(t.fg))
        .child(text(detail).font(type_::BODY).color(t.fg_muted))
}

fn error_state(t: &Theme, title: &str, detail: &str) -> El {
    col()
        .key("library-error")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .center()
        .gap(10.0)
        .child(text(title).font(type_::TITLE).color(t.danger))
        .child(text(detail).font(type_::BODY).color(t.fg_muted))
}
