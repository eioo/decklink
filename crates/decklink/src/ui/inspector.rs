use rune::{
    Color, Cursor, El, ScrollSpec, SurfaceFit, col, el, icon, row, spacer, text, text_input,
};

use crate::app::AppState;
use crate::app::library_view::LibraryGroup;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::discovery::model::Confidence;
use crate::ui::components::status_dot;
use crate::ui::cover_tone;
use crate::ui::icons::CLOSE;
use crate::ui::theme::{CONTROL, HEADER, RADIUS, RADIUS_CARD, Theme, type_};

pub const WIDTH: f32 = 328.0;

pub fn view(s: &AppState, t: &Theme, group: &LibraryGroup, compact: bool) -> El {
    let target = &group.target;
    let tone = cover_tone(&group.title, t);
    let top = HEADER + if compact { 48.0 } else { 0.0 };

    let mut body = col()
        .key("inspector-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(16.0)
        .gap(16.0)
        .scroll(ScrollSpec::default())
        .child(hero(s, t, group, tone))
        .child(name_field(s, t))
        .child(section(
            t,
            "Launch target",
            vec![
                detail(t, "Executable", &target.executable, true),
                detail(t, "Working directory", &target.working_directory, true),
            ],
        ))
        .child(section(
            t,
            "Detection",
            vec![
                pair(t, "Engine", target.engine.label()),
                pair(t, "Role", target.role.label()),
                pair(t, "Kind", kind_label(target)),
                pair(
                    t,
                    "Selection",
                    confidence_label(target.selection_confidence),
                ),
                pair(t, "Identity", confidence_label(target.identity_confidence)),
                pair(t, "Launch", confidence_label(target.launch_confidence)),
            ],
        ));

    if group.targets.len() > 1 {
        body = body.child(section(
            t,
            "Other targets",
            group
                .targets
                .iter()
                .filter(|candidate| candidate.id != target.id)
                .map(|candidate| target_row(t, candidate))
                .collect(),
        ));
    }

    if let Some(product) = target.metadata.product_name.as_deref() {
        body = body.child(section(t, "Product", vec![pair(t, "Name", product)]));
    }

    let mut panel = col()
        .key("inspector")
        .role("dialog")
        .label(format!("Game details for {}", group.title))
        .pin(None, Some(top), Some(0.0), Some(0.0))
        .w(WIDTH)
        .fill(t.surface)
        .border_sides([0.0, 0.0, 0.0, 1.0], t.line)
        .shadow(18.0, 48.0, t.window.alpha(0.6))
        .child(header(t))
        .child(body);

    if s.inspector_dirty() || s.inspector_saving || s.inspector_error.is_some() {
        panel = panel.child(footer(s, t));
    }
    panel
}

fn header(t: &Theme) -> El {
    row()
        .key("inspector-header")
        .w_full()
        .h(48.0)
        .px(16.0)
        .gap(8.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.line_subtle)
        .child(
            text("Game details")
                .font(type_::COMPACT)
                .color(t.fg_muted)
                .grow(1.0),
        )
        .child(
            el().key("inspector-close")
                .role("button")
                .label("Close game details")
                .focusable(true)
                .press_on_return()
                .size(CONTROL, CONTROL)
                .center()
                .radius(RADIUS)
                .cursor(Cursor::Pointer)
                .hover_fill(t.raised)
                .on_press(|s: &mut AppState| s.close_inspector())
                .child(icon(&CLOSE, 18.0).color(t.fg_muted)),
        )
}

fn hero(s: &AppState, t: &Theme, group: &LibraryGroup, tone: Color) -> El {
    let target = &group.target;
    let (status_color, status) = status(target, t);

    row()
        .w_full()
        .gap(12.0)
        .child(hero_cover(s, t, &target.id, tone))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(
                    text(group.title.clone())
                        .font(type_::TITLE)
                        .color(t.fg)
                        .wrap()
                        .max_lines(4),
                )
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(status_dot(status_color))
                        .child(text(status).font(type_::METADATA).color(status_color)),
                )
                .child(
                    text(group.root.clone())
                        .font(type_::METADATA)
                        .color(t.fg_faint)
                        .max_lines(2)
                        .wrap_anywhere(),
                ),
        )
}

fn hero_cover(s: &AppState, t: &Theme, candidate_id: &str, tone: Color) -> El {
    let mut cover = el()
        .size(96.0, 144.0)
        .radius(RADIUS_CARD)
        .clip_rounded(RADIUS_CARD)
        .border(1.0, t.line)
        .fill(tone);
    if let Some(image) = s.artwork_for(candidate_id) {
        cover = cover.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        );
    }
    cover
}

