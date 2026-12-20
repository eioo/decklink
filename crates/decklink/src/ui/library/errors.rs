use rune::{El, col, icon, row, text};

use crate::app::AppState;
use crate::ui::components::{Variant, button_compact};
use crate::ui::icons::WARNING;
use crate::ui::theme::{RADIUS, Theme, type_};

pub(super) fn view(s: &AppState, t: &Theme) -> Option<El> {
    let mut banners = Vec::new();
    if let Some(error) = &s.library_error {
        banners.push(
            banner(t, "library-error-banner", "Library unavailable", error).child(
                button_compact("library-error-retry", "Try again", Variant::Danger, t)
                    .on_press(|s: &mut AppState| s.refresh_library()),
            ),
        );
    }
    if let Some(error) = &s.scan_error {
        banners.push(
            banner(t, "scan-error-banner", "Scan failed", error).child(
                button_compact("scan-error-retry", "Try again", Variant::Danger, t)
                    .on_press(|s: &mut AppState| s.rescan()),
            ),
        );
    }
    if let Some(error) = s.roots.error() {
        banners.push(
            banner(t, "roots-error-banner", "Scan folders unavailable", error).child(
                button_compact("roots-error-retry", "Try again", Variant::Danger, t)
                    .on_press(|s: &mut AppState| s.refresh_roots()),
            ),
        );
    }
    if banners.is_empty() {
        None
    } else {
        Some(
            col()
                .key("library-errors")
                .w_full()
                .gap(8.0)
                .children(banners),
        )
    }
}

fn banner(t: &Theme, key: &'static str, title: &str, message: &str) -> El {
    row()
        .key(key)
        .w_full()
        .radius(RADIUS)
        .border(1.0, t.danger.alpha(0.3))
        .fill(t.danger.alpha(0.1))
        .px(12.0)
        .py(10.0)
        .gap(12.0)
        .items_start()
        .flex_wrap()
        .child(icon(&WARNING, 16.0).color(t.danger))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text(title.to_owned())
                        .role("alert")
                        .font(type_::COMPACT)
                        .color(t.danger),
                )
                .child(
                    text(message.to_owned())
                        .font(type_::METADATA)
                        .color(t.fg_muted)
                        .wrap_anywhere(),
                ),
        )
}
