use rune::{Color, Cursor, El, SurfaceFit, col, el, icon, row, spacer, text};

use crate::app::AppState;
use crate::app::library_view::LibraryGroup;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::ui::components::status_dot;
use crate::ui::cover_tone;
use crate::ui::icons::CHECK;
use crate::ui::theme::{RADIUS, RADIUS_CARD, Theme, type_};

const TITLE_BLOCK: f32 = 36.0;

pub fn grid(s: &AppState, t: &Theme, groups: &[LibraryGroup]) -> El {
    let cards: Vec<El> = groups.iter().map(|group| card(s, t, group)).collect();
    rune::el()
        .key("library-grid")
        .w_full()
        .auto_fill_columns(s.density().card_width())
        .gaps(20.0, 16.0)
        .children(cards)
}

pub fn list(s: &AppState, t: &Theme, groups: &[LibraryGroup]) -> El {
    let rows: Vec<El> = groups.iter().map(|group| row_item(s, t, group)).collect();
    col().key("library-list").w_full().gap(4.0).children(rows)
}

fn card(s: &AppState, t: &Theme, group: &LibraryGroup) -> El {
    let target = &group.target;
    let selected = s.selected.contains(&target.id);
    let selectable = target.status == CandidateStatus::Discovered;
    let active = s.selection_mode && selectable;
    let tone = cover_tone(&group.title, t);
    let (status_color, status) = status(target, t);
    let target_id = target.id.clone();

    let image = s.artwork_for(&target.id);
    let mut content = col()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .padding(14.0)
        .gap(6.0);
    if s.selection_mode {
        content = content.child(
            row()
                .w_full()
                .center_y()
                .child(selection_box(selected, selectable, t)),
        );
    }
    content = content.child(spacer());
    if image.is_none() {
        content = content
            .child(text("DECKLINK").font(type_::LABEL).color(t.fg_faint))
            .child(
                text(group.title.clone())
                    .font(type_::TITLE)
                    .color(t.fg)
                    .wrap()
                    .max_lines(4),
            );
    }

    let mut cover = el()
        .w_full()
        .aspect_ratio(2.0 / 3.0)
        .radius(RADIUS_CARD)
        .clip_rounded(RADIUS_CARD)
        .fill(tone);
    if let Some(image) = image {
        cover = cover.child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        );
    }
    cover = cover.child(content).child(
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(RADIUS_CARD)
            .border(
                if selected { 2.0 } else { 1.0 },
                if selected { t.accent } else { t.line_subtle },
            ),
    );

    let mut card = col()
        .key(format!("game-{}", group.id))
        .role(if active { "checkbox" } else { "group" })
        .label(group.title.clone())
        .focusable(active)
        .press_on_return()
        .w_full()
        .h_fit()
        .gap(8.0)
        .child(cover)
        .child(
            col().h(TITLE_BLOCK).child(
                text(group.title.clone())
                    .font(type_::CARD)
                    .color(t.fg)
                    .max_lines(2)
                    .wrap_anywhere(),
            ),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(status_dot(status_color))
                .child(text(status).font(type_::METADATA).color(status_color)),
        );

    if active {
        card = card
            .checked(selected)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| s.toggle_selection(&target_id));
    } else {
        card = card
            .label(format!("Open details for {}", group.title))
            .role("button")
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| s.open_inspector(&target_id));
    }
    card
}

fn row_item(s: &AppState, t: &Theme, group: &LibraryGroup) -> El {
    let target = &group.target;
    let selected = s.selected.contains(&target.id);
    let selectable = target.status == CandidateStatus::Discovered;
    let active = s.selection_mode && selectable;
    let (status_color, status) = status(target, t);
    let tone = cover_tone(&group.title, t);
    let target_id = target.id.clone();

    let mut item = row()
        .key(format!("game-row-{}", group.id))
        .role(if active { "checkbox" } else { "group" })
        .label(group.title.clone())
        .focusable(active)
        .press_on_return()
        .w_full()
        .h(64.0)
        .px(8.0)
        .gap(12.0)
        .center_y()
        .radius(RADIUS)
        .fill(if selected {
            t.raised
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(t.raised)
        .child(thumbnail(s, &target.id, tone))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text(group.title.clone())
                        .font(type_::CARD)
                        .color(t.fg)
                        .max_lines(1),
                )
                .child(
                    text(group.root.clone())
                        .font(type_::METADATA)
                        .color(t.fg_faint)
                        .max_lines(1),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(status_dot(status_color))
                .child(text(status).font(type_::METADATA).color(status_color)),
        );

    if s.selection_mode {
        item = item.child(selection_box(selected, selectable, t));
    }
    if active {
        item = item
            .checked(selected)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| s.toggle_selection(&target_id));
    } else {
        item = item
            .label(format!("Open details for {}", group.title))
            .role("button")
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| s.open_inspector(&target_id));
    }
    item
}

fn thumbnail(s: &AppState, candidate_id: &str, tone: Color) -> El {
    let mut thumb = el()
        .size(36.0, 48.0)
        .radius(4.0)
        .clip_rounded(4.0)
        .fill(tone);
    if let Some(image) = s.artwork_for(candidate_id) {
        thumb = thumb.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        );
    }
    thumb
}

fn selection_box(selected: bool, selectable: bool, t: &Theme) -> El {
    let color = if selected {
        t.accent
    } else if selectable {
        t.fg_faint
    } else {
        t.line
    };
    let mut box_el = rune::el()
        .size(28.0, 28.0)
        .radius(6.0)
        .border(1.0, color)
        .center();
    if selected {
        box_el = box_el
            .fill(t.accent)
            .child(icon(&CHECK, 16.0).color(t.accent_ink));
    }
    box_el
}

fn status(candidate: &ScanCandidate, t: &Theme) -> (Color, &'static str) {
    match candidate.status {
        CandidateStatus::Discovered => (t.fg_faint, "Not imported"),
        CandidateStatus::InSteam => (t.success, "In Steam"),
        CandidateStatus::Conflict => (t.warning, "Steam name conflict"),
        CandidateStatus::Unavailable => (t.danger, "Executable unavailable"),
    }
}
