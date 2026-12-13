pub mod artwork;
pub mod catalog_format;
mod components;
pub mod header;
pub mod icons;
pub mod import;
pub mod inspector;
pub mod library;
pub mod nav;
pub mod popup_menu;
pub mod relative_time;
pub mod settings;
pub mod theme;

use rune::{Align, Color, El, col, el, icon, text};

use crate::ui::icons::GAMEPAD;
use crate::ui::theme::{COMPACT_CONTROL, RADIUS, Theme, type_};

pub fn content(body: El) -> El {
    col()
        .key("main-content")
        .role("main")
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .h_full()
        .child(body)
}

pub fn skip_link(s: &crate::app::AppState, t: &Theme) -> El {
    let visible = s.skip_link_visible;
    el().key("skip-link")
        .role("button")
        .label("Skip to main content")
        .w(if visible { 168.0 } else { 1.0 })
        .h(if visible { COMPACT_CONTROL } else { 1.0 })
        .mt(if visible { 0.0 } else { -1.0 })
        .clip_rounded(RADIUS)
        .focusable(true)
        .press_on_return()
        .fill(if visible {
            t.accent
        } else {
            Color::TRANSPARENT
        })
        .px(14.0)
        .center()
        .on_focus_change(|s: &mut crate::app::AppState, focused, tx: &mut rune::Tx| {
            s.skip_link_visible = focused && tx.focus_visible();
        })
        .on_press(|_s: &mut crate::app::AppState, tx: &mut rune::Tx| {
            tx.focus("main-content", true);
        })
        .child(
            text("Skip to main content")
                .font(type_::COMPACT)
                .color(if visible {
                    t.accent_ink
                } else {
                    Color::TRANSPARENT
                })
                .max_lines(1),
        )
}

/// Centred placeholder art for a cover without saved artwork.
pub fn placeholder_overlay(
    title: &str,
    t: &Theme,
    icon_size: f32,
    show_title: bool,
    show_label: bool,
) -> El {
    let mut content = col()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .padding(12.0)
        .gap(8.0)
        .center();
    content = content.child(icon(&GAMEPAD, icon_size).color(t.fg_muted));
    if show_title {
        content = content.child(
            text(title.to_owned())
                .font(type_::TITLE)
                .color(t.fg)
                .align(Align::Center)
                .wrap()
                .max_lines(3),
        );
    }
    if show_label {
        content = content.child(
            text("DECKLINK")
                .font(type_::LABEL)
                .color(t.fg_faint)
                .max_lines(1),
        );
    }
    content
}

/// Vertical cover gradient used behind placeholder artwork.
pub fn cover_gradient(tone: Color, t: &Theme) -> (Color, Color) {
    (tone.mix(t.accent, 0.18), tone.mix(Color::BLACK, 0.32))
}

/// Deterministic fallback tone for a cover without saved artwork.
pub fn cover_tone(title: &str, t: &Theme) -> Color {
    let hash = title.as_bytes().iter().fold(0u32, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(u32::from(*byte))
    });
    t.cover[(hash as usize) % t.cover.len()]
}
