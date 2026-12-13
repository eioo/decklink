mod artwork;
mod fields;

use rune::{Color, Cursor, El, ScrollSpec, SurfaceFit, col, el, icon, row, text};

use crate::app::AppState;
use crate::app::library_view::LibraryGroup;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::ui::components::status_dot;
use crate::ui::cover_tone;
use crate::ui::icons::CLOSE;
use crate::ui::theme::{CONTROL, HEADER, RADIUS, RADIUS_CARD, Theme, type_};

pub const WIDTH: f32 = 328.0;

pub fn view(
    s: &AppState,
    t: &Theme,
    group: &LibraryGroup,
    compact: bool,
    reduced_motion: bool,
) -> El {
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
        .child(fields::display_name(s, t, reduced_motion));
    if let Some(shortcut) = fields::existing_shortcut(s, t, &target.id) {
        body = body.child(shortcut);
    }
    body = body
        .child(fields::primary_action(s, t, target))
        .child(artwork::panel(s, t, &target.id));
    if !s.inspector_dirty()
        && let Some(notice) = &s.inspector.saved_notice
    {
        body = body.child(
            text(notice.clone())
                .key("inspector-saved-notice")
                .font(type_::METADATA)
                .color(t.success),
        );
    }
    if group.targets.len() > 1 {
        body = body.child(fields::launch_target(s, t, group));
    }
    body = body
        .child(fields::launch_settings(s, t, target))
        .child(fields::detection(s, t, target));
    if target.manual {
        body = body.child(fields::remove_manual(s, t));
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
        .child(header(s, t))
        .child(body);

    if s.inspector_dirty()
        || s.inspector.saving
        || s.inspector.error.is_some()
        || s.inspector.confirm_discard
    {
        panel = panel.child(footer(s, t));
    }
    panel
}

fn header(s: &AppState, t: &Theme) -> El {
    let mut close = el()
        .key("inspector-close")
        .role("button")
        .label("Close game details")
        .focusable(true)
        .press_on_return()
        .size(CONTROL, CONTROL)
        .center()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .on_press(|s: &mut AppState| s.request_close_inspector())
        .child(icon(&CLOSE, 18.0).color(t.fg_muted));
    if s.inspector.saving {
        close = close.disabled(true).opacity(0.6);
    } else {
        close = close.cursor(Cursor::Pointer);
    }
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
        .child(close)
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
                        .font(type_::INSPECTOR_TITLE)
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
                    text(target.kind.label())
                        .key("inspector-kind")
                        .font(type_::METADATA)
                        .color(t.fg_faint)
                        .max_lines(2),
                ),
        )
}

fn hero_cover(s: &AppState, t: &Theme, candidate_id: &str, tone: Color) -> El {
    let (gradient_top, gradient_bottom) = crate::ui::cover_gradient(tone, t);
    let mut cover = el()
        .size(96.0, 144.0)
        .radius(RADIUS_CARD)
        .clip_rounded(RADIUS_CARD)
        .border(1.0, t.line)
        .fill(tone)
        .gradient(gradient_top, gradient_bottom);
    if let Some(image) = s.artwork_for(candidate_id) {
        cover = cover.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        );
    } else {
        cover = cover.child(crate::ui::placeholder_overlay("", t, 26.0, false, false));
    }
    cover
}

fn footer(s: &AppState, t: &Theme) -> El {
    let mut bar = col()
        .key("inspector-footer")
        .w_full()
        .min_h(64.0)
        .px(16.0)
        .py(10.0)
        .gap(8.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line);

    let mut copy = col().w_full().gap(2.0);
    let mut has_copy = false;
    if let Some(error) = &s.inspector.error {
        copy = copy.child(
            text(error.clone())
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
        has_copy = true;
    }
    if s.inspector.confirm_discard {
        copy = copy.child(
            text("Discard unsaved changes and close?")
                .font(type_::METADATA)
                .color(t.warning)
                .wrap_anywhere(),
        );
        has_copy = true;
    } else if s.inspector_dirty() {
        copy = copy.child(
            text(if s.inspector.draft.title.text.trim().is_empty() {
                "Enter a display name to save changes."
            } else {
                "Changes are saved in DeckLink, not Steam."
            })
            .key("inspector-footer-copy")
            .font(type_::METADATA)
            .color(t.fg_muted)
            .wrap(),
        );
        has_copy = true;
    }
    if has_copy {
        bar = bar.child(copy);
    }

    let mut actions = row()
        .key("inspector-footer-actions")
        .w_full()
        .gap(8.0)
        .center_y()
        .justify_end();

    if s.inspector.confirm_discard {
        actions = actions
            .child(
                crate::ui::components::button(
                    "inspector-keep-editing",
                    "Keep editing",
                    crate::ui::components::Variant::Ghost,
                    t,
                )
                .on_press(|s: &mut AppState| s.keep_editing_inspector()),
            )
            .child(
                crate::ui::components::button(
                    "inspector-discard-close",
                    "Discard and close",
                    crate::ui::components::Variant::Danger,
                    t,
                )
                .on_press(|s: &mut AppState| s.discard_and_close_inspector()),
            );
        return bar.child(actions);
    }

    let cancel_label = if s.inspector_dirty() {
        "Discard edits"
    } else {
        "Cancel"
    };
    actions = actions.child(
        crate::ui::components::button(
            "inspector-cancel",
            cancel_label,
            crate::ui::components::Variant::Ghost,
            t,
        )
        .disabled(s.inspector.saving)
        .opacity(if s.inspector.saving { 0.6 } else { 1.0 })
        .on_press(|s: &mut AppState| s.cancel_inspector_edit()),
    );
    let (key, label) = if s.inspector.saving {
        ("inspector-saving", "Saving…")
    } else {
        ("inspector-save", "Save changes")
    };
    let can_save = s.inspector_dirty()
        && !s.inspector.saving
        && !s.inspector.draft.title.text.trim().is_empty();
    let save =
        crate::ui::components::button(key, label, crate::ui::components::Variant::Primary, t)
            .disabled(!can_save)
            .opacity(if can_save { 1.0 } else { 0.6 });
    let save = if can_save {
        save.on_press(|s: &mut AppState| s.save_inspector())
    } else {
        save
    };
    bar.child(actions.child(save))
}

fn status(candidate: &ScanCandidate, t: &Theme) -> (Color, &'static str) {
    match candidate.status {
        CandidateStatus::Discovered => (t.success, "Not imported"),
        CandidateStatus::InSteam => (t.success, "In Steam"),
        CandidateStatus::Conflict => (t.warning, "Steam name conflict"),
        CandidateStatus::Unavailable => (t.danger, "Unavailable"),
    }
}
