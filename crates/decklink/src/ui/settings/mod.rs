mod artwork;
mod backups;
mod catalog;
mod roots;
mod steam;

use rune::{El, ScrollSpec, col, row, spacer, text};

use crate::app::AppState;
use crate::services::app::get_app_info;
use crate::ui::theme::{RADIUS, Theme, type_};

pub fn view(s: &AppState, t: &Theme, narrow: bool, width: f32) -> El {
    let content_width = content_width(width, narrow);
    let padding = if narrow { 16.0 } else { 24.0 };

    let screen = col()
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
                    .child(backups::view(s, t, false))
                    .child(diagnostics_section(t, false, content_width))
                    .child(import_notice(t)),
            ),
        );

    crate::ui::scroll::scroll_area(screen, "settings-screen", t)
        .w_full()
        .h_full()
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

fn diagnostics_section(t: &Theme, first: bool, content_width: f32) -> El {
    let info = get_app_info();
    let writes_color = if info.steam_writes_enabled {
        t.success
    } else {
        t.warning
    };
    let entries = [
        (
            "settings-diagnostic-app-version",
            "App version",
            format!("{} {}", info.name, info.version),
            t.fg,
        ),
        (
            "settings-diagnostic-steam-writes",
            "Steam writes",
            if info.steam_writes_enabled {
                "Live + offline".to_owned()
            } else {
                "Disabled".to_owned()
            },
            writes_color,
        ),
        (
            "settings-diagnostic-steam-metadata",
            "Steam metadata",
            "Read only".to_owned(),
            t.fg,
        ),
        (
            "settings-diagnostic-discovery",
            "Discovery",
            "Read-only scanner".to_owned(),
            t.fg,
        ),
    ];

    let body = if content_width >= 640.0 {
        let mut grid = col().key("settings-diagnostics").w_full();
        for chunk in entries.chunks(2) {
            let mut line = row()
                .w_full()
                .gap(24.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], t.line_subtle);
            let (key, label, value, color) = &chunk[0];
            line = line.child(diagnostic_pair(t, key, label, value, *color));
            if let Some((key, label, value, color)) = chunk.get(1) {
                line = line.child(diagnostic_pair(t, key, label, value, *color));
            } else {
                line = line.child(spacer());
            }
            grid = grid.child(line);
        }
        grid
    } else {
        col().w_full().children(
            entries
                .into_iter()
                .map(|(key, label, value, color)| info_row(t, key, label, &value, color)),
        )
    };

    section(
        t,
        "Diagnostics",
        "Build information and write capabilities.",
        first,
        vec![body],
    )
}

fn diagnostic_pair(
    t: &Theme,
    key: &'static str,
    label: &str,
    value: &str,
    color: rune::Color,
) -> El {
    row()
        .grow(1.0)
        .min_w(0.0)
        .gap(12.0)
        .justify_between()
        .py(8.0)
        .child(
            text(label.to_owned())
                .font(type_::BODY)
                .color(t.fg_faint)
                .min_w(0.0),
        )
        .child(
            text(value.to_owned())
                .key(key)
                .font(type_::COMPACT)
                .color(color)
                .max_lines(1),
        )
}

fn info_row(t: &Theme, key: &'static str, label: &str, value: &str, color: rune::Color) -> El {
    row()
        .w_full()
        .gap(16.0)
        .py(8.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.line_subtle)
        .child(text(label).font(type_::BODY).color(t.fg_faint).grow(1.0))
        .child(
            text(value.to_owned())
                .key(key)
                .font(type_::COMPACT)
                .color(color)
                .max_lines(1),
        )
}

fn import_notice(t: &Theme) -> El {
    col()
        .key("settings-import-notice")
        .w_full()
        .radius(RADIUS)
        .border(1.0, t.line_subtle)
        .fill(t.window)
        .px(14.0)
        .py(10.0)
        .gap(4.0)
        .child(
            text("Live and offline import")
                .font(type_::COMPACT)
                .color(t.fg),
        )
        .child(
            text("Live import uses the running Steam client and confirms each shortcut by reading it back. Offline import works only while Steam is closed, backs up shortcuts.vdf and config.vdf before writing, rejects stale plans and writes saved artwork into Steam's grid folder. When live changes are unavailable, DeckLink can close Steam, import or update offline and reopen it after you confirm.")
                .font(type_::METADATA)
                .color(t.fg_muted)
                .wrap(),
        )
}

fn error_text(t: &Theme, message: &str) -> El {
    text(message.to_owned())
        .font(type_::METADATA)
        .color(t.danger)
        .wrap()
}
