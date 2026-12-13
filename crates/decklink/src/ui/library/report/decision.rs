use rune::{Align, Cursor, El, TextEdit, col, el, icon, row, text, text_input};

use crate::app::AppState;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::discovery::duplicates::{ShortcutMatch, ShortcutMatchKind};
use crate::discovery::model::Installation;
use crate::ui::components::{Variant, button_with_label, status_dot};
use crate::ui::icons::CHECK;
use crate::ui::theme::{COMPACT_CONTROL, CONTROL, RADIUS, Theme, type_};

use super::confidence;

pub(super) fn form(s: &AppState, t: &Theme, installation: &Installation, busy: bool) -> El {
    let Some(draft) = s.report.drafts.get(&installation.id) else {
        return col();
    };
    let id = &installation.id;
    let app_id_empty = draft.app_id.text.trim().is_empty();
    let mut form = col()
        .key(format!("report-decisions-{id}"))
        .w(300.0)
        .min_w(260.0)
        .gap(8.0)
        .child(input_field(
            format!("report-title-{id}"),
            "Title",
            &draft.title,
            t,
            busy,
            {
                let id = id.clone();
                move |s: &mut AppState| {
                    s.report.clear_feedback(&id);
                    &mut s.report.drafts.get_mut(&id).expect("report draft").title
                }
            },
        ))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    input_field(
                        format!("report-app-id-{id}"),
                        "Local App ID",
                        &draft.app_id,
                        t,
                        busy,
                        {
                            let id = id.clone();
                            move |s: &mut AppState| {
                                s.report.clear_feedback(&id);
                                &mut s.report.drafts.get_mut(&id).expect("report draft").app_id
                            }
                        },
                    )
                    .grow(1.0),
                )
                .child(
                    input_field(
                        format!("report-sgdb-id-{id}"),
                        "SGDB game ID",
                        &draft.sgdb_id,
                        t,
                        busy,
                        {
                            let id = id.clone();
                            move |s: &mut AppState| {
                                s.report.clear_feedback(&id);
                                &mut s.report.drafts.get_mut(&id).expect("report draft").sgdb_id
                            }
                        },
                    )
                    .grow(1.0),
                ),
        )
        .child(input_field(
            format!("report-sgdb-name-{id}"),
            "SGDB name",
            &draft.sgdb_name,
            t,
            busy,
            {
                let id = id.clone();
                move |s: &mut AppState| {
                    s.report.clear_feedback(&id);
                    &mut s
                        .report
                        .drafts
                        .get_mut(&id)
                        .expect("report draft")
                        .sgdb_name
                }
            },
        ))
        .child(checkbox(
            format!("report-confirmed-{id}"),
            "Confirmed installation",
            draft.confirmed,
            busy,
            t,
            {
                let id = id.clone();
                move |s: &mut AppState| s.toggle_report_confirmed(&id)
            },
        ));

    let mut actions = row().gap(8.0).flex_wrap();
    actions = actions.child(
        button_with_label(
            format!("report-save-{id}"),
            "Save decisions",
            Variant::Primary,
            t,
        )
        .on_press({
            let id = id.clone();
            move |s: &mut AppState| s.save_report_installation(&id)
        }),
    );
    let mut validate = button_with_label(
        format!("report-validate-{id}"),
        "Validate with PICS",
        Variant::Secondary,
        t,
    )
    .on_press({
        let id = id.clone();
        move |s: &mut AppState| s.validate_report_installation(&id)
    });
    if busy {
        actions = actions.disabled(true).opacity(0.6);
    } else if app_id_empty {
        validate = validate.disabled(true).opacity(0.6);
    }
    form = form.child(actions.child(validate));

    if let Some(message) = s
        .report
        .notice
        .as_ref()
        .filter(|feedback| feedback.installation_id == *id)
    {
        form = form.child(
            text(message.text.clone())
                .key(format!("report-notice-{id}"))
                .role("status")
                .font(type_::METADATA)
                .color(t.success)
                .wrap_anywhere(),
        );
    }
    if let Some(error) = s
        .report
        .error
        .as_ref()
        .filter(|feedback| feedback.installation_id == *id)
    {
        form = form.child(
            text(error.text.clone())
                .key(format!("report-error-{id}"))
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }

    let identity = &installation.identity;
    form = form
        .child(
            text(format!(
                "Identity: {}{}",
                identity
                    .app_id_source
                    .as_deref()
                    .unwrap_or("unknown source"),
                if identity.pics_validated {
                    " · PICS validated"
                } else {
                    ""
                }
            ))
            .font(type_::METADATA)
            .color(t.fg_muted)
            .wrap_anywhere(),
        )
        .child(
            text(format!(
                "PICS launch options: {}",
                identity.pics_launch_options.len()
            ))
            .font(type_::METADATA)
            .color(t.fg_muted),
        );
    if !identity.pics_launch_options.is_empty() {
        form = form.child(col().w_full().gap(2.0).children(
            identity.pics_launch_options.iter().map(|option| {
                let mut line = option
                    .executable
                    .clone()
                    .unwrap_or_else(|| "unknown".to_owned());
                if option.default {
                    line.push_str(" (default)");
                }
                if let Some(path) = &option.matched_relative_path {
                    line.push_str(&format!(" → {path}"));
                } else {
                    line.push_str(" (no local match)");
                }
                text(line)
                    .font(type_::METADATA)
                    .color(t.fg_faint)
                    .wrap_anywhere()
            }),
        ));
    }
    form
}

