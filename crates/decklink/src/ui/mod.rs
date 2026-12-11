pub mod artwork;
pub mod catalog_format;
mod components;
pub mod header;
pub mod icons;
pub mod import;
pub mod inspector;
pub mod library;
pub mod nav;
pub mod settings;
pub mod theme;

use rune::{Color, El, col};

use crate::ui::theme::Theme;

pub fn content(body: El) -> El {
    col()
        .key("content")
        .grow(1.0)
        .min_h(0.0)
        .h_full()
        .child(body)
}

/// Deterministic fallback tone for a cover without saved artwork.
pub fn cover_tone(title: &str, t: &Theme) -> Color {
    let hash = title.as_bytes().iter().fold(0u32, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(u32::from(*byte))
    });
    t.cover[(hash as usize) % t.cover.len()]
}
