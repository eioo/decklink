use std::borrow::Cow;
use std::rc::Rc;

use rune::{Color, Cursor, El, GrowthSpec, SurfaceFit, col, el, icon, row, text};

use crate::app::AppState;
use crate::app::library_view::LibraryGroup;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::ui::components::status_dot;
use crate::ui::icons::{CHECK, GAMEPAD};
use crate::ui::theme::{RADIUS, RADIUS_CARD, Theme, type_};
use crate::ui::{cover_gradient, cover_tone};

pub fn grid(s: &AppState, t: &Theme, groups: Rc<Vec<LibraryGroup>>, shelf_width: f32) -> El {
    const GAP: f32 = 16.0;
    let min_width = s.density().card_width();
    let columns = (((shelf_width + GAP) / (min_width + GAP)).floor() as usize).max(1);
    let cell_width =
        ((shelf_width - GAP * (columns.saturating_sub(1) as f32)) / columns as f32).max(1.0);
    let cell_height = cell_width * 1.5 + 68.0;

    let key_groups = Rc::clone(&groups);
    let build_groups = Rc::clone(&groups);
    let count = groups.len();
    let theme = *t;

    col()
        .key("library-grid")
        .w_full()
        .gaps(20.0, 16.0)
        .growth(GrowthSpec::default())
        .virtual_grid_cols(columns)
        .virtual_grid(
            count,
            (cell_width, cell_height),
            move |_: &AppState, index| Cow::Owned(key_groups[index].id.clone()),
            move |state: &AppState, index| card(state, &theme, &build_groups[index]),
        )
        .virtual_overscan(1.0, 0.5)
}

/// Plain grid used while the discovery report is open. The report and grid share
/// one scroll container, so the virtual window (which needs to own its scroll
/// ancestry) is replaced temporarily; normal browsing stays virtualized.
pub fn grid_plain(s: &AppState, t: &Theme, groups: &[LibraryGroup]) -> El {
    let theme = *t;
    col()
        .key("library-grid")
        .w_full()
        .auto_fill_columns(s.density().card_width())
        .gaps(20.0, 16.0)
        .children(groups.iter().map(|group| card(s, &theme, group)))
}

/// Plain list used while the discovery report is open.
pub fn list_plain(s: &AppState, t: &Theme, groups: &[LibraryGroup]) -> El {
    let theme = *t;
    col()
        .key("library-list")
        .w_full()
        .children(groups.iter().map(|group| row_item(s, &theme, group)))
}

pub fn list(t: &Theme, groups: Rc<Vec<LibraryGroup>>) -> El {
    let key_groups = Rc::clone(&groups);
    let build_groups = Rc::clone(&groups);
    let count = groups.len();
    let theme = *t;

    col()
        .key("library-list")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            68.0,
            move |_: &AppState, index| Cow::Owned(key_groups[index].id.clone()),
            move |state: &AppState, index| row_item(state, &theme, &build_groups[index]),
        )
        .virtual_overscan(1.0, 0.5)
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
    let (gradient_top, gradient_bottom) = cover_gradient(tone, t);
    let mut cover = el()
        .w_full()
        .aspect_ratio(2.0 / 3.0)
        .radius(RADIUS_CARD)
        .clip_rounded(RADIUS_CARD)
        .fill(tone)
        .gradient(gradient_top, gradient_bottom);
    if let Some(image) = image {
        cover = cover.child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        );
    } else {
        cover = cover.child(crate::ui::placeholder_overlay(
            &group.title,
            t,
            44.0,
            true,
            true,
        ));
    }
    if s.selection_mode {
        cover = cover.child(
            col()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .padding(14.0)
                .items_start()
                .child(selection_box(selected, selectable, t)),
        );
    }
    cover = cover.child(
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(RADIUS_CARD)
            .border(
                if selected { 2.0 } else { 1.0 },
                if selected { t.accent } else { t.line_subtle },
            ),
    );

    let mount_id = target_id.clone();
    let mut card = col()
        .key(format!("game-{}", group.id))
        .role(if active { "checkbox" } else { "group" })
        .label(group.title.clone())
        .focusable(active)
        .press_on_return()
        .w_full()
        .h_fit()
        .gap(8.0)
        .on_mount(move |s: &mut AppState, _| s.request_artwork(&mount_id))
        .child(cover)
        .child(
            col().w_full().child(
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
        .child(thumbnail(s, &target.id, tone, t))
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
                    text(target.kind.label())
                        .key(format!("game-row-kind-{}", group.id))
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

fn thumbnail(s: &AppState, candidate_id: &str, tone: Color, t: &Theme) -> El {
    let (gradient_top, gradient_bottom) = cover_gradient(tone, t);
    let mut thumb = el()
        .size(36.0, 48.0)
        .radius(4.0)
        .clip_rounded(4.0)
        .fill(tone)
        .gradient(gradient_top, gradient_bottom);
    if let Some(image) = s.artwork_for(candidate_id) {
        thumb = thumb.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        );
    } else {
        thumb = thumb.center().child(icon(&GAMEPAD, 16.0).color(t.fg_faint));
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
