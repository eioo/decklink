use rune::{
    Align, Color, Cursor, El, HasPopup, TextEdit, Tx, col, el, icon, row, text, text_input,
};

use crate::ui::icons::{CHECK, CHEVRON_DOWN};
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
        .focus_ring(2.0, -2.0, t.focus)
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
    focus: Color,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, focus)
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

pub fn status_badge(color: Color, label: &str) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(status_dot(color))
        .child(text(label).font(type_::METADATA).color(color).max_lines(1))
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
        .focus_ring(2.0, -2.0, t.focus)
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
    let name = format!("{label}: {value}");
    let mut trigger = row()
        .key(key)
        // A button that opens a listbox picker, not an editable select-only
        // combobox: Rune makes comboboxes open on Up/Down, which would swallow
        // controller navigation before focus could leave the trigger.
        .role("button")
        .label(name)
        .h(CONTROL)
        .w_full()
        .px(12.0)
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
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

pub fn labeled_input(
    key: impl Into<String>,
    label: &str,
    value: &TextEdit,
    t: &Theme,
    disabled: bool,
    edit: impl for<'a> Fn(&'a mut crate::app::AppState) -> &'a mut TextEdit + 'static,
) -> El {
    let key = key.into();
    col()
        .w_full()
        .gap(2.0)
        .child(
            text(label.to_owned())
                .font(type_::METADATA)
                .color(t.fg_muted),
        )
        .child(
            text_input(value, type_::BODY)
                .align_y(Align::Center)
                .key(key)
                .label(label)
                .single_line()
                .disabled(disabled)
                .w_full()
                .h(CONTROL)
                .px(10.0)
                .radius(RADIUS)
                .fill(t.window)
                .border(1.0, t.line)
                .on_edit(edit),
        )
}

pub fn checkbox(
    key: impl Into<String>,
    label: &str,
    checked: bool,
    disabled: bool,
    t: &Theme,
    on_press: impl Fn(&mut crate::app::AppState) + 'static,
) -> El {
    let key = key.into();
    let mut control = el()
        .key(key)
        .role("checkbox")
        .label(label)
        .checked(checked)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .h(COMPACT_CONTROL)
        .px(4.0)
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .on_press(move |s: &mut crate::app::AppState| on_press(s))
        .child(
            el().size(18.0, 18.0)
                .center()
                .radius(4.0)
                .fill(if checked { t.accent } else { t.window })
                .border(1.0, if checked { t.accent } else { t.line })
                .children(if checked {
                    vec![icon(&CHECK, 14.0).color(t.accent_ink)]
                } else {
                    Vec::new()
                }),
        )
        .child(
            text(label.to_owned())
                .font(type_::METADATA)
                .color(if checked { t.fg } else { t.fg_muted }),
        );
    if disabled {
        control = control.disabled(true).opacity(0.6);
    } else {
        control = control.cursor(Cursor::Pointer);
    }
    control
}

pub fn radio(
    key: impl Into<String>,
    label: impl Into<String>,
    checked: bool,
    disabled: bool,
    t: &Theme,
    on_press: impl Fn(&mut crate::app::AppState) + 'static,
) -> El {
    let key = key.into();
    let label = label.into();
    let mut control = el()
        .key(key)
        .role("radio")
        .label(label)
        .checked(checked)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .size(CONTROL, CONTROL)
        .center()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .on_press(move |s: &mut crate::app::AppState| on_press(s))
        .child(
            el().size(18.0, 18.0)
                .radius(9.0)
                .center()
                .border(1.0, if checked { t.accent } else { t.line })
                .children(if checked {
                    vec![el().size(8.0, 8.0).radius(4.0).fill(t.accent)]
                } else {
                    Vec::new()
                }),
        );
    if disabled {
        control = control.disabled(true).opacity(0.6);
    } else {
        control = control.cursor(Cursor::Pointer);
    }
    control
}
