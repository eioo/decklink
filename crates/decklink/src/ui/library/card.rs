use std::borrow::Cow;
use std::rc::Rc;

use rune::{Color, Cursor, El, GrowthSpec, col, el, icon, row, text};

use crate::app::AppState;
use crate::app::library_view::LibraryGroup;
use crate::ui::components::status_dot;
use crate::ui::cover::{CoverSpec, cover};
use crate::ui::icons::CHECK;
use crate::ui::library::item::project;
use crate::ui::theme::{RADIUS, RADIUS_CARD, Theme, type_};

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
            move |state: &AppState, index| card(state, &theme, &build_groups[index], index),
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
        .children(
            groups
                .iter()
                .enumerate()
                .map(|(index, group)| card(s, &theme, group, index)),
        )
}

/// Plain list used while the discovery report is open.
pub fn list_plain(s: &AppState, t: &Theme, groups: &[LibraryGroup]) -> El {
    let theme = *t;
    col().key("library-list").w_full().children(
        groups
            .iter()
            .enumerate()
            .map(|(index, group)| row_item(s, &theme, group, index)),
    )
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
            move |state: &AppState, index| row_item(state, &theme, &build_groups[index], index),
        )
        .virtual_overscan(1.0, 0.5)
}

fn card(s: &AppState, t: &Theme, group: &LibraryGroup, index: usize) -> El {
    let item = project(s, t, group);
    let target_id = item.target.id.clone();
    let card_key = format!("game-{}", group.id);
    let mut art = cover(
        s,
        t,
        &target_id,
        &group.title,
        CoverSpec::full_width(2.0 / 3.0)
            .radius(RADIUS_CARD)
            .icon(44.0),
    );
    if s.selection_mode {
        art = art.child(
            col()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .padding(14.0)
                .items_start()
                .child(selection_box(item.selected, item.selectable, t)),
        );
    }
    art = art.child(
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(RADIUS_CARD)
            .border(
                if item.selected { 2.0 } else { 1.0 },
                if item.selected {
                    t.accent
                } else {
                    t.line_subtle
                },
            )
            .focus_ring(3.0, -3.0, t.focus)
            .focus_ring_radius(RADIUS_CARD),
    );

    let mount_id = target_id.clone();
    let mut card = col()
        .key(card_key)
        .role(if item.active { "checkbox" } else { "group" })
        .label(group.title.clone())
        .focusable(item.active)
        .press_on_return()
        .no_focus_ring()
        .w_full()
        .h_fit()
        .gap(8.0)
        .on_mount(move |s: &mut AppState, _| s.request_artwork(&mount_id))
        .child(art)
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
                .child(status_dot(item.status.color))
                .child(
                    text(item.status.label)
                        .font(type_::METADATA)
                        .color(item.status.color),
                ),
        );

    if index == 0 {
        card = card.autofocus();
    }
    if item.active {
        card = card
            .checked(item.selected)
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

fn row_item(s: &AppState, t: &Theme, group: &LibraryGroup, index: usize) -> El {
    let item = project(s, t, group);
    let target_id = item.target.id.clone();
    let mount_id = target_id.clone();

    let mut row_item = row()
        .key(format!("game-row-{}", group.id))
        .role(if item.active { "checkbox" } else { "group" })
        .label(group.title.clone())
        .focusable(item.active)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .focus_ring_radius(RADIUS)
        .w_full()
        .h(64.0)
        .px(8.0)
        .gap(12.0)
        .center_y()
        .radius(RADIUS)
        .fill(if item.selected {
            t.raised
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(t.raised)
        .on_mount(move |s: &mut AppState, _| s.request_artwork(&mount_id))
        .child(cover(
            s,
            t,
            &target_id,
            &group.title,
            CoverSpec::fixed(36.0, 48.0).radius(4.0).icon(16.0),
        ))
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
                    text(item.target.kind.label())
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
                .child(status_dot(item.status.color))
                .child(
                    text(item.status.label)
                        .font(type_::METADATA)
                        .color(item.status.color),
                ),
        );

    if s.selection_mode {
        row_item = row_item.child(selection_box(item.selected, item.selectable, t));
    }
    if index == 0 {
        row_item = row_item.autofocus();
    }
    if item.active {
        row_item = row_item
            .checked(item.selected)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| s.toggle_selection(&target_id));
    } else {
        row_item = row_item
            .label(format!("Open details for {}", group.title))
            .role("button")
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut AppState| s.open_inspector(&target_id));
    }
    row_item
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
