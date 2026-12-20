use rune::{Align, Color, Cursor, El, el, icon, row, text, text_input};

use crate::app::AppState;
use crate::app::library_view::{LibraryFilter, LibraryView};
use crate::ui::components::icon_button;
use crate::ui::icons::{GRID, LIST, SEARCH, SHIELD};
use crate::ui::theme::{COMPACT_CONTROL, RADIUS, Theme, type_};

pub fn view(s: &AppState, t: &Theme, narrow: bool, shown: usize, scanning: bool) -> El {
    let search = row()
        .key("search-wrap")
        .h(COMPACT_CONTROL)
        .grow(1.0)
        .min_w(180.0)
        .max_w(320.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line)
        .child(icon(&SEARCH, 16.0).color(t.fg_faint))
        .child(
            text_input(&s.query, type_::BODY)
                .align_y(Align::Center)
                .key("library-search")
                .label("Search games")
                .grow(1.0)
                .placeholder("Search games", t.fg_faint)
                .on_edit(|s: &mut AppState| &mut s.query),
        );

    let filters = LibraryFilter::ALL.into_iter().filter(|filter| {
        *filter != LibraryFilter::Conflict || s.filter_available(LibraryFilter::Conflict)
    });
    let artwork_available =
        !s.artwork_ui.selections.loading() && s.artwork_ui.selections.error().is_none();
    let mut missing_artwork =
        compact_button("missing-artwork", "Missing artwork", s.missing_artwork(), t)
            .disabled(!artwork_available)
            .opacity(if artwork_available { 1.0 } else { 0.6 });
    if artwork_available {
        missing_artwork = missing_artwork.on_press(|s: &mut AppState| s.toggle_missing_artwork());
    }
    let needs_sync = compact_button("needs-sync", "Needs sync", s.needs_sync(), t)
        .on_press(|s: &mut AppState| s.toggle_needs_sync());

    let left = row()
        .grow(1.0)
        .min_w(0.0)
        .gap(8.0)
        .center_y()
        .child(search)
        .child(
            row()
                .key("status-filters")
                .gap(4.0)
                .center_y()
                .children(filters.map(|filter| filter_choice(filter, s.filter() == filter, t))),
        )
        .child(
            el().key("toolbar-divider")
                .w(1.0)
                .h(20.0)
                .shrink_by(0.0)
                .fill(t.line),
        )
        .child(missing_artwork)
        .child(needs_sync);

    let mut right = row().gap(8.0).center_y();
    right = right.child(
        compact_button("sort", s.sort().label(), false, t)
            .on_press(|s: &mut AppState| s.cycle_sort()),
    );

    if !narrow {
        right = right.child(
            compact_button("density", s.density().label(), false, t)
                .on_press(|s: &mut AppState| s.cycle_density()),
        );
    }

    let mut report = icon_button(
        "library-report",
        if s.report.open {
            "Hide discovery report"
        } else {
            "Discovery report"
        },
        &SHIELD,
        COMPACT_CONTROL,
        if s.report.open { t.fg } else { t.fg_muted },
        t.raised,
        t.focus,
    )
    .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.toggle_report(tx));
    if s.report.open {
        report = report.fill(t.raised).border(1.0, t.line_hover);
    }
    right = right.child(report);

    let (glyph, label) = match s.view_mode() {
        LibraryView::Grid => (&LIST, "Switch to list view"),
        LibraryView::List => (&GRID, "Switch to grid view"),
    };
    right = right.child(
        el().key("view-toggle")
            .role("button")
            .label(label)
            .focusable(true)
            .press_on_return()
            .focus_ring(2.0, -2.0, t.focus)
            .size(COMPACT_CONTROL, COMPACT_CONTROL)
            .center()
            .radius(RADIUS)
            .cursor(Cursor::Pointer)
            .hover_fill(t.raised)
            .on_press(|s: &mut AppState| s.toggle_view())
            .child(icon(glyph, 18.0).color(t.fg_muted)),
    );

    if scanning {
        right = right.child(text("Scanning").font(type_::METADATA).color(t.accent));
    }
    right = right.child(
        text(format!("{shown} shown"))
            .font(type_::METADATA)
            .color(t.fg_faint),
    );

    row()
        .key("library-toolbar")
        .w_full()
        .gap(20.0)
        .center_y()
        .flex_wrap()
        .justify_between()
        // Keep Left/Right inside the toolbar so moving past the filter toggles
        // lands on the aligned right-hand controls instead of a diagonal card.
        .directional_focus()
        .child(left)
        .child(right)
}

fn filter_choice(filter: LibraryFilter, active: bool, t: &Theme) -> El {
    let (label, accessible) = match filter {
        LibraryFilter::All => ("All", "All games"),
        LibraryFilter::New => ("Not imported", "Not imported"),
        LibraryFilter::InSteam => ("In Steam", "In Steam"),
        LibraryFilter::Conflict => ("Conflict", "Steam name conflict"),
    };
    let mut choice = el()
        .key(format!("filter-{}", filter_label(filter)))
        .role("button")
        .label(accessible)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .h(COMPACT_CONTROL)
        .px(10.0)
        .center()
        .radius(RADIUS)
        .cursor(Cursor::Pointer)
        .hover_fill(t.raised)
        .on_press(move |s: &mut AppState| s.set_filter(filter))
        .child(
            text(label)
                .font(type_::METADATA)
                .color(if active { t.fg } else { t.fg_muted }),
        );
    if active {
        choice = choice.fill(t.raised).border(1.0, t.line_hover);
    }
    choice
}

fn filter_label(filter: LibraryFilter) -> &'static str {
    match filter {
        LibraryFilter::All => "all",
        LibraryFilter::New => "new",
        LibraryFilter::InSteam => "in-steam",
        LibraryFilter::Conflict => "conflict",
    }
}

fn compact_button(key: &'static str, label: &'static str, active: bool, t: &Theme) -> El {
    let mut control = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .h(COMPACT_CONTROL)
        .px(10.0)
        .center()
        .radius(RADIUS)
        .cursor(Cursor::Pointer)
        .fill(if active { t.raised } else { Color::TRANSPARENT })
        .hover_fill(t.raised)
        .child(text(label).font(type_::METADATA).color(t.fg_muted));
    if active {
        control = control.border(1.0, t.line_hover);
    }
    control
}
