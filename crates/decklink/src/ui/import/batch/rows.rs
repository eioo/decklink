use rune::{El, col, row, text};

use crate::app::AppState;
use crate::app::import_batch::{BatchRow, BatchRowState};
use crate::discovery::executable::ExecutableKind;
use crate::ui::cover::{CoverSpec, cover as cover_art};
use crate::ui::theme::{RADIUS, Theme, type_};

pub(super) fn row_view(s: &AppState, t: &Theme, entry: &BatchRow, index: usize) -> El {
    let art = cover_art(
        s,
        t,
        &entry.candidate.id,
        &entry.candidate.title,
        CoverSpec::fixed(32.0, 48.0)
            .radius(RADIUS)
            .border(t.line)
            .icon(14.0),
    );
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
        .child(art)
        .child(copy)
}

fn platform_label(kind: ExecutableKind) -> &'static str {
    match kind {
        ExecutableKind::WindowsPe => "Windows",
        ExecutableKind::LinuxElf => "Linux",
        ExecutableKind::AppImage => "AppImage",
        ExecutableKind::Script => "Script",
    }
}
