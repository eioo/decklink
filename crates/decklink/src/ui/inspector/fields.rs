use rune::{Cursor, El, HasPopup, Icon, TextEdit, Tx, col, icon, row, text, text_input};

use crate::app::AppState;
use crate::app::inspector::target_label;
use crate::app::library_view::LibraryGroup;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::model::Confidence;
use crate::ui::icons::{CHEVRON_DOWN, CHEVRON_RIGHT, SETTINGS};
use crate::ui::theme::{CONTROL, RADIUS, Theme, type_};

const EXECUTABLE_KEY: &str = "inspector-executable";
const WORKING_DIRECTORY_KEY: &str = "inspector-working-directory";
const LAUNCH_OPTIONS_KEY: &str = "inspector-launch-options";

pub fn display_name(s: &AppState, t: &Theme) -> El {
    col()
        .w_full()
        .gap(4.0)
        .child(text("Display name").font(type_::LABEL).color(t.fg_muted))
        .child(
            text_input(&s.inspector.draft.title, type_::BODY)
                .key("inspector-name")
                .label("Display name")
                .single_line()
                .disabled(s.inspector.saving)
                .h(CONTROL)
                .px(12.0)
                .radius(RADIUS)
                .fill(t.window)
                .border(1.0, t.line)
                .on_edit(|s: &mut AppState| &mut s.inspector.draft.title),
        )
}

pub fn launch_target(s: &AppState, t: &Theme, group: &LibraryGroup) -> El {
    if group.targets.len() < 2 {
        return col().w_full();
    }
    let dirty = s.inspector_dirty();
    let disabled = s.inspector.saving || dirty;
    let mut rows = vec![select_trigger(
        "inspector-target-select",
        "Launch target",
        &target_label(&group.target),
        disabled,
        s.inspector.target_menu_open,
        t,
        |s: &mut AppState, tx: &mut Tx| s.open_launch_target_menu(tx),
    )];
    if dirty {
        rows.push(
            text("Save or discard your edits before changing the launch target.")
                .font(type_::METADATA)
                .color(t.fg_faint),
        );
    }
    section(t, "Launch target", rows)
}

pub fn launch_settings(s: &AppState, t: &Theme, target: &ScanCandidate) -> El {
    let mut fields = col()
        .w_full()
        .gap(12.0)
        .child(path_field(
            "Executable",
            EXECUTABLE_KEY,
            &s.inspector.draft.executable,
            s.inspector.saving,
            t,
        ))
        .child(path_field(
            "Working directory",
            WORKING_DIRECTORY_KEY,
            &s.inspector.draft.working_directory,
            s.inspector.saving,
            t,
        ))
        .child(path_field(
            "Launch arguments",
            LAUNCH_OPTIONS_KEY,
            &s.inspector.draft.launch_options,
            s.inspector.saving,
            t,
        ));
    if target.kind == crate::discovery::executable::ExecutableKind::WindowsPe {
        fields = fields.child(compatibility(s, t));
    }

    disclosure(
        "inspector-launch-settings",
        "Launch settings",
        &SETTINGS,
        s.inspector.launch_open,
        t,
        |s: &mut AppState| s.inspector.launch_open = !s.inspector.launch_open,
        fields,
    )
}

pub fn detection(s: &AppState, t: &Theme, target: &ScanCandidate) -> El {
    let mut content = col()
        .w_full()
        .gap(6.0)
        .child(pair(t, "Engine", target.engine.label()))
        .child(pair(t, "Role", target.role.label()))
        .child(pair(t, "Kind", kind_label(target)))
        .child(pair(
            t,
            "Selection",
            confidence_label(target.selection_confidence),
        ))
        .child(pair(
            t,
            "Identity",
            confidence_label(target.identity_confidence),
        ))
        .child(pair(
            t,
            "Launch",
            confidence_label(target.launch_confidence),
        ));
    if let Some(product) = target.metadata.product_name.as_deref() {
        content = content.child(pair(t, "Product", product));
    }
    if !target.reasons.is_empty() {
        content = content.child(
            col()
                .w_full()
                .gap(2.0)
                .child(text("Reasons").font(type_::METADATA).color(t.fg_faint))
                .children(target.reasons.iter().map(|reason| {
                    text(reason.clone())
                        .font(type_::METADATA)
                        .color(t.fg_muted)
                        .wrap_anywhere()
                })),
        );
    }

    disclosure(
        "inspector-detection",
        "Detection details",
        &SETTINGS,
        s.inspector.detection_open,
        t,
        |s: &mut AppState| s.inspector.detection_open = !s.inspector.detection_open,
        content,
    )
}

