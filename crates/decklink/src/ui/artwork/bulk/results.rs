use rune::{Color, El, ScrollSpec, col, el, icon, row, text};

use crate::app::AppState;
use crate::app::artwork_bulk::{BulkArtworkRow, BulkArtworkRowState, BulkArtworkState};
use crate::ui::components::{Variant, button_compact, status_dot};
use crate::ui::icons::GAMEPAD;
use crate::ui::theme::{RADIUS, Theme, type_};
use crate::ui::{cover_gradient, cover_tone};

pub(super) fn results_body(
    s: &AppState,
    bulk: &BulkArtworkState,
    t: &Theme,
    window_height: f32,
) -> El {
    let mut body = col()
        .w_full()
        .gap(10.0)
        .max_h((window_height - 280.0).clamp(220.0, 440.0))
        .scroll(ScrollSpec::default())
        .child(status_block(bulk, t));
    if let Some(error) = &bulk.error {
        body = body.child(
            text(error.clone())
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }
    body = body.child(
        col().w_full().gap(6.0).children(
            bulk.rows
                .iter()
                .enumerate()
                .map(|(index, row)| result_row(s, t, row, index)),
        ),
    );
    body.child(
        text("Official artwork is saved to DeckLink only. Steam shortcuts and artwork are untouched.")
            .font(type_::METADATA)
            .color(t.fg_faint)
            .wrap(),
    )
}

fn result_row(s: &AppState, t: &Theme, entry: &BulkArtworkRow, index: usize) -> El {
    let tone = cover_tone(&entry.title, t);
    let (gradient_top, gradient_bottom) = cover_gradient(tone, t);
    let mut cover = el()
        .size(32.0, 48.0)
        .radius(RADIUS)
        .clip_rounded(RADIUS)
        .border(1.0, t.line)
        .fill(tone)
        .gradient(gradient_top, gradient_bottom);
    if let Some(image) = s.artwork_for(&entry.candidate_id) {
        cover = cover.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), rune::SurfaceFit::Fill),
        );
    } else {
        cover = cover.center().child(icon(&GAMEPAD, 14.0).color(t.fg_faint));
    }
    let color = row_color(entry, t);
    let mut copy = col().grow(1.0).min_w(0.0).gap(2.0).child(
        text(entry.title.clone())
            .font(type_::COMPACT)
            .color(t.fg)
            .max_lines(1),
    );
    if !entry.detail.is_empty() {
        copy = copy.child(
            text(entry.detail.clone())
                .font(type_::METADATA)
                .color(if entry.state == BulkArtworkRowState::Failed {
                    t.danger
                } else {
                    t.warning
                })
                .max_lines(2)
                .wrap_anywhere(),
        );
    }
    let mut result = row()
        .key(format!("bulk-artwork-row-{index}"))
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
                .child(status_dot(color))
                .child(text(row_state(entry, t)).font(type_::METADATA).color(color)),
        );
    if entry.state == BulkArtworkRowState::NeedsMatch {
        let candidate_id = entry.candidate_id.clone();
        result = result.child(
            button_compact(
                format!("bulk-artwork-match-{index}"),
                "Review match",
                Variant::Secondary,
                t,
            )
            .on_press(move |s: &mut AppState, _tx: &mut rune::Tx| {
                s.review_bulk_artwork_match(&candidate_id)
            }),
        );
    }
    result
}

fn status_block(bulk: &BulkArtworkState, t: &Theme) -> El {
    let (color, label, copy) = if bulk.running {
        (
            t.accent,
            "Applying official artwork",
            format!(
                "{} of {} games finished. Nothing is sent to Steam.",
                bulk.finished, bulk.total
            ),
        )
    } else if let Some(outcome) = &bulk.outcome {
        (
            if outcome.failed > 0 || outcome.needs_match > 0 {
                t.warning
            } else {
                t.success
            },
            if outcome.failed > 0 || outcome.needs_match > 0 {
                "Artwork finished with attention"
            } else {
                "Artwork complete"
            },
            if outcome.needs_match > 0 {
                "Review the games that need a Steam match.".to_owned()
            } else if outcome.failed > 0 {
                "Review the games that could not be saved.".to_owned()
            } else if outcome.saved > 0 {
                "Official artwork is saved to DeckLink only.".to_owned()
            } else {
                "No artwork changed.".to_owned()
            },
        )
    } else if let Some(error) = &bulk.error {
        (t.warning, "Artwork unavailable", error.clone())
    } else {
        (
            t.fg_faint,
            "Preparing artwork",
            "DeckLink is resolving official artwork.".to_owned(),
        )
    };
    row()
        .key("bulk-artwork-status")
        .w_full()
        .gap(8.0)
        .items_start()
        .padding(12.0)
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line_subtle)
        .child(row().pt(4.0).child(status_dot(color)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(label).font(type_::COMPACT).color(t.fg))
                .child(
                    text(copy)
                        .font(type_::METADATA)
                        .color(t.fg_muted)
                        .wrap_anywhere(),
                ),
        )
}

fn row_color(row: &BulkArtworkRow, t: &Theme) -> Color {
    match row.state {
        BulkArtworkRowState::Running => t.accent,
        BulkArtworkRowState::Saved => t.success,
        BulkArtworkRowState::NeedsMatch => t.warning,
        BulkArtworkRowState::Failed => t.danger,
    }
}

fn row_state(row: &BulkArtworkRow, _t: &Theme) -> &'static str {
    match row.state {
        BulkArtworkRowState::Running => "Applying…",
        BulkArtworkRowState::Saved => "Artwork saved",
        BulkArtworkRowState::NeedsMatch => "Steam match needed",
        BulkArtworkRowState::Failed => "Not saved",
    }
}

pub(super) fn summary(bulk: &BulkArtworkState) -> String {
    if let Some(outcome) = &bulk.outcome {
        return summary_copy(outcome);
    }
    if bulk.running {
        return if bulk.total > 0 {
            format!("{} of {} finished", bulk.finished, bulk.total)
        } else {
            "Preparing…".to_owned()
        };
    }
    if bulk.error.is_some() {
        return "Nothing will be saved.".to_owned();
    }
    String::new()
}

fn summary_copy(outcome: &crate::app::artwork_bulk::BulkArtworkOutcome) -> String {
    let mut parts = Vec::new();
    if outcome.saved > 0 {
        parts.push(format!("{} saved", outcome.saved));
    }
    if outcome.needs_match > 0 {
        parts.push(format!("{} need a match", outcome.needs_match));
    }
    if outcome.failed > 0 {
        parts.push(format!("{} failed", outcome.failed));
    }
    if parts.is_empty() {
        "No artwork changed.".to_owned()
    } else {
        format!("{}.", parts.join(" · "))
    }
}

pub(super) fn progress_bar(bulk: &BulkArtworkState, t: &Theme, width: f32) -> El {
    let fraction = if bulk.total == 0 {
        0.0
    } else {
        (bulk.finished as f32 / bulk.total as f32).clamp(0.0, 1.0)
    };
    el().key("bulk-artwork-progress")
        .w_full()
        .h(4.0)
        .radius(2.0)
        .fill(t.line)
        .child(
            el().w((width - 40.0) * fraction)
                .h(4.0)
                .radius(2.0)
                .fill(t.accent),
        )
}
