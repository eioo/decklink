//! Thin overlay scroll bars for vertical scroll viewports.
//!
//! The bar follows the viewport from `on_scroll_offset`, so scrolling never rebuilds the view:
//! a thumb and its opacity are live values, moved in the same frame that draws the scroll.

use std::cell::Cell;
use std::rc::Rc;

use rune::{Cursor, Drag, El, Live, Phase, ScrollPos, Tx, col, el};

use crate::ui::theme::Theme;

/// The thumb's width and the room it keeps from the gutter's edges.
const WIDTH: f32 = 10.0;
const INSET: f32 = 2.0;
/// The gutter reserved beside the viewport so content never sits under the bar.
pub const GUTTER: f32 = 14.0;
/// The shortest thumb, however long the content.
const MIN_THUMB: f32 = 24.0;
/// A track press pages this much of the viewport toward it.
const PAGE: f32 = 0.9;

#[derive(Clone, Copy, Default)]
struct Metrics {
    offset: f32,
    max: f32,
    viewport: f32,
    track: f32,
    thumb: f32,
}

/// Wraps a vertical scroll viewport in the UI's thin overlay scroll bar.
///
/// The viewport keeps its key and any existing `on_scroll_offset` observer. The wrapper takes
/// the sizing the viewport had: grow a filling viewport's wrapper, or leave a dialog body auto
/// so it matches the viewport's `max_h`.
pub fn scroll_area(viewport: El, viewport_key: &str, t: &Theme) -> El {
    let thumb_rect = Live::new([0.0; 4]);
    let thumb_opacity = Live::new(0.0);
    let metrics = Rc::new(Cell::new(Metrics::default()));

    let observed_rect = thumb_rect.clone();
    let observed_opacity = thumb_opacity.clone();
    let observed_metrics = Rc::clone(&metrics);
    let viewport = viewport.chain_scroll_offset(move |pos: ScrollPos| {
        let width = pos.drawn[0].max(pos.viewport[0]);
        let height = pos.drawn[1].max(pos.viewport[1]);
        let max = pos.max[1].max(0.0);
        if max <= 0.5 || height <= 0.0 || width <= 0.0 {
            observed_opacity.set(0.0);
            observed_metrics.set(Metrics::default());
            return;
        }
        let track = (height - INSET * 2.0).max(1.0);
        let thumb = (track * height / (height + max))
            .max(MIN_THUMB.min(track))
            .min(track);
        let travel = (track - thumb).max(0.0);
        let progress = (pos.offset[1] / max).clamp(0.0, 1.0);
        observed_metrics.set(Metrics {
            offset: pos.offset[1],
            max,
            viewport: height,
            track,
            thumb,
        });
        observed_rect.set([
            width + GUTTER - INSET - WIDTH,
            INSET + travel * progress,
            WIDTH,
            thumb,
        ]);
        observed_opacity.set(1.0);
    });

    let track = {
        let metrics = Rc::clone(&metrics);
        let key = viewport_key.to_owned();
        el().key(format!("{viewport_key}-scroll-track"))
            .pin(None, Some(INSET), Some(INSET), Some(INSET))
            .w(WIDTH)
            .live_opacity(&thumb_opacity)
            .a11y_hidden()
            .wheel_passes_below()
            .on_drag_any(move |d: &mut Drag, tx: &mut Tx| {
                if d.phase != Phase::Down {
                    return;
                }
                let m = metrics.get();
                if m.max <= 0.0 {
                    return;
                }
                let travel = (m.track - m.thumb).max(0.0);
                let top = travel * (m.offset / m.max).clamp(0.0, 1.0);
                if d.y >= top && d.y <= top + m.thumb {
                    return;
                }
                let step = (m.viewport * PAGE).max(1.0);
                let next = if d.y < top {
                    m.offset - step
                } else {
                    m.offset + step
                };
                tx.scroll_bar_to(key.clone(), 0.0, next.clamp(0.0, m.max));
            })
    };

    let thumb = {
        let metrics = Rc::clone(&metrics);
        let key = viewport_key.to_owned();
        el().key(format!("{viewport_key}-scroll-thumb"))
            .cursor(Cursor::Grab)
            .radius(8.0)
            .fill(t.line)
            .hover_fill(t.line_hover)
            .live_rect(&thumb_rect)
            .live_opacity(&thumb_opacity)
            .a11y_hidden()
            .wheel_passes_below()
            .on_drag_any(move |d: &mut Drag, tx: &mut Tx| {
                let m = metrics.get();
                if m.max <= 0.0 {
                    return;
                }
                match d.phase {
                    Phase::Down => d.data = m.offset,
                    Phase::Move => {
                        let travel = (m.track - m.thumb).max(1.0);
                        let next = d.data + d.dy * (m.max / travel);
                        tx.scroll_bar_to(key.clone(), 0.0, next.clamp(0.0, m.max));
                    }
                    Phase::Up => {}
                }
            })
    };

    let content = col()
        .key(format!("{viewport_key}-scroll-content"))
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .h_full()
        .child(viewport);

    el().key(format!("{viewport_key}-scroll-area"))
        .w_full()
        .min_w(0.0)
        .child(content)
        .child(el().w(GUTTER).h_full())
        .child(track)
        .child(thumb)
}
