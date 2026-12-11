use rune::{Color, El, row, text};

use crate::app::{AppState, settings as settings_state};
use crate::ui::catalog_format;
use crate::ui::components::{Variant, button_compact, status_dot};
use crate::ui::theme::{Theme, type_};

pub(super) fn rail(s: &AppState, t: &Theme) -> El {
    let (color, message) = base_status(s, t);
    let mut bar = row()
        .key("library-status")
        .w_full()
        .h(36.0)
        .gap(8.0)
        .center_y()
        .child(status_dot(color))
        .child(
            text(message)
                .font(type_::METADATA)
                .color(color)
                .max_lines(1)
                .grow(1.0)
                .min_w(0.0),
        );

    if let Some(catalog) = catalog_status(s, t) {
        let mut catalog_row = row().key("library-catalog").gap(6.0).center_y().child(
            text(catalog.label)
                .role("status")
                .font(type_::METADATA)
                .color(catalog.color)
                .max_lines(1)
                .min_w(0.0),
        );
        if let Some(amount) = catalog.amount {
            catalog_row = catalog_row.child(
                text(amount)
                    .font(type_::METADATA)
                    .color(catalog.color)
                    .max_lines(1),
            );
        }
        bar = bar.child(status_dot(catalog.color)).child(catalog_row);
        if catalog.retry {
            bar = bar.child(
                button_compact("catalog-retry", "Retry catalog", Variant::Ghost, t)
                    .on_press(|s: &mut AppState| settings_state::refresh_catalog(s)),
            );
        }
    }
    bar
}

fn base_status(s: &AppState, t: &Theme) -> (Color, String) {
    if let Some(error) = &s.startup_error {
        (t.danger, error.clone())
    } else if let Some(error) = &s.library_error {
        (t.danger, error.clone())
    } else if let Some(error) = &s.roots_error {
        (t.danger, error.clone())
    } else if let Some(scan) = &s.scan {
        (
            t.accent,
            format!(
                "Scanning · {} folders · {} files · {} candidates",
                scan.progress.directories_visited,
                scan.progress.files_inspected,
                scan.progress.candidates_found
            ),
        )
    } else if let Some(notice) = &s.scan_notice {
        (t.fg_muted, notice.clone())
    } else if let Some(library) = &s.library {
        if let Some(warning) = library.warnings.first() {
            (t.warning, warning.clone())
        } else if let Some(scanned) = &library.scanned_at {
            (t.fg_faint, format!("Last scan {scanned}"))
        } else {
            (t.fg_faint, "Ready".to_owned())
        }
    } else {
        (t.fg_faint, "Loading library".to_owned())
    }
}

struct CatalogLine {
    color: Color,
    label: &'static str,
    amount: Option<String>,
    retry: bool,
}

fn catalog_status(s: &AppState, t: &Theme) -> Option<CatalogLine> {
    let Some(status) = &s.settings.catalog else {
        if s.settings.catalog_loading {
            return Some(CatalogLine {
                color: t.accent,
                label: "Reading the cached catalog",
                amount: None,
                retry: false,
            });
        }
        if s.settings.catalog_error.is_some() {
            return Some(CatalogLine {
                color: t.warning,
                label: "Catalog update failed",
                amount: None,
                retry: true,
            });
        }
        return None;
    };
    if status.phase == "ready" && !status.refreshing {
        return None;
    }
    Some(CatalogLine {
        color: if status.phase == "error" {
            t.warning
        } else {
            t.accent
        },
        label: catalog_format::phase_label(status),
        amount: catalog_format::progress_amount(status),
        retry: status.phase == "error",
    })
}
