use rune::{El, col, el, row, text};

use crate::app::{AppState, settings as settings_state};
use crate::catalog::CatalogStatus;
use crate::ui::catalog_format;
use crate::ui::components::{Variant, button_with_label};
use crate::ui::theme::{RADIUS, Theme, type_};

use super::{error_text, header_row, section};

pub(super) fn view(s: &AppState, t: &Theme, first: bool, content_width: f32) -> El {
    let mut refresh = button_with_label(
        "catalog-refresh",
        if s.settings.catalog.loading {
            "Refreshing…"
        } else {
            "Refresh now"
        },
        Variant::Secondary,
        t,
    );
    if s.settings.catalog.loading {
        refresh = refresh.disabled(true);
    } else {
        refresh = refresh.on_press(|s: &mut AppState| settings_state::refresh_catalog(s));
    }

    let mut card = col()
        .key("settings-catalog")
        .w_full()
        .radius(RADIUS)
        .border(1.0, t.line)
        .fill(t.surface)
        .px(14.0)
        .py(10.0)
        .gap(8.0);

    match &s.settings.catalog.status {
        None => {
            card = card
                .child(header_row(t, "Steam catalog", Some(refresh)))
                .child(
                    text(if s.settings.catalog.loading {
                        "Reading the cached catalog…"
                    } else {
                        "Catalog status has not been checked."
                    })
                    .font(type_::BODY)
                    .color(t.fg_faint),
                );
        }
        Some(status) => {
            card = card
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .center_y()
                        .flex_wrap()
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(180.0)
                                .gap(2.0)
                                .child(
                                    text(catalog_count(status))
                                        .font(type_::COMPACT)
                                        .color(t.fg_muted),
                                )
                                .child(
                                    text(catalog_checked(status))
                                        .font(type_::METADATA)
                                        .color(t.fg_faint),
                                ),
                        )
                        .child(refresh),
                )
                .child(catalog_progress(status, t, content_width));
            if let Some(error) = &status.last_error {
                card = card.child(error_text(t, error));
            }
        }
    }

    if let Some(error) = &s.settings.catalog.error {
        card = card.child(error_text(t, error));
    }

    section(
        t,
        "Steam catalog",
        "A local, verified snapshot resolves game titles to Steam App IDs before official artwork is loaded.",
        first,
        vec![
            card,
            text("The catalog is a verified snapshot of Steam game names and App IDs, cached locally and used only for title resolution.")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap(),
        ],
    )
}

fn catalog_count(status: &CatalogStatus) -> String {
    if status.ready {
        format!("{} Steam games", catalog_format::grouped(status.count))
    } else {
        "Catalog not downloaded".to_owned()
    }
}

fn catalog_checked(status: &CatalogStatus) -> String {
    status
        .checked_at
        .as_deref()
        .and_then(|value| value.get(..10))
        .map_or_else(
            || "Not checked yet".to_owned(),
            |date| format!("Checked {date}"),
        )
}

fn catalog_progress(status: &CatalogStatus, t: &Theme, content_width: f32) -> El {
    let mut lines = col().w_full().gap(6.0);
    if status.refreshing || status.phase != "ready" && status.phase != "idle" {
        lines = lines.child(
            text(catalog_format::phase_label(status))
                .font(type_::METADATA)
                .color(t.fg_muted),
        );
    }
    if status.refreshing {
        if let Some(total) = status.total_bytes.filter(|total| *total > 0) {
            let track_width = (content_width - 28.0).max(80.0);
            let fraction = (status.downloaded_bytes as f32 / total as f32).clamp(0.0, 1.0);
            lines = lines
                .child(
                    text(format!(
                        "{} / {}",
                        catalog_format::format_bytes(status.downloaded_bytes),
                        catalog_format::format_bytes(total)
                    ))
                    .font(type_::METADATA)
                    .color(t.fg_faint),
                )
                .child(
                    el().key("catalog-progress")
                        .w(track_width)
                        .h(4.0)
                        .radius(2.0)
                        .fill(t.line)
                        .child(
                            el().w((track_width * fraction).max(0.0))
                                .h(4.0)
                                .radius(2.0)
                                .fill(t.accent),
                        ),
                );
        } else {
            lines = lines.child(
                text(format!(
                    "{} received",
                    catalog_format::format_bytes(status.downloaded_bytes)
                ))
                .font(type_::METADATA)
                .color(t.fg_faint),
            );
        }
    }
    lines
}
