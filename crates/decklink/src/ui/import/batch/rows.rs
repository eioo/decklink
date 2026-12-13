use rune::{Color, El, col, el, icon, row, text};

use crate::app::AppState;
use crate::app::import_batch::{BatchImportState, BatchRow, BatchRowState};
use crate::discovery::executable::ExecutableKind;
use crate::ui::components::status_dot;
use crate::ui::icons::GAMEPAD;
use crate::ui::theme::{RADIUS, Theme, type_};
use crate::ui::{cover_gradient, cover_tone};

pub(super) fn row_view(
    s: &AppState,
    t: &Theme,
    batch: &BatchImportState,
    entry: &BatchRow,
    index: usize,
) -> El {
    let tone = cover_tone(&entry.candidate.title, t);
    let (gradient_top, gradient_bottom) = cover_gradient(tone, t);
    let mut cover = el()
        .size(32.0, 48.0)
        .radius(RADIUS)
        .clip_rounded(RADIUS)
        .border(1.0, t.line)
        .fill(tone)
        .gradient(gradient_top, gradient_bottom);
    if let Some(image) = s.artwork_for(&entry.candidate.id) {
        cover = cover.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), rune::SurfaceFit::Fill),
        );
    } else {
        cover = cover.center().child(icon(&GAMEPAD, 14.0).color(t.fg_faint));
    }
    let (state_color, state) = row_state(batch, entry, t);
    let mut copy = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            text(entry.candidate.title.clone())
                .font(type_::COMPACT)
                .color(t.fg)
                .max_lines(1),
        )
        .child(
            text(format!(
                "{} · {}",
                platform_label(entry.candidate.kind),
                if entry.candidate.manual {
                    "Manual selection"
                } else {
                    "Discovered game"
                }
            ))
            .font(type_::METADATA)
            .color(t.fg_faint)
            .max_lines(1),
        );
    if !entry.detail.is_empty() {
        copy = copy.child(
            text(entry.detail.clone())
                .font(type_::METADATA)
                .color(if entry.state == BatchRowState::Failed {
                    t.danger
                } else {
                    t.warning
                })
                .max_lines(2)
                .wrap_anywhere(),
        );
    }
    row()
        .key(format!("batch-import-row-{index}"))
        .w_full()
        .gap(10.0)
        .items_start()
        .padding(10.0)
        .radius(RADIUS)
        .fill(t.surface)
        .border(1.0, t.line)
        .child(cover)
        .child(copy)
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(status_dot(state_color))
                .child(text(state).font(type_::METADATA).color(state_color)),
        )
}

fn row_state(batch: &BatchImportState, row: &BatchRow, t: &Theme) -> (Color, String) {
    let updating = row.duplicate.is_some()
        || batch.plan.as_ref().is_some_and(|plan| {
            plan.updates
                .iter()
                .any(|update| update.candidate_id == row.candidate.id)
        });
    match row.state {
        BatchRowState::Ready => (t.success, "Ready to import".to_owned()),
        BatchRowState::Update => (t.success, "Ready to update".to_owned()),
        BatchRowState::Conflict => (
            t.warning,
            row.label.clone().unwrap_or_else(|| "Not ready".to_owned()),
        ),
        BatchRowState::Skipped => (
            if row.label.as_deref() == Some("Already in Steam") {
                t.success
            } else {
                t.warning
            },
            row.label.clone().unwrap_or_else(|| "Skipped".to_owned()),
        ),
        BatchRowState::Running => (
            t.accent,
            if updating {
                "Updating…".to_owned()
            } else {
                "Adding…".to_owned()
            },
        ),
        BatchRowState::Added => (
            if row.warned { t.warning } else { t.success },
            if row.warned {
                "Added with warnings"
            } else {
                "Added to Steam"
            }
            .to_owned(),
        ),
        BatchRowState::Updated => (
            if row.warned { t.warning } else { t.success },
            if row.warned {
                "Updated with warnings"
            } else {
                "Updated in Steam"
            }
            .to_owned(),
        ),
        BatchRowState::Failed => (
            t.danger,
            if updating { "Not updated" } else { "Not added" }.to_owned(),
        ),
    }
}

fn platform_label(kind: ExecutableKind) -> &'static str {
    match kind {
        ExecutableKind::WindowsPe => "Windows",
        ExecutableKind::LinuxElf => "Linux",
        ExecutableKind::AppImage => "AppImage",
        ExecutableKind::Script => "Script",
    }
}
