use rune::{El, col, text};

use crate::ui::theme::{Theme, type_};

pub fn placeholder(t: &Theme) -> El {
    col()
        .key("settings-screen")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(20.0)
        .child(text("Settings").font(type_::PAGE).color(t.fg))
        .child(
            text("Settings will be ported in the next slice.")
                .font(type_::BODY)
                .color(t.fg_muted),
        )
}
