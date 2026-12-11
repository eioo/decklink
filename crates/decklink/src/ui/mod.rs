pub mod components;
pub mod header;
pub mod icons;
pub mod library;
pub mod nav;
pub mod settings;
pub mod theme;

use rune::{El, col};

pub fn content(body: El) -> El {
    col()
        .key("content")
        .grow(1.0)
        .min_h(0.0)
        .h_full()
        .child(body)
}
