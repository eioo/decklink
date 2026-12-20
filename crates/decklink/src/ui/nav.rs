use rune::{El, col, row, spacer};

use crate::app::{AppState, Screen};
use crate::ui::components::nav_button;
use crate::ui::icons::{LIBRARY, SETTINGS};
use crate::ui::theme::{RAIL, Theme, type_};
use rune::Cursor;
use rune::text;

pub fn rail(s: &AppState, t: &Theme) -> El {
    col()
        .key("nav")
        .role("toolbar")
        .label("Screens")
        .focus_group()
        .w(RAIL)
        .h_full()
        .py(8.0)
        .gap(8.0)
        .items_center()
        .fill(t.surface)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line)
        .child(nav_button(
            "nav-library",
            "Library",
            &LIBRARY,
            s.screen == Screen::Library,
            t,
        ))
        .child(spacer())
        .child(nav_button(
            "nav-settings",
            "Settings",
            &SETTINGS,
            s.screen == Screen::Settings,
            t,
        ))
}

pub fn mobile(s: &AppState, t: &Theme) -> El {
    let item =
        |key: &'static str, label: &'static str, glyph: &'static rune::Icon, screen: Screen| {
            let active = s.screen == screen;
            let mut button = row()
                .key(key)
                .role("button")
                .label(label)
                .focusable(true)
                .press_on_return()
                .focus_ring(2.0, -2.0, t.focus)
                .h(40.0)
                .px(12.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .cursor(Cursor::Pointer)
                .hover_fill(t.raised)
                .on_press(move |s: &mut AppState| {
                    if screen == Screen::Settings {
                        s.open_settings();
                    } else {
                        s.screen = screen;
                    }
                })
                .child(rune::icon(glyph, 20.0).color(if active { t.accent } else { t.fg_muted }))
                .child(text(label).font(type_::COMPACT).color(if active {
                    t.accent
                } else {
                    t.fg_muted
                }));
            if active {
                button = button.fill(t.raised);
            }
            button
        };

    row()
        .key("nav-mobile")
        .w_full()
        .h(48.0)
        .px(8.0)
        .gap(4.0)
        .center_y()
        .fill(t.surface)
        .border_sides([0.0, 0.0, 0.0, 1.0], t.line)
        .child(item("nav-library", "Library", &LIBRARY, Screen::Library))
        .child(item(
            "nav-settings",
            "Settings",
            &SETTINGS,
            Screen::Settings,
        ))
}
