use rune::{Color, Cursor, El, el, icon, row, text, text_input};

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
                .key("library-search")
                .label("Search games")
                .grow(1.0)
                .placeholder("Search games", t.fg_faint)
                .on_edit(|s: &mut AppState| &mut s.query),
        );

    let mut bar = row()
        .key("library-toolbar")
        .w_full()
        .gap(8.0)
        .center_y()
        .child(search)
        .child(
            row().key("status-filters").gap(4.0).center_y().children(
                LibraryFilter::ALL
                    .into_iter()
                    .map(|filter| filter_choice(filter, s.filter() == filter, t)),
            ),
        );

    bar = bar.child(rune::spacer());

    bar = bar.child(
        compact_button("sort", s.sort().label(), false, t)
            .on_press(|s: &mut AppState| s.cycle_sort()),
    );

    if !narrow {
        bar = bar.child(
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
    )
    .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.toggle_report(tx));
    if s.report.open {
        report = report.fill(t.raised).border(1.0, t.line_hover);
    }
    bar = bar.child(report);

    let (glyph, label) = match s.view_mode() {
        LibraryView::Grid => (&LIST, "Switch to list view"),
        LibraryView::List => (&GRID, "Switch to grid view"),
    };
    bar = bar.child(
        el().key("view-toggle")
            .role("button")
            .label(label)
            .focusable(true)
            .press_on_return()
            .size(COMPACT_CONTROL, COMPACT_CONTROL)
            .center()
            .radius(RADIUS)
            .cursor(Cursor::Pointer)
            .hover_fill(t.raised)
            .on_press(|s: &mut AppState| s.toggle_view())
            .child(icon(glyph, 18.0).color(t.fg_muted)),
    );

    if scanning {
        bar = bar.child(text("Scanning").font(type_::METADATA).color(t.accent));
    }
    bar.child(
        text(format!("{shown} shown"))
            .font(type_::METADATA)
            .color(t.fg_faint),
    )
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
