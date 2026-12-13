use rune::{Color, El, LiveRegion, row, text};

use crate::app::{AppState, settings as settings_state};
use crate::ui::catalog_format;
use crate::ui::components::{Variant, button_compact, status_dot};
use crate::ui::relative_time;
use crate::ui::theme::{Theme, type_};

pub(super) fn rail(s: &AppState, t: &Theme) -> El {
    let status = base_status(s, t);
    let mut messages = row()
        .grow(1.0)
        .shrink_by(1.0)
        .min_w(0.0)
        .gap(8.0)
        .center_y()
        .child(status_dot(status.color))
        .child(
            text(status.message)
                .key("library-status-message")
                .role("status")
                .live_region(LiveRegion::Polite)
                .font(type_::METADATA)
                .color(status.color)
                .max_lines(1)
                .min_w(0.0),
        );
    if let Some(detail) = status.detail {
        messages = messages.child(
            text(detail)
                .key("library-status-progress")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .max_lines(1)
                .min_w(0.0),
        );
    }
    if let Some(warning) = library_warning(s) {
        messages = messages.child(status_dot(t.warning)).child(
            text(warning)
                .key("library-status-warning")
                .role("status")
                .live_region(LiveRegion::Polite)
                .font(type_::METADATA)
                .color(t.warning)
                .max_lines(1)
                .min_w(0.0),
        );
    }
    let mut bar = row()
        .key("library-status")
        .w_full()
        .h(44.0)
        .gap(8.0)
        .center_y()
        .child(messages);

    if let Some(catalog) = catalog_status(s, t) {
        let mut catalog_row = row()
            .key("library-catalog")
            .shrink_by(0.0)
            .gap(6.0)
            .center_y()
            .child(
                text(catalog.label)
                    .key("library-catalog-status")
                    .role("status")
                    .live_region(LiveRegion::Polite)
                    .font(type_::METADATA)
                    .color(catalog.color)
                    .max_lines(1)
                    .min_w(0.0),
            );
        if let Some(amount) = catalog.amount {
            catalog_row = catalog_row.child(
                text(amount)
                    .key("library-catalog-amount")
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

struct BaseStatus {
    color: Color,
    message: String,
    detail: Option<String>,
}

fn base_status(s: &AppState, t: &Theme) -> BaseStatus {
    if let Some(error) = &s.startup_error {
        BaseStatus {
            color: t.danger,
            message: error.clone(),
            detail: None,
        }
    } else if s.library_error.is_some() || s.roots.error().is_some() || s.scan_error.is_some() {
        BaseStatus {
            color: t.danger,
            message: "Needs attention".to_owned(),
            detail: None,
        }
    } else if let Some(scan) = &s.scan {
        let progress = &scan.progress;
        BaseStatus {
            color: t.accent,
            message: "Scanning".to_owned(),
            detail: Some(
                if progress.directories_visited == 0
                    && progress.files_inspected == 0
                    && progress.candidates_found == 0
                {
                    "Reading approved folders…".to_owned()
                } else {
                    format!(
                        "{} folders · {} files · {} candidates",
                        progress.directories_visited,
                        progress.files_inspected,
                        progress.candidates_found
                    )
                },
            ),
        }
    } else if let Some(notice) = &s.scan_notice {
        BaseStatus {
            color: t.fg_muted,
            message: notice.clone(),
            detail: None,
        }
    } else if let Some(library) = &s.library {
        BaseStatus {
            color: t.fg_faint,
            message: library
                .scanned_at
                .as_deref()
                .map(|scanned| format!("Last scan {}", relative_time::describe_or_raw(scanned)))
                .unwrap_or_else(|| "Ready".to_owned()),
            detail: None,
        }
    } else {
        BaseStatus {
            color: t.fg_faint,
            message: "Loading library".to_owned(),
            detail: None,
        }
    }
}

fn library_warning(s: &AppState) -> Option<String> {
    if s.startup_error.is_some()
        || s.library_error.is_some()
        || s.roots.error().is_some()
        || s.scan_error.is_some()
    {
        return None;
    }
    let warnings = &s.library.as_ref()?.warnings;
    let first = warnings.first()?;
    Some(if warnings.len() > 1 {
        format!("{first} (+{})", warnings.len() - 1)
    } else {
        first.clone()
    })
}

struct CatalogLine {
    color: Color,
    label: &'static str,
    amount: Option<String>,
    retry: bool,
}

fn catalog_status(s: &AppState, t: &Theme) -> Option<CatalogLine> {
    let Some(status) = &s.settings.catalog.status else {
        if s.settings.catalog.loading {
            return Some(CatalogLine {
                color: t.accent,
                label: "Reading the cached catalog",
                amount: None,
                retry: false,
            });
        }
        if s.settings.catalog.error.is_some() {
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
