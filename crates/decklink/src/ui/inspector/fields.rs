use rune::{Cursor, El, Icon, TextEdit, Tx, col, el, icon, row, text, text_input};

use crate::app::AppState;
use crate::app::inspector::target_label;
use crate::app::library_view::LibraryGroup;
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::discovery::model::Confidence;
use crate::ui::components::{Variant, button, button_compact, button_with_label, select_trigger};
use crate::ui::icons::{CHEVRON_DOWN, CHEVRON_RIGHT, SETTINGS, TRASH};
use crate::ui::theme::{CONTROL, RADIUS, Theme, type_};

const EXECUTABLE_KEY: &str = "inspector-executable";
const WORKING_DIRECTORY_KEY: &str = "inspector-working-directory";
const LAUNCH_OPTIONS_KEY: &str = "inspector-launch-options";

pub fn display_name(s: &AppState, t: &Theme, reduced_motion: bool) -> El {
    let mut field = col().w_full().h(CONTROL).child(
        text_input(&s.inspector.draft.title, type_::BODY)
            .key("inspector-name")
            .label("Display name")
            .single_line()
            .disabled(s.inspector.saving)
            .w_full()
            .h(CONTROL)
            .px(12.0)
            .radius(RADIUS)
            .fill(t.window)
            .border(1.0, t.line)
            .on_edit(|s: &mut AppState| &mut s.inspector.draft.title),
    );
    if s.inspector.name_feedback_until.is_some() && !reduced_motion {
        field = field.child(
            el().key(format!(
                "inspector-name-highlight-{}",
                s.inspector.name_feedback_id
            ))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(RADIUS)
            .border(1.0, t.accent)
            .focusable(false)
            .transition(rune::Transition::opacity()),
        );
    }
    col()
        .key("inspector-display-name")
        .w_full()
        .gap(4.0)
        .child(text("Display name").font(type_::LABEL).color(t.fg_muted))
        .child(field)
}

pub fn existing_shortcut(s: &AppState, t: &Theme, candidate_id: &str) -> Option<El> {
    let library = s.library.as_ref()?;
    let shortcut = library
        .shortcut_matches
        .iter()
        .find(|shortcut| shortcut.candidate_id == candidate_id)?;
    Some(
        text(format!(
            "Existing shortcut: {} · App ID {}",
            shortcut.app_name, shortcut.app_id
        ))
        .key("inspector-existing-shortcut")
        .font(type_::METADATA)
        .color(t.fg_muted)
        .wrap_anywhere()
        .padding(10.0)
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line_subtle),
    )
}

pub fn primary_action(s: &AppState, t: &Theme, target: &ScanCandidate) -> El {
    let dirty = s.inspector_dirty();
    let unavailable = target.status == CandidateStatus::Unavailable;
    let can_save_first = target.status == CandidateStatus::InSteam;
    let disabled = unavailable
        || s.inspector.saving
        || s.inspector.removing_manual
        || s.artwork_ui.busy()
        || (dirty && !can_save_first);
    let label = match target.status {
        CandidateStatus::Unavailable => "Executable unavailable",
        CandidateStatus::InSteam => "Update in Steam library",
        CandidateStatus::Conflict => "Review in Steam",
        CandidateStatus::Discovered => "Import to Steam",
    };
    let label = if dirty && can_save_first {
        "Save and update in Steam"
    } else {
        label
    };
    let mut action = button_with_label("inspector-primary", label, Variant::Primary, t).w_full();
    if disabled {
        action = action.disabled(true).opacity(0.6);
    } else {
        action = action.on_press(|s: &mut AppState| s.request_import_review());
    }
    let mut result = col()
        .key("inspector-primary-section")
        .w_full()
        .gap(4.0)
        .child(action);
    if unavailable {
        result = result.child(
            text("This executable is not currently readable.")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap(),
        );
    } else if dirty && !can_save_first {
        result = result.child(
            text("Save or discard your edits before importing.")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap(),
        );
    } else if dirty && can_save_first {
        result = result.child(
            text("Your DeckLink edits are saved first, then the Steam shortcut is reviewed.")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap(),
        );
    }
    result
}

