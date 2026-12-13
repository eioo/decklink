//! Top-level Rune composition for the app shell and overlays.

use std::sync::OnceLock;

use rune::{Cx, El, col, row};

use crate::app::{AppState, Screen};
use crate::ui;
use crate::ui::theme::{HEADER, Theme};

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    static THEME: OnceLock<Theme> = OnceLock::new();
    let t = *THEME.get_or_init(Theme::dark);
    let (width, height) = cx.window_size();
    let compact = width < 768.0;
    let narrow = width < 1100.0;

    let body = match s.screen {
        Screen::Library => ui::library::view(s, &t, narrow, width),
        Screen::Settings => ui::settings::view(s, &t, narrow, width),
    };

    let mut root = col()
        .key("app")
        .w_full()
        .h_full()
        .radius(12.0)
        .clip_rounded(12.0)
        .fill(t.window)
        .child(ui::skip_link(s, &t))
        .child(ui::header::view(s, cx, &t, compact))
        .child(if compact {
            ui::nav::mobile(s, &t)
        } else {
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(ui::nav::rail(s, &t))
                .child(ui::content(body))
        });
    if let Some(footer) = ui::controller::footer(s, &t) {
        root = root.child(footer);
    }

    if s.screen == Screen::Library
        && let Some(group) = s.inspected_group()
    {
        root = root.child(
            rune::el()
                .key("inspector-scrim")
                .pin(Some(0.0), Some(HEADER), Some(0.0), Some(0.0))
                .fill(rune::Color::BLACK.alpha(0.45))
                .on_press(|s: &mut AppState| s.request_close_inspector()),
        );
        root = root.child(ui::inspector::view(
            s,
            &t,
            &group,
            compact,
            cx.is_reduced_motion(),
        ));
    }
    for dialog in ui::artwork::dialogs(s, &t, height) {
        root = root.child(dialog);
    }
    if let Some(dialog) = ui::import::dialog(s, &t, height) {
        root = root.child(dialog);
    }
    if let Some(dialog) = ui::import::batch_dialog(s, &t, height) {
        root = root.child(dialog);
    }
    if let Some(dialog) = ui::artwork::bulk_dialog(s, &t, height) {
        root = root.child(dialog);
    }
    for layer in ui::popup_menu::layers(s, &t, width, height) {
        root = root.child(layer);
    }
    root
}