pub(super) fn target_row(
    s: &AppState,
    t: &Theme,
    installation: &Installation,
    target: &ScanCandidate,
    shortcut: Option<&ShortcutMatch>,
    busy: bool,
) -> El {
    let draft = s.report.drafts.get(&installation.id);
    let preferred = draft
        .and_then(|draft| draft.preferred.as_deref())
        .is_some_and(|id| id == target.id);
    let alternative = draft.is_some_and(|draft| draft.alternative.contains(&target.id));
    let ignored = draft.is_some_and(|draft| draft.ignored.contains(&target.id));

    let mut badges = row().gap(8.0).flex_wrap();
    if target.recommended {
        badges = badges.child(text("Recommended").font(type_::METADATA).color(t.accent));
    }
    if target.auxiliary {
        badges = badges.child(text("Auxiliary").font(type_::METADATA).color(t.fg_faint));
    }
    if target.status == CandidateStatus::Unavailable {
        badges = badges.child(text("Unavailable").font(type_::METADATA).color(t.danger));
    }
    if let Some(shortcut) = shortcut {
        let (label, color) = match shortcut.kind {
            ShortcutMatchKind::Executable => ("In Steam", t.success),
            ShortcutMatchKind::Name => ("Name already in Steam", t.warning),
        };
        badges = badges
            .child(status_dot(color))
            .child(text(label).font(type_::METADATA).color(color))
            .child(
                text(format!("{} · {}", shortcut.app_name, shortcut.app_id))
                    .font(type_::METADATA)
                    .color(t.fg_faint),
            );
    }

    let toggles = row()
        .gap(12.0)
        .flex_wrap()
        .child(checkbox(
            format!("report-alternative-{}", target.id),
            "Alternative",
            alternative,
            busy,
            t,
            {
                let installation_id = installation.id.clone();
                let target_id = target.id.clone();
                move |s: &mut AppState| s.toggle_report_alternative(&installation_id, &target_id)
            },
        ))
        .child(checkbox(
            format!("report-ignore-{}", target.id),
            "Ignore",
            ignored,
            busy,
            t,
            {
                let installation_id = installation.id.clone();
                let target_id = target.id.clone();
                move |s: &mut AppState| s.toggle_report_ignored(&installation_id, &target_id)
            },
        ))
        .child(confidence(t, "Selection", target.selection_confidence))
        .child(confidence(t, "Launch", target.launch_confidence));

    row()
        .key(format!("report-target-{}", target.id))
        .w_full()
        .gap(10.0)
        .items_start()
        .py(6.0)
        .child(radio(
            format!("report-preferred-{}", target.id),
            format!("Prefer {}", target.title),
            preferred,
            busy,
            t,
            {
                let installation_id = installation.id.clone();
                let target_id = target.id.clone();
                move |s: &mut AppState| s.set_report_preferred(&installation_id, &target_id)
            },
        ))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(target.title.clone())
                        .font(type_::COMPACT)
                        .color(t.fg)
                        .max_lines(1),
                )
                .child(badges)
                .child(
                    text(target.relative_path.clone())
                        .font(type_::MONO)
                        .color(t.fg_faint)
                        .wrap_anywhere(),
                )
                .child(toggles),
        )
        .child(
            text(target.role.label())
                .font(type_::METADATA)
                .color(t.fg_muted),
        )
}

fn input_field(
    key: String,
    label: &str,
    value: &TextEdit,
    t: &Theme,
    disabled: bool,
    edit: impl for<'a> Fn(&'a mut AppState) -> &'a mut TextEdit + 'static,
) -> El {
    col()
        .w_full()
        .gap(2.0)
        .child(
            text(label.to_owned())
                .font(type_::METADATA)
                .color(t.fg_muted),
        )
        .child(
            text_input(value, type_::BODY)
                .align_y(Align::Center)
                .key(key)
                .label(label)
                .single_line()
                .disabled(disabled)
                .w_full()
                .h(CONTROL)
                .px(10.0)
                .radius(RADIUS)
                .fill(t.window)
                .border(1.0, t.line)
                .on_edit(edit),
        )
}

fn radio(
    key: String,
    label: String,
    checked: bool,
    disabled: bool,
    t: &Theme,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    let mut control = el()
        .key(key)
        .role("radio")
        .label(label)
        .checked(checked)
        .focusable(true)
        .press_on_return()
        .size(CONTROL, CONTROL)
        .center()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .on_press(move |s: &mut AppState| on_press(s))
        .child(
            el().size(18.0, 18.0)
                .radius(9.0)
                .center()
                .border(1.0, if checked { t.accent } else { t.line })
                .children(if checked {
                    vec![el().size(8.0, 8.0).radius(4.0).fill(t.accent)]
                } else {
                    Vec::new()
                }),
        );
    if disabled {
        control = control.disabled(true).opacity(0.6);
    } else {
        control = control.cursor(Cursor::Pointer);
    }
    control
}

fn checkbox(
    key: String,
    label: &str,
    checked: bool,
    disabled: bool,
    t: &Theme,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    let mut control = el()
        .key(key)
        .role("checkbox")
        .label(label)
        .checked(checked)
        .focusable(true)
        .press_on_return()
        .h(COMPACT_CONTROL)
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .hover_fill(t.raised)
        .on_press(move |s: &mut AppState| on_press(s))
        .child(
            el().size(18.0, 18.0)
                .center()
                .radius(4.0)
                .fill(if checked { t.accent } else { t.window })
                .border(1.0, if checked { t.accent } else { t.line })
                .children(if checked {
                    vec![icon(&CHECK, 14.0).color(t.accent_ink)]
                } else {
                    Vec::new()
                }),
        )
        .child(
            text(label.to_owned())
                .font(type_::METADATA)
                .color(if checked { t.fg } else { t.fg_muted }),
        );
    if disabled {
        control = control.disabled(true).opacity(0.6);
    } else {
        control = control.cursor(Cursor::Pointer);
    }
    control
}