fn compatibility(s: &AppState, t: &Theme) -> El {
    let current = &s.inspector.draft.compatibility_tool;
    let label = if current.is_empty() {
        "Steam default".to_owned()
    } else {
        s.inspector
            .tools
            .as_ref()
            .and_then(|tools| {
                tools
                    .iter()
                    .find(|tool| tool.id == *current)
                    .map(|tool| tool.label.clone())
            })
            .unwrap_or_else(|| format!("Saved ({current})"))
    };
    let disabled = s.inspector.saving;
    let mut field = col()
        .w_full()
        .gap(4.0)
        .child(
            text("Steam compatibility")
                .font(type_::LABEL)
                .color(t.fg_muted),
        )
        .child(select_trigger(
            "inspector-compatibility-select",
            "Steam compatibility",
            &label,
            disabled,
            s.inspector.compatibility_menu_open,
            t,
            |s: &mut AppState, tx: &mut Tx| s.open_compatibility_menu(tx),
        ));
    if let Some(error) = &s.inspector.tools_error {
        field = field.child(
            text(error.clone())
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    } else if s.inspector.tools_loading {
        field = field.child(
            text("Loading installed compatibility tools…")
                .font(type_::METADATA)
                .color(t.fg_faint),
        );
    } else {
        field = field.child(
            text("Used when importing into a running Steam client.")
                .font(type_::METADATA)
                .color(t.fg_faint),
        );
    }
    field
}

fn path_field(label: &str, key: &'static str, edit: &TextEdit, disabled: bool, t: &Theme) -> El {
    let field = text_input(edit, type_::MONO)
        .key(key)
        .label(label.to_owned())
        .single_line()
        .disabled(disabled)
        .h(CONTROL)
        .px(12.0)
        .radius(RADIUS)
        .fill(t.window)
        .border(1.0, t.line)
        .on_edit(move |s: &mut AppState| match key {
            EXECUTABLE_KEY => &mut s.inspector.draft.executable,
            WORKING_DIRECTORY_KEY => &mut s.inspector.draft.working_directory,
            _ => &mut s.inspector.draft.launch_options,
        });
    col()
        .w_full()
        .gap(4.0)
        .child(text(label.to_owned()).font(type_::LABEL).color(t.fg_muted))
        .child(field)
}

fn select_trigger(
    key: &'static str,
    label: &str,
    value: &str,
    disabled: bool,
    expanded: bool,
    t: &Theme,
    action: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let mut trigger = row()
        .key(key)
        .role("combobox")
        .label(label.to_owned())
        .h(CONTROL)
        .w_full()
        .px(12.0)
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .focusable(true)
        .press_on_return()
        .expanded(expanded)
        .has_popup(HasPopup::Listbox)
        .fill(t.window)
        .border(1.0, t.line)
        .hover_border(t.line_hover)
        .child(
            text(value.to_owned())
                .font(type_::BODY)
                .color(if disabled { t.fg_faint } else { t.fg })
                .grow(1.0)
                .min_w(0.0)
                .max_lines(1),
        )
        .child(icon(&CHEVRON_DOWN, 16.0).color(t.fg_muted));
    if disabled {
        trigger = trigger.disabled(true).opacity(0.6);
    } else {
        trigger = trigger.cursor(Cursor::Pointer).on_press(action);
    }
    trigger
}

pub(super) fn disclosure(
    key: &'static str,
    title: &str,
    glyph: &'static Icon,
    open: bool,
    t: &Theme,
    toggle: fn(&mut AppState),
    content: El,
) -> El {
    let header = row()
        .key(key)
        .role("button")
        .label(title.to_owned())
        .min_h(44.0)
        .w_full()
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .hover_fill(t.raised)
        .on_press(move |s: &mut AppState| toggle(s))
        .child(icon(glyph, 16.0).color(t.fg_faint))
        .child(
            text(title.to_owned())
                .font(type_::COMPACT)
                .color(t.fg_muted)
                .grow(1.0),
        )
        .child(icon(if open { &CHEVRON_DOWN } else { &CHEVRON_RIGHT }, 16.0).color(t.fg_faint));
    let mut section = col()
        .w_full()
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle)
        .padding(0.0)
        .child(header);
    if open {
        section = section.child(col().w_full().pt(4.0).pb(12.0).child(content));
    }
    section
}

pub fn section(t: &Theme, title: &str, rows: Vec<El>) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(
            text(title.to_owned())
                .font(type_::SECTION_LABEL)
                .color(t.fg_muted),
        )
        .child(col().w_full().gap(6.0).children(rows))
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
                .w(84.0),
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
