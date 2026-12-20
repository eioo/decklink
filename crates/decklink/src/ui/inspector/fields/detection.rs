//! Detection detail rows, identity editing and evidence.

use rune::{El, col, row, text};

use super::disclosure;
use crate::app::AppState;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::model::{Confidence, Installation};
use crate::ui::components::{Variant, button_with_label, labeled_input};
use crate::ui::icons::SETTINGS;
use crate::ui::theme::{Theme, type_};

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
        content = content.child(identity_editor(s, t, installation));
    } else {
        content = content.child(
            text("No installation identity is available for this target.")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap_anywhere(),
        );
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

fn identity_editor(s: &AppState, t: &Theme, installation: &Installation) -> El {
    let disabled = s.inspector.saving || s.inspector.validating;
    let app_id_empty = s.inspector.draft.app_id.text.trim().is_empty();
    let mut form = col()
        .key("inspector-identity")
        .w_full()
        .gap(8.0)
        .pt(6.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle)
        .child(text("Identity").font(type_::LABEL).color(t.fg_muted))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    labeled_input(
                        "inspector-app-id",
                        "Local App ID",
                        &s.inspector.draft.app_id,
                        t,
                        disabled,
                        |s: &mut AppState| {
                            s.inspector.identity_notice = None;
                            s.inspector.identity_error = None;
                            &mut s.inspector.draft.app_id
                        },
                    )
                    .grow(1.0)
                    .min_w(0.0),
                )
                .child(
                    labeled_input(
                        "inspector-sgdb-id",
                        "SGDB game ID",
                        &s.inspector.draft.sgdb_id,
                        t,
                        disabled,
                        |s: &mut AppState| {
                            s.inspector.identity_notice = None;
                            s.inspector.identity_error = None;
                            &mut s.inspector.draft.sgdb_id
                        },
                    )
                    .grow(1.0)
                    .min_w(0.0),
                ),
        )
        .child(labeled_input(
            "inspector-sgdb-name",
            "SGDB name",
            &s.inspector.draft.sgdb_name,
            t,
            disabled,
            |s: &mut AppState| {
                s.inspector.identity_notice = None;
                s.inspector.identity_error = None;
                &mut s.inspector.draft.sgdb_name
            },
        ))
        .child(
            text("Saved with Save changes. Not written to Steam.")
                .font(type_::METADATA)
                .color(t.fg_faint)
                .wrap_anywhere(),
        );

    let mut validate = button_with_label(
        "inspector-validate-pics",
        "Validate with PICS",
        Variant::Secondary,
        t,
    )
    .on_press(|s: &mut AppState| s.validate_inspector_identity());
    if disabled || app_id_empty {
        validate = validate.disabled(true).opacity(0.6);
    }
    form = form.child(validate);

    if let Some(message) = &s.inspector.identity_notice {
        form = form.child(
            text(message.clone())
                .key("inspector-identity-notice")
                .role("status")
                .font(type_::METADATA)
                .color(t.success)
                .wrap_anywhere(),
        );
    }
    if let Some(error) = &s.inspector.identity_error {
        form = form.child(
            text(error.clone())
                .key("inspector-identity-error")
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }

    let identity = &installation.identity;
    form = form.child(
        text(format!(
            "Identity source: {}",
            identity
                .app_id_source
                .as_deref()
                .unwrap_or("unknown source")
        ))
        .font(type_::METADATA)
        .color(t.fg_muted)
        .wrap_anywhere(),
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
    candidate.kind.label()
}

fn confidence_label(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::High => "High",
        Confidence::Medium => "Medium",
        Confidence::Low => "Low",
        Confidence::Unknown => "Unknown",
    }
}
