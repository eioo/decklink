//! Detection detail rows and evidence.

use rune::{El, col, row, text};

use super::disclosure;
use crate::app::AppState;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::model::Confidence;
use crate::ui::components::{Variant, button};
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
