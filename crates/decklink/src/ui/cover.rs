use rune::{Color, El, SurfaceFit, col, el, icon};

use crate::app::AppState;
use crate::ui::icons::GAMEPAD;
use crate::ui::theme::{Theme, type_};
use crate::ui::{cover_gradient, cover_tone};

#[derive(Clone, Copy)]
pub enum Extent {
    Fixed { width: f32, height: f32 },
    FullWidth { aspect: f32 },
}

#[derive(Clone, Copy)]
pub struct CoverSpec {
    extent: Extent,
    radius: f32,
    border: Option<Color>,
    icon_size: f32,
    title: bool,
    label: bool,
}

impl CoverSpec {
    pub fn fixed(width: f32, height: f32) -> Self {
        Self {
            extent: Extent::Fixed { width, height },
            radius: 6.0,
            border: None,
            icon_size: 14.0,
            title: false,
            label: false,
        }
    }

    pub fn full_width(aspect: f32) -> Self {
        Self {
            extent: Extent::FullWidth { aspect },
            radius: 6.0,
            border: None,
            icon_size: 44.0,
            title: true,
            label: true,
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn border(mut self, color: Color) -> Self {
        self.border = Some(color);
        self
    }

    pub fn icon(mut self, size: f32) -> Self {
        self.icon_size = size;
        self
    }

    pub fn title(mut self, show: bool) -> Self {
        self.title = show;
        self
    }

    pub fn label(mut self, show: bool) -> Self {
        self.label = show;
        self
    }
}

/// Cover art for one candidate, including the one fallback policy.
pub fn cover(s: &AppState, t: &Theme, candidate_id: &str, title: &str, spec: CoverSpec) -> El {
    let tone = cover_tone(title, t);
    let (gradient_top, gradient_bottom) = cover_gradient(tone, t);
    let mut art = el()
        .radius(spec.radius)
        .clip_rounded(spec.radius)
        .fill(tone)
        .gradient(gradient_top, gradient_bottom);
    art = match spec.extent {
        Extent::Fixed { width, height } => art.size(width, height),
        Extent::FullWidth { aspect } => art.w_full().aspect_ratio(aspect),
    };
    if let Some(color) = spec.border {
        art = art.border(1.0, color);
    }
    if let Some(image) = s.artwork_for(candidate_id) {
        art.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        )
    } else {
        art.child(placeholder(
            title,
            t,
            spec.icon_size,
            spec.title,
            spec.label,
        ))
    }
}

fn placeholder(title: &str, t: &Theme, icon_size: f32, show_title: bool, show_label: bool) -> El {
    let mut content = col()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .padding(12.0)
        .gap(8.0)
        .center()
        .child(icon(&GAMEPAD, icon_size).color(t.fg_muted));
    if show_title {
        content = content.child(
            rune::text(title.to_owned())
                .font(type_::TITLE)
                .color(t.fg)
                .align(rune::Align::Center)
                .wrap()
                .max_lines(3),
        );
    }
    if show_label {
        content = content.child(
            rune::text("DECKLINK")
                .font(type_::LABEL)
                .color(t.fg_faint)
                .max_lines(1),
        );
    }
    content
}