fn section(t: &Theme, title: &str, rows: Vec<El>) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(text(title).font(type_::LABEL).color(t.fg_muted))
        .child(col().w_full().gap(6.0).children(rows))
}

fn detail(t: &Theme, label: &str, value: &str, mono: bool) -> El {
    col()
        .w_full()
        .gap(2.0)
        .child(text(label).font(type_::METADATA).color(t.fg_faint))
        .child(
            text(value.to_owned())
                .font(if mono { type_::MONO } else { type_::BODY })
                .color(t.fg)
                .wrap_anywhere(),
        )
}

fn pair(t: &Theme, label: &str, value: &str) -> El {
    row()
        .w_full()
        .gap(8.0)
        .items_start()
        .child(
            text(label.to_owned())
                .font(type_::METADATA)
                .color(t.fg_faint)
                .w(96.0),
        )
        .child(
            text(value.to_owned())
                .font(type_::BODY)
                .color(t.fg)
                .grow(1.0)
                .min_w(0.0)
                .wrap_anywhere(),
        )
}

fn target_row(t: &Theme, candidate: &ScanCandidate) -> El {
    row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(candidate.title.clone())
                        .font(type_::BODY)
                        .color(t.fg)
                        .max_lines(1),
                )
                .child(
                    text(candidate.role.label())
                        .font(type_::METADATA)
                        .color(t.fg_faint),
                ),
        )
        .child(
            text(if candidate.recommended {
                "Recommended"
            } else {
                ""
            })
            .font(type_::METADATA)
            .color(t.accent),
        )
}

fn name_field(s: &AppState, t: &Theme) -> El {
    col()
        .w_full()
        .gap(4.0)
        .child(text("Display name").font(type_::METADATA).color(t.fg_muted))
        .child(
            text_input(&s.inspector_title, type_::BODY)
                .key("inspector-name")
                .label("Display name")
                .single_line()
                .disabled(s.inspector_saving)
                .h(40.0)
                .px(12.0)
                .radius(RADIUS)
                .fill(t.window)
                .border(1.0, t.line)
                .on_edit(|s: &mut AppState| &mut s.inspector_title),
        )
}

fn footer(s: &AppState, t: &Theme) -> El {
    let mut bar = row()
        .key("inspector-footer")
        .w_full()
        .min_h(64.0)
        .px(16.0)
        .py(10.0)
        .gap(8.0)
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line);
    if let Some(error) = &s.inspector_error {
        bar = bar.child(
            text(error.clone())
                .font(type_::METADATA)
                .color(t.danger)
                .grow(1.0)
                .min_w(0.0)
                .wrap_anywhere(),
        );
    } else {
        bar = bar.child(spacer());
    }
    bar = bar.child(
        crate::ui::components::button(
            "inspector-cancel",
            "Cancel",
            crate::ui::components::Variant::Ghost,
            t,
        )
        .on_press(|s: &mut AppState| s.cancel_inspector_edit()),
    );
    let (key, label) = if s.inspector_saving {
        ("inspector-saving", "Saving…")
    } else {
        ("inspector-save", "Save changes")
    };
    let save =
        crate::ui::components::button(key, label, crate::ui::components::Variant::Primary, t)
            .disabled(s.inspector_saving)
            .opacity(if s.inspector_saving { 0.6 } else { 1.0 });
    let save = if s.inspector_saving {
        save
    } else {
        save.on_press(|s: &mut AppState| s.save_inspector())
    };
    bar.child(save)
}

fn status(candidate: &ScanCandidate, t: &Theme) -> (Color, &'static str) {
    match candidate.status {
        CandidateStatus::Discovered => (t.success, "Not imported"),
        CandidateStatus::InSteam => (t.success, "In Steam"),
        CandidateStatus::Conflict => (t.warning, "Steam name conflict"),
        CandidateStatus::Unavailable => (t.danger, "Unavailable"),
    }
}

fn kind_label(candidate: &ScanCandidate) -> &'static str {
    match candidate.kind {
        crate::discovery::executable::ExecutableKind::WindowsPe => "Windows executable",
        crate::discovery::executable::ExecutableKind::LinuxElf => "Linux executable",
        crate::discovery::executable::ExecutableKind::AppImage => "AppImage",
        crate::discovery::executable::ExecutableKind::Script => "Script",
    }
}

fn confidence_label(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::High => "High",
        Confidence::Medium => "Medium",
        Confidence::Low => "Low",
        Confidence::Unknown => "Unknown",
    }
}
