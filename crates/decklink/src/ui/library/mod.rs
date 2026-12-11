use std::rc::Rc;

use rune::{El, ScrollSpec, col, row, text};

use self::card::{grid, list};
use crate::app::AppState;
use crate::discovery::candidate::CandidateStatus;
use crate::ui::components::{Variant, button, status_dot};
use crate::ui::theme::{Theme, type_};

mod card;
mod footer;
mod toolbar;

pub fn view(s: &AppState, t: &Theme, narrow: bool, width: f32) -> El {
    let groups = s.groups();
    let total = s.total_group_count();
    let roots = s.roots.as_ref().map_or(0, Vec::len);
    let scanning = s.scan.is_some();

    let mut screen = col()
        .key("library-screen")
        .w_full()
        .h_full()
        .padding(if narrow { 16.0 } else { 24.0 })
        .gap(if narrow { 12.0 } else { 16.0 })
        .child(header(s, t, total, roots, scanning))
        .child(status_rail(s, t))
        .child(toolbar::view(s, t, narrow, groups.len(), scanning))
        .child(body(s, t, groups, total, roots, shelf_width(width, narrow)));

    if s.selection_mode {
        screen = screen.child(footer::view(s, t));
    }
    screen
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

    let mut actions = row().gap(8.0).center_y();
    if selectable || s.selection_mode {
        let (key, label) = if s.selection_mode {
            ("exit-selection", "Exit selection")
        } else {
            ("select-games", "Select games")
        };
        actions = actions.child(
            button(key, label, Variant::Secondary, t)
                .on_press(|s: &mut AppState| s.toggle_selection_mode()),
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

fn status_rail(s: &AppState, t: &Theme) -> El {
    let (color, message) = if let Some(error) = &s.startup_error {
        (t.danger, error.clone())
    } else if let Some(error) = &s.library_error {
        (t.danger, error.clone())
    } else if let Some(error) = &s.roots_error {
        (t.danger, error.clone())
    } else if let Some(scan) = &s.scan {
        (
            t.accent,
            format!(
                "Scanning · {} candidates found",
                scan.progress.candidates_found
            ),
        )
    } else if let Some(notice) = &s.scan_notice {
        (t.fg_muted, notice.clone())
    } else if let Some(library) = &s.library {
        if let Some(warning) = library.warnings.first() {
            (t.warning, warning.clone())
        } else if let Some(scanned) = &library.scanned_at {
            (t.fg_faint, format!("Last scan {scanned}"))
        } else {
            (t.fg_faint, "Ready".to_owned())
        }
    } else {
        (t.fg_faint, "Loading library".to_owned())
    };

    row()
        .key("library-status")
        .w_full()
        .h(22.0)
        .gap(8.0)
        .center_y()
        .child(status_dot(color))
        .child(
            text(message)
                .font(type_::METADATA)
                .color(color)
                .max_lines(1),
        )
}

fn shelf_width(width: f32, narrow: bool) -> f32 {
    let rail = if width < 768.0 { 0.0 } else { 56.0 };
    let padding = if narrow { 16.0 } else { 24.0 };
    (width - rail - padding * 2.0).max(1.0)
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
        crate::app::library_view::LibraryView::Grid => grid(s, t, groups, shelf_width),
        crate::app::library_view::LibraryView::List => list(t, groups),
    };
    col()
        .key("library-shelf")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(content)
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
