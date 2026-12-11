use rune::{Color, Cursor, El, HasPopup, Tx, el, icon, row, text};

use crate::ui::icons::CHEVRON_DOWN;
use crate::ui::theme::{COMPACT_CONTROL, CONTROL, RADIUS, Theme, type_};

pub enum Variant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(key: &'static str, label: &'static str, variant: Variant, t: &Theme) -> El {
    button_with_label(key, label, variant, t)
}

pub fn button_with_label(
    key: impl Into<String>,
    label: impl Into<String>,
    variant: Variant,
    t: &Theme,
) -> El {
    button_sized(key, label, variant, t, CONTROL)
}

pub fn button_compact(
    key: impl Into<String>,
    label: impl Into<String>,
    variant: Variant,
    t: &Theme,
) -> El {
    button_sized(key, label, variant, t, COMPACT_CONTROL)
}

fn button_sized(
    key: impl Into<String>,
    label: impl Into<String>,
    variant: Variant,
    t: &Theme,
    height: f32,
) -> El {
    let (fill, fg, hover) = match variant {
        Variant::Primary => (t.accent, t.accent_ink, t.accent_hover),
        Variant::Secondary => (t.raised, t.fg, t.line),
        Variant::Ghost => (Color::TRANSPARENT, t.fg_muted, t.raised),
        Variant::Danger => (Color::TRANSPARENT, t.danger, t.danger.alpha(0.12)),
    };
    let key = key.into();
    let label = label.into();
    el().key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .h(height)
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
            if key == "nav-settings" {
                s.open_settings();
            } else {
                s.screen = crate::app::Screen::Library;
            }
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

pub fn select_trigger(
    key: impl Into<String>,
    label: &str,
    value: &str,
    disabled: bool,
    expanded: bool,
    t: &Theme,
    action: impl Fn(&mut crate::app::AppState, &mut Tx) + 'static,
) -> El {
    let key = key.into();
    let mut trigger = row()
        .key(key)
        .role("combobox")
        .label(label.to_owned())
        .h(CONTROL)
        .w_full()
        .px(12.0)
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .focusable(true)
        .press_on_return()
        .expanded(expanded)
        .has_popup(HasPopup::Listbox)
        .fill(t.window)
        .border(1.0, t.line)
        .hover_border(t.line_hover)
        .child(
            text(value.to_owned())
                .font(type_::BODY)
                .color(if disabled { t.fg_faint } else { t.fg })
                .grow(1.0)
                .min_w(0.0)
                .max_lines(1),
        )
        .child(icon(&CHEVRON_DOWN, 16.0).color(t.fg_muted));
    if disabled {
        trigger = trigger.disabled(true).opacity(0.6);
    } else {
        trigger = trigger.cursor(Cursor::Pointer).on_press(action);
    }
    trigger
}
