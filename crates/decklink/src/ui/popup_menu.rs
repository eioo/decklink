//! In-window pop-up menu fallback for platforms without native menus.
//!
//! Rune's native pop-up menus are unavailable on Linux, so select triggers delivered
//! through `Tx::popup_menu` are drawn here until they are dismissed or picked.

use rune::{Color, Cursor, El, PopupEntry, PopupMenuRequest, col, el, icon, row, text};

use crate::app::AppState;
use crate::ui::icons::{CHECK, CHEVRON_RIGHT};
use crate::ui::theme::{RADIUS, Theme, type_};

const ITEM_HEIGHT: f32 = 36.0;
const MENU_GAP: f32 = 4.0;
const MENU_PADDING: f32 = 4.0;
const MIN_WIDTH: f32 = 180.0;
const VIEW_MARGIN: f32 = 8.0;

pub fn layers(s: &AppState, t: &Theme, width: f32, height: f32) -> Vec<El> {
    let Some(request) = &s.menu.request else {
        return Vec::new();
    };
    if !request.is_open() {
        return Vec::new();
    }

    let entries = request.menu().entries();
    let scrim = el()
        .key("popup-menu-scrim")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::TRANSPARENT);

    let menu = menu(request, entries, t, width, height);
    vec![scrim, menu]
}

fn menu(
    request: &PopupMenuRequest,
    entries: &[PopupEntry],
    t: &Theme,
    width: f32,
    height: f32,
) -> El {
    let item_count = entries.len() as f32;
    let menu_width = request
        .min_width()
        .max(MIN_WIDTH)
        .min((width - VIEW_MARGIN * 2.0).max(MIN_WIDTH));
    let menu_height = item_count * ITEM_HEIGHT + MENU_PADDING * 2.0;

    let (anchor_x, anchor_y, _anchor_w, anchor_h) = request.anchor_rect().map_or_else(
        || {
            let point = request.point();
            (point.x, point.y, 0.0, 0.0)
        },
        |[x, y, w, h]| (x, y, w, h),
    );
    let x = anchor_x
        .min(width - menu_width - VIEW_MARGIN)
        .max(VIEW_MARGIN);
    let below = anchor_y + anchor_h + MENU_GAP;
    let y = if below + menu_height <= height - VIEW_MARGIN {
        below
    } else {
        (anchor_y - menu_height - MENU_GAP).max(VIEW_MARGIN)
    };

    // A real modal so the D-pad, Enter and Escape stay in the picker and the
    // shelf behind it cannot take focus while it is open.
    let mut body = col()
        .key("popup-menu")
        .role("menu")
        .label("Choose an option")
        .focus_group()
        .modal_tx(true, |s: &mut AppState, tx: &mut rune::Tx| {
            s.menu.close();
            tx.resolve_popup_menu(None);
        })
        .pin(Some(x), Some(y), None, None)
        .w(menu_width)
        .padding(MENU_PADDING)
        .gap(2.0)
        .radius(RADIUS)
        .fill(t.surface)
        .border(1.0, t.line)
        .shadow(18.0, 28.0, t.window.alpha(0.55));

    let initial = entries
        .iter()
        .position(|entry| matches!(entry, PopupEntry::Item(item) if item.is_checked()))
        .or_else(|| {
            entries
                .iter()
                .position(|entry| matches!(entry, PopupEntry::Item(item) if item.is_enabled()))
        });
    for (index, entry) in entries.iter().enumerate() {
        body = body.child(match entry {
            PopupEntry::Item(item) => item_row(
                item.id(),
                item.title(),
                item.is_enabled(),
                item.is_checked(),
                initial == Some(index),
                t,
            ),
            PopupEntry::Separator => el().w_full().h(1.0).my(2.0).fill(t.line_subtle),
            PopupEntry::Submenu {
                title,
                enabled: false,
                ..
            } => submenu_row(title, false, t),
            PopupEntry::Submenu { title, .. } => submenu_row(title, true, t),
            _ => el(),
        });
    }
    body
}

fn item_row(id: &str, title: &str, enabled: bool, checked: bool, initial: bool, t: &Theme) -> El {
    let id = id.to_owned();
    let mut line = row()
        .key(format!("popup-menu-item-{id}"))
        .role("menuitemradio")
        .label(title.to_owned())
        .checked(checked)
        .h(ITEM_HEIGHT)
        .w_full()
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(4.0)
        .focusable(enabled)
        .press_on_return();
    if initial {
        line = line.autofocus();
    }
    line = if checked {
        line.child(icon(&CHECK, 14.0).color(t.accent))
    } else {
        line.child(el().size(14.0, 14.0))
    };
    line = line.child(
        text(title.to_owned())
            .font(type_::COMPACT)
            .color(t.fg)
            .grow(1.0)
            .min_w(0.0)
            .max_lines(1),
    );
    if enabled {
        line.cursor(Cursor::Pointer).hover_fill(t.raised).on_press(
            move |s: &mut AppState, tx: &mut rune::Tx| {
                s.menu.close();
                tx.resolve_popup_menu(Some(&id));
            },
        )
    } else {
        line.opacity(0.5)
    }
}

fn submenu_row(title: &str, enabled: bool, t: &Theme) -> El {
    let mut line = row()
        .role("menuitem")
        .label(title.to_owned())
        .h(ITEM_HEIGHT)
        .w_full()
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(4.0)
        .child(el().size(14.0, 14.0))
        .child(
            text(title.to_owned())
                .font(type_::COMPACT)
                .color(t.fg)
                .grow(1.0)
                .min_w(0.0)
                .max_lines(1),
        )
        .child(icon(&CHEVRON_RIGHT, 14.0).color(t.fg_faint));
    if !enabled {
        line = line.opacity(0.5);
    }
    line
}
