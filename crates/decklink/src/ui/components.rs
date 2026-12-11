use rune::{Color, Cursor, El, Tx, el, icon, row, text};

use crate::ui::theme::{CONTROL, RADIUS, Theme, type_};

pub enum Variant {
    Primary,
    Secondary,
    Ghost,
}

pub fn button(key: &'static str, label: &'static str, variant: Variant, t: &Theme) -> El {
    let (fill, fg, hover) = match variant {
        Variant::Primary => (t.accent, t.accent_ink, t.accent_hover),
        Variant::Secondary => (t.raised, t.fg, t.line),
        Variant::Ghost => (Color::TRANSPARENT, t.fg_muted, t.raised),
    };
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .h(CONTROL)
        .px(14.0)
        .center()
        .radius(RADIUS)
        .cursor(Cursor::Pointer)
        .fill(fill)
        .hover_fill(hover)
        .child(text(label).font(type_::COMPACT).color(fg).max_lines(1))
}

pub fn icon_button(
    key: &'static str,
    label: &'static str,
    glyph: &'static rune::Icon,
    size: f32,
    color: Color,
    hover: Color,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(size, size)
        .center()
        .radius(RADIUS)
        .cursor(Cursor::Pointer)
        .hover_fill(hover)
        .child(icon(glyph, 20.0).color(color))
}

pub fn status_dot(color: Color) -> El {
    el().size(8.0, 8.0).radius(4.0).fill(color)
}

pub fn status_line(t: &Theme, color: Color, label: &str, detail: Option<&str>) -> El {
    let mut line = row()
        .gap(10.0)
        .center_y()
        .child(status_dot(color))
        .child(text(label).font(type_::COMPACT).color(color).max_lines(1));
    if let Some(detail) = detail {
        line = line.child(
            text(detail)
                .font(type_::COMPACT)
                .color(t.fg_faint)
                .max_lines(1),
        );
    }
    line
}

pub fn nav_button(
    key: &'static str,
    label: &'static str,
    glyph: &'static rune::Icon,
    active: bool,
    t: &Theme,
) -> El {
    let color = if active { t.accent } else { t.fg_muted };
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(CONTROL + 4.0, CONTROL + 4.0)
        .center()
        .radius(RADIUS)
        .cursor(Cursor::Pointer)
        .hover_fill(t.hover())
        .on_press(move |s: &mut crate::app::AppState| {
            s.screen = if key == "nav-settings" {
                crate::app::Screen::Settings
            } else {
                crate::app::Screen::Library
            };
        })
        .child(icon(glyph, 24.0).color(color));
    if active {
        button = button.fill(t.raised);
    }
    button
}

impl Theme {
    pub fn hover(self) -> Color {
        self.raised
    }
}

pub fn _tx(_: &mut Tx) {}
