use rune::{El, ScrollSpec, col, el, row, text, text_input};

use crate::app::AppState;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::ui::components::{Variant, button, status_dot};
use crate::ui::theme::{CONTROL, RADIUS, RADIUS_CARD, Theme, type_};

pub fn view(s: &AppState, t: &Theme) -> El {
    let candidates = s.filtered_candidates();
    let total = s
        .library
        .as_ref()
        .map_or(0, |library| library.candidates.len());
    let roots = s.roots.as_ref().map_or(0, Vec::len);
    let scanning = s.scan.is_some();

    col()
        .key("library-screen")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(16.0)
        .child(header(s, t, total, roots, scanning))
        .child(status_rail(s, t))
        .child(toolbar(s, t, candidates.len(), scanning))
        .child(body(s, t, candidates))
}

fn header(_s: &AppState, t: &Theme, total: usize, roots: usize, scanning: bool) -> El {
    let count = match total {
        1 => "1 game".to_owned(),
        count => format!("{count} games"),
    };
    let roots_label = match roots {
        1 => "1 scan folder".to_owned(),
        count => format!("{count} scan folders"),
    };

    let mut actions = row().gap(8.0).center_y();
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

fn toolbar(s: &AppState, t: &Theme, shown: usize, scanning: bool) -> El {
    let search = row()
        .key("search-wrap")
        .h(CONTROL)
        .grow(1.0)
        .max_w(320.0)
        .min_w(160.0)
        .px(12.0)
        .center_y()
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line)
        .child(
            text_input(&s.query, type_::BODY)
                .key("library-search")
                .label("Search games")
                .grow(1.0)
                .placeholder("Search games", t.fg_faint)
                .on_edit(|s: &mut AppState| &mut s.query),
        );

    let mut bar = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .flex_wrap()
        .child(search);
    bar = bar.child(button("filter-status", "All games", Variant::Secondary, t).opacity(0.75));
    bar = bar.child(button("sort", "Title", Variant::Secondary, t).opacity(0.75));
    if scanning {
        bar = bar.child(text("Scanning").font(type_::METADATA).color(t.accent));
    }
    bar.child(
        text(format!("{shown} shown"))
            .font(type_::METADATA)
            .color(t.fg_faint),
    )
}

fn body(s: &AppState, t: &Theme, candidates: Vec<&ScanCandidate>) -> El {
    let roots = s.roots.as_ref().map(Vec::len).unwrap_or(0);
    let total = s
        .library
        .as_ref()
        .map_or(0, |library| library.candidates.len());

    if let Some(error) = &s.startup_error {
        return error_state(t, "DeckLink could not start", error);
    }
    if s.library_loading && s.library.is_none() {
        return skeleton(t);
    }
    if roots == 0 {
        return empty_state(
            t,
            "Add a folder to find games",
            "DeckLink scans approved folders for local games.",
            "+",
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
    if candidates.is_empty() {
        return empty_state(
            t,
            "No games match your search",
            "Clear the search field to see the whole library.",
            "?",
        );
    }

    let cards: Vec<El> = candidates
        .into_iter()
        .map(|candidate| card(candidate, t))
        .collect();
    col()
        .key("library-shelf")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(
            el().key("library-grid")
                .w_full()
                .auto_fill_columns(196.0)
                .gaps(20.0, 16.0)
                .children(cards),
        )
}

fn card(candidate: &ScanCandidate, t: &Theme) -> El {
    let tone = cover_tone(&candidate.title, t);
    let (tone_color, status) = match candidate.status {
        CandidateStatus::Discovered => (t.fg_faint, "Not imported"),
        CandidateStatus::InSteam => (t.success, "In Steam"),
        CandidateStatus::Conflict => (t.warning, "Steam name conflict"),
        CandidateStatus::Unavailable => (t.danger, "Executable unavailable"),
    };
    col()
        .key(format!("game-{}", candidate.id))
        .role("group")
        .label(candidate.title.clone())
        .w_full()
        .h_fit()
        .gap(8.0)
        .child(
            col()
                .w_full()
                .aspect_ratio(2.0 / 3.0)
                .radius(RADIUS_CARD)
                .clip_rounded(RADIUS_CARD)
                .border(1.0, t.line_subtle)
                .fill(tone)
                .padding(14.0)
                .justify_end()
                .gap(6.0)
                .child(text("DECKLINK").font(type_::LABEL).color(t.fg_faint))
                .child(
                    text(candidate.title.clone())
                        .font(type_::TITLE)
                        .color(t.fg)
                        .wrap()
                        .max_lines(4),
                ),
        )
        .child(
            text(candidate.title.clone())
                .font(type_::CARD)
                .color(t.fg)
                .max_lines(2)
                .wrap_anywhere(),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(status_dot(tone_color))
                .child(text(status).font(type_::METADATA).color(tone_color)),
        )
}

fn cover_tone(title: &str, t: &Theme) -> rune::Color {
    let hash = title.as_bytes().iter().fold(0u32, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(u32::from(*byte))
    });
    t.cover[(hash as usize) % t.cover.len()]
}

fn skeleton(t: &Theme) -> El {
    let cards: Vec<El> = (0..10)
        .map(|index| {
            el().key(format!("skeleton-{index}"))
                .w_full()
                .aspect_ratio(2.0 / 3.0)
                .radius(RADIUS_CARD)
                .fill(t.raised)
        })
        .collect();
    col()
        .key("library-skeleton")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(
            el().key("library-skeleton-grid")
                .w_full()
                .auto_fill_columns(196.0)
                .gaps(20.0, 16.0)
                .children(cards),
        )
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
            el().size(44.0, 44.0)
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
