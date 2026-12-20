use rune::{Color, Cursor, El, ImageFilter, ScrollSpec, SurfaceFit, col, el, icon, row, text};

use crate::app::AppState;
use crate::app::artwork_ui::provider_label;
use crate::artwork::model::{ArtworkAsset, ArtworkCategory, CandidateArtwork};
use crate::ui::icons::{CLOSE, IMAGE};
use crate::ui::theme::{CONTROL, RADIUS, RADIUS_CARD, Theme, type_};

const WIDTH: f32 = 760.0;
const CONTENT: f32 = WIDTH - 40.0 - crate::ui::scroll::GUTTER;
const GAP: f32 = 16.0;

pub fn view(s: &AppState, t: &Theme, window_height: f32) -> Option<El> {
    let group = s.inspected_group()?;
    let artwork = s.artwork_ui.for_candidate(&group.target.id)?;
    if artwork.choices.is_empty() {
        return None;
    }

    let close = el()
        .key("saved-artwork-close")
        .role("button")
        .label("Close saved artwork")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .size(CONTROL, CONTROL)
        .center()
        .radius(RADIUS)
        .cursor(Cursor::Pointer)
        .hover_fill(t.raised)
        .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_saved_artwork(tx))
        .child(icon(&CLOSE, 18.0).color(t.fg_muted));

    let header = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(text("Saved artwork").font(type_::TITLE).color(t.fg))
                .child(
                    text(format!(
                        "{} · {} · {} images",
                        group.title,
                        provider_label(artwork.provider),
                        artwork.choices.len()
                    ))
                    .font(type_::BODY)
                    .color(t.fg_muted)
                    .wrap(),
                ),
        )
        .child(close);

    let hero_width = CONTENT;
    let hero = preview(
        s,
        t,
        ArtworkCategory::Hero,
        asset(artwork, ArtworkCategory::Hero),
        hero_width,
        hero_width * 620.0 / 1920.0,
    );

    let fixed = [1.0_f32, 2.0, 1.35, 0.65];
    let available = CONTENT - GAP * 3.0;
    let ratio_total: f32 = fixed.iter().sum();
    let widths = fixed.map(|ratio| available * ratio / ratio_total);
    let categories = [
        ArtworkCategory::Portrait,
        ArtworkCategory::Landscape,
        ArtworkCategory::Logo,
        ArtworkCategory::Icon,
    ];
    let mut secondary = row().w_full().gap(GAP).items_start().shrink_by(0.0);
    for (index, category) in categories.into_iter().enumerate() {
        let width = widths[index];
        let frame_width = if category == ArtworkCategory::Icon {
            width.min(80.0)
        } else {
            width
        };
        let height = match category {
            ArtworkCategory::Portrait => frame_width * 3.0 / 2.0,
            ArtworkCategory::Landscape | ArtworkCategory::Logo => frame_width / 2.0,
            ArtworkCategory::Icon => frame_width,
            ArtworkCategory::Hero => unreachable!(),
        };
        let cell = col().w(width).min_w(0.0).items_center().child(preview(
            s,
            t,
            category,
            asset(artwork, category),
            frame_width,
            height,
        ));
        secondary = secondary.child(cell);
    }

    let mut body = col()
        .key("saved-artwork-body")
        .w_full()
        .gap(GAP)
        .max_h((window_height - 280.0).clamp(260.0, 560.0))
        .scroll(ScrollSpec::default())
        .child(hero)
        .child(secondary);
    if s.artwork_ui.images_loading {
        body = body.child(
            text("Loading artwork images…")
                .font(type_::METADATA)
                .color(t.fg_faint),
        );
    } else if let Some(error) = &s.artwork_ui.images_error {
        body = body.child(
            text(error.clone())
                .font(type_::METADATA)
                .color(t.danger)
                .wrap(),
        );
    }

    let body = crate::ui::scroll::scroll_area(body, "saved-artwork-body", t).w_full();

    let panel = col()
        .key("saved-artwork-dialog")
        .role("dialog")
        .label("Saved artwork")
        .directional_focus()
        .modal_tx(true, |s: &mut AppState, tx| s.close_saved_artwork(tx))
        .w(WIDTH)
        .padding(20.0)
        .gap(16.0)
        .radius(RADIUS_CARD)
        .fill(t.surface)
        .border(1.0, t.line)
        .shadow(18.0, 48.0, t.window.alpha(0.6))
        .child(header)
        .child(body);

    Some(
        el().key("saved-artwork-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(Color::BLACK.alpha(0.5))
            .center()
            .child(panel),
    )
}

fn asset(artwork: &CandidateArtwork, category: ArtworkCategory) -> Option<&ArtworkAsset> {
    artwork
        .choices
        .iter()
        .find(|choice| choice.category == category)
        .map(|choice| &choice.asset)
}

fn preview(
    s: &AppState,
    t: &Theme,
    category: ArtworkCategory,
    asset: Option<&ArtworkAsset>,
    width: f32,
    height: f32,
) -> El {
    let mut frame = el()
        .w(width)
        .h(height)
        .radius(RADIUS_CARD)
        .clip_rounded(RADIUS_CARD)
        .fill(t.sunken)
        .center();
    frame = frame.border(
        1.0,
        if asset.is_some() {
            t.line_subtle
        } else {
            t.line
        },
    );
    if let Some(asset) = asset {
        if let Some(image) = s.artwork_ui.images.get(&asset.url) {
            let mut preview = el()
                .w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fit);
            let (source_width, source_height) = image.pixels().size();
            if category == ArtworkCategory::Icon
                && (source_width as f32) < width
                && (source_height as f32) < height
            {
                preview = preview.image_filter(ImageFilter::Nearest);
            }
            frame = frame.child(preview);
        } else {
            frame = frame.child(unavailable(s, t, false));
        }
    } else {
        frame = frame.child(unavailable(s, t, true));
    }

    let mut caption = col().w(width).min_w(0.0).gap(2.0).child(
        text(category.label().to_owned())
            .font(type_::LABEL)
            .color(t.fg_muted),
    );
    if let Some(asset) = asset {
        caption = caption.child(
            text(format!(
                "{}×{}{}",
                asset.width,
                asset.height,
                asset
                    .author
                    .as_ref()
                    .map(|author| format!(" · {author}"))
                    .unwrap_or_default()
            ))
            .font(type_::METADATA)
            .color(t.fg_faint)
            .max_lines(1),
        );
    }
    col()
        .key(format!("saved-artwork-{}", category.label().to_lowercase()))
        .w(width)
        .gap(6.0)
        .shrink_by(0.0)
        .child(frame)
        .child(caption)
}

fn unavailable(s: &AppState, t: &Theme, missing: bool) -> El {
    col()
        .gap(4.0)
        .center()
        .child(icon(&IMAGE, 16.0).color(t.fg_faint))
        .child(
            text(if missing {
                "Not saved"
            } else if s.artwork_ui.images_loading {
                "Loading…"
            } else {
                "Preview unavailable"
            })
            .font(type_::METADATA)
            .color(t.fg_muted),
        )
}