pub fn remove_manual(s: &AppState, t: &Theme) -> El {
    let disabled = s.inspector_dirty()
        || s.inspector.saving
        || s.inspector.removing_manual
        || s.artwork_ui.busy();
    let label = if s.inspector.removing_manual {
        "Removing…"
    } else if s.inspector.confirm_remove_manual {
        "Confirm removal"
    } else {
        "Remove manual selection"
    };
    let mut remove = button_compact(
        "inspector-remove-manual",
        label,
        if s.inspector.confirm_remove_manual {
            Variant::Danger
        } else {
            Variant::Secondary
        },
        t,
    );
    if disabled {
        remove = remove.disabled(true).opacity(0.6);
    } else {
        remove = remove.on_press(|s: &mut AppState| s.request_remove_manual_selection());
    }
    let mut keep = button_compact("inspector-keep-manual", "Keep selection", Variant::Ghost, t);
    if s.inspector.saving || s.inspector.removing_manual {
        keep = keep.disabled(true).opacity(0.6);
    } else {
        keep = keep.on_press(|s: &mut AppState| s.keep_manual_selection());
    }

    let mut content = col()
        .w_full()
        .gap(6.0)
        .child(
            text("Removes this manual selection from DeckLink. Game files are not deleted.")
                .font(type_::METADATA)
                .color(t.fg_muted)
                .wrap(),
        )
        .child(remove);
    if s.inspector.confirm_remove_manual {
        content = content.child(keep);
    }
    disclosure(
        "inspector-remove-manual-section",
        "Remove from DeckLink",
        &TRASH,
        s.inspector.remove_open,
        t,
        |s: &mut AppState| s.inspector.remove_open = !s.inspector.remove_open,
        content,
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
    section(t, "Launch target", rows).key("inspector-launch-target")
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
    if let Some(installation) = s.library.as_ref().and_then(|library| {
        library
            .installations
            .iter()
            .find(|installation| installation.id == target.installation_id)
    }) {
        let identity = &installation.identity;
        if let Some(app_id) = identity.app_id {
            content = content.child(pair(
                t,
                "App ID",
                &format!(
                    "{app_id} · {}",
                    identity
                        .app_id_source
                        .as_deref()
                        .unwrap_or("unknown source")
                ),
            ));
        }
        if identity.sgdb_game_id.is_some() || identity.sgdb_name.is_some() {
            let value = match (&identity.sgdb_game_id, &identity.sgdb_name) {
                (Some(id), Some(name)) => format!("{id} · {name}"),
                (Some(id), None) => id.to_string(),
                (None, Some(name)) => name.clone(),
                (None, None) => String::new(),
            };
            content = content.child(pair(t, "SteamGridDB", &value));
        }
        content = content.child(pair(
            t,
            "PICS",
            if identity.pics_validated {
                "Validated"
            } else {
                "Not validated"
            },
        ));
        content = content.child(pair(
            t,
            "Launch options",
            &format!("{} from PICS", identity.pics_launch_options.len()),
        ));
    }
    if target.auxiliary {
        content = content.child(pair(t, "Excluded", "Auxiliary target"));
    }
    if target.ignored {
        content = content.child(pair(t, "Excluded", "Ignored path"));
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
    if !target.evidence.is_empty() {
        content = content.child(
            col()
                .w_full()
                .gap(2.0)
                .child(text("Evidence").font(type_::METADATA).color(t.fg_faint))
                .children(target.evidence.iter().map(|evidence| {
                    text(format!("{} · {}", evidence.kind, evidence.detail))
                        .font(type_::METADATA)
                        .color(t.fg_muted)
                        .wrap_anywhere()
                })),
        );
    }

    let mut report = button(
        "inspector-detection-report",
        "Open detection report",
        Variant::Secondary,
        t,
    )
    .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.open_report(tx));
    if s.inspector_dirty() || s.inspector.saving || s.artwork_ui.busy() || s.import.running {
        report = report.disabled(true);
    }
    content = content.child(report);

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
        .key(format!("{key}-section"))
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
