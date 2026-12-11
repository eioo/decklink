mod artwork;
mod catalog;
mod roots;
mod steam;

use rune::{El, ScrollSpec, col, row, spacer, text};

use crate::app::AppState;
use crate::ui::theme::{Theme, type_};

pub fn view(s: &AppState, t: &Theme, narrow: bool, width: f32) -> El {
    let content_width = content_width(width, narrow);
    let padding = if narrow { 16.0 } else { 24.0 };

    col()
        .key("settings-screen")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            row().w_full().justify_center().child(
                col()
                    .w_full()
                    .max_w(768.0)
                    .padding(padding)
                    .gap(24.0)
                    .child(page_header(t))
                    .children(s.startup_error.iter().map(|error| error_text(t, error)))
                    .child(steam::view(s, t, true))
                    .child(roots::view(s, t, false))
                    .child(artwork::view(s, t, false))
                    .child(catalog::view(s, t, false, content_width))
                    .child(diagnostics_section(s, t, false)),
            ),
        )
}

fn content_width(width: f32, narrow: bool) -> f32 {
    let rail = if width < 768.0 { 0.0 } else { 56.0 };
    let padding = if narrow { 16.0 } else { 24.0 };
    (width - rail - padding * 2.0).clamp(1.0, 768.0)
}

fn page_header(t: &Theme) -> El {
    col()
        .w_full()
        .gap(4.0)
        .child(text("Settings").font(type_::PAGE).color(t.fg))
        .child(
            text("Choose where DeckLink looks for games and inspect the detected Steam installations.")
                .font(type_::BODY)
                .color(t.fg_muted)
                .wrap(),
        )
}

fn section(t: &Theme, title: &str, description: &str, first: bool, children: Vec<El>) -> El {
    let mut body = col()
        .w_full()
        .gap(16.0)
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(text(title).font(type_::SECTION).color(t.fg))
                .child(text(description).font(type_::BODY).color(t.fg_muted).wrap()),
        )
        .children(children);
    if !first {
        body = body
            .pt(24.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle);
    }
    body
}

fn header_row(t: &Theme, label: &str, action: Option<El>) -> El {
    let mut line = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text(label).font(type_::LABEL).color(t.fg_faint))
        .child(spacer());
    if let Some(action) = action {
        line = line.child(action);
    }
    line
}

fn diagnostics_section(s: &AppState, t: &Theme, first: bool) -> El {
    let target = s
        .library
        .as_ref()
        .map(|library| library.target.label.clone())
        .unwrap_or_else(|| "Not available".to_owned());
    let roots = s.roots.as_ref().map_or_else(
        || "Unavailable".to_owned(),
        |roots| match roots.len() {
            1 => "1 approved folder".to_owned(),
            count => format!("{count} approved folders"),
        },
    );

    section(
        t,
        "Diagnostics",
        "Build information and read capabilities.",
        first,
        vec![
            col()
                .w_full()
                .child(info_row(t, "App version", env!("CARGO_PKG_VERSION"))),
            col().w_full().child(info_row(t, "Library target", &target)),
            col().w_full().child(info_row(t, "Scan roots", &roots)),
            col()
                .w_full()
                .child(info_row(t, "Steam metadata", "Read only")),
            col()
                .w_full()
                .child(info_row(t, "Discovery", "Read-only scanner")),
        ],
    )
}

fn info_row(t: &Theme, label: &str, value: &str) -> El {
    row()
        .w_full()
        .gap(16.0)
        .py(8.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.line_subtle)
        .child(text(label).font(type_::BODY).color(t.fg_faint).grow(1.0))
        .child(text(value).font(type_::COMPACT).color(t.fg))
}

fn error_text(t: &Theme, message: &str) -> El {
    text(message.to_owned())
        .font(type_::METADATA)
        .color(t.danger)
        .wrap()
}
