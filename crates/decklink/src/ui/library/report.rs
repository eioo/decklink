use rune::{Color, Cursor, El, col, icon, row, text};

use crate::app::AppState;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::duplicates::ShortcutMatch;
use crate::discovery::model::{Confidence, Installation};
use crate::ui::components::{Variant, button, status_dot};
use crate::ui::icons::{CHEVRON_DOWN, CHEVRON_RIGHT, SHIELD};
use crate::ui::relative_time;
use crate::ui::theme::{Theme, type_};

mod decision;

pub(super) fn view(s: &AppState, t: &Theme) -> El {
    let Some(library) = &s.library else {
        return col();
    };
    let scan_folders = s.roots.value().map_or(0, Vec::len);
    let matches = library.shortcut_matches.len();
    let scanned = library
        .scanned_at
        .as_deref()
        .map(|scan| format!("scanned {}", relative_time::describe_or_raw(scan)))
        .unwrap_or_else(|| "not scanned yet".to_owned());

    let header = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text("Discovery report").font(type_::SECTION).color(t.fg))
                .child(
                    text(format!(
                        "{} {} · review targets, identity and evidence{}",
                        library.installations.len(),
                        if library.installations.len() == 1 {
                            "installation"
                        } else {
                            "installations"
                        },
                        if matches == 0 {
                            String::new()
                        } else {
                            format!(
                                " · {matches} shortcut {}",
                                if matches == 1 { "match" } else { "matches" }
                            )
                        }
                    ))
                    .font(type_::METADATA)
                    .color(t.fg_muted),
                )
                .child(
                    text(format!(
                        "{scan_folders} scan {} · {scanned}",
                        if scan_folders == 1 {
                            "folder"
                        } else {
                            "folders"
                        }
                    ))
                    .font(type_::METADATA)
                    .color(t.fg_faint),
                ),
        )
        .child(
            button("report-close", "Close report", Variant::Ghost, t)
                .on_press(|s: &mut AppState, tx: &mut rune::Tx| s.close_report(tx)),
        );
    let mut section = col()
        .key("library-report-section")
        .w_full()
        .gap(10.0)
        .pb(16.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], t.line)
        .child(header);

    if library.installations.is_empty() {
        section = section.child(
            text("No installations yet. Run a scan to populate the report.")
                .font(type_::BODY)
                .color(t.fg_muted),
        );
    } else {
        section = section.children(library.installations.iter().map(|installation| {
            installation_row(
                s,
                t,
                installation,
                &library.candidates,
                &library.shortcut_matches,
            )
        }));
    }
    section
}

fn installation_row(
    s: &AppState,
    t: &Theme,
    installation: &Installation,
    candidates: &[ScanCandidate],
    matches: &[ShortcutMatch],
) -> El {
    let targets: Vec<&ScanCandidate> = candidates
        .iter()
        .filter(|candidate| candidate.installation_id == installation.id)
        .collect();
    let duplicate_count = targets
        .iter()
        .filter(|target| {
            matches
                .iter()
                .any(|shortcut| shortcut.candidate_id == target.id)
        })
        .count();
    let busy = s.report.saving.is_some() || s.report.validating.is_some();
    let mut meta = row()
        .gap(12.0)
        .flex_wrap()
        .child(
            text(installation.engine.label())
                .font(type_::METADATA)
                .color(t.fg_muted),
        )
        .children([
            confidence(t, "Root", installation.root_confidence),
            confidence(t, "Identity", installation.identity_confidence),
            confidence(t, "Launch", installation.launch_confidence),
        ])
        .child(if installation.provisional {
            text("Provisional").font(type_::METADATA).color(t.warning)
        } else {
            text("Confirmed").font(type_::METADATA).color(t.success)
        });
    if duplicate_count > 0 {
        meta = meta.child(
            row()
                .gap(6.0)
                .center_y()
                .child(status_dot(t.success))
                .child(
                    text(format!(
                        "{duplicate_count} existing {}",
                        if duplicate_count == 1 {
                            "shortcut"
                        } else {
                            "shortcuts"
                        }
                    ))
                    .font(type_::METADATA)
                    .color(t.fg_muted),
                ),
        );
    }

    let mut body = col()
        .w_full()
        .gap(2.0)
        .py(12.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle)
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(
                    text(installation.title.clone())
                        .font(type_::SECTION)
                        .color(t.fg)
                        .max_lines(1),
                )
                .child(
                    text(installation.root.clone())
                        .font(type_::MONO)
                        .color(t.fg_faint)
                        .wrap_anywhere(),
                )
                .child(meta),
        );

    if targets.is_empty() {
        body = body.child(
            text("No launch targets remain for this installation.")
                .font(type_::METADATA)
                .color(t.fg_muted),
        );
    } else {
        let target_rows = targets.iter().map(|target| {
            decision::target_row(
                s,
                t,
                installation,
                target,
                matches
                    .iter()
                    .find(|shortcut| shortcut.candidate_id == target.id),
                busy,
            )
        });
        body = body.child(
            row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(col().grow(1.0).min_w(0.0).gap(2.0).children(target_rows))
                .child(decision::form(s, t, installation, busy)),
        );
    }
    body.child(evidence(s, t, installation, &targets, matches))
}

fn evidence(
    s: &AppState,
    t: &Theme,
    installation: &Installation,
    targets: &[&ScanCandidate],
    matches: &[ShortcutMatch],
) -> El {
    let open = s.report.evidence.contains(&installation.id);
    let header = row()
        .key(format!("report-evidence-{}", installation.id))
        .role("button")
        .label("Evidence and debug report")
        .min_h(40.0)
        .w_full()
        .px(4.0)
        .gap(8.0)
        .center_y()
        .radius(crate::ui::theme::RADIUS)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, t.focus)
        .cursor(Cursor::Pointer)
        .hover_fill(t.raised)
        .on_press({
            let id = installation.id.clone();
            move |s: &mut AppState| s.toggle_report_evidence(&id)
        })
        .child(icon(&SHIELD, 16.0).color(t.fg_faint))
        .child(
            text("Evidence and debug report")
                .font(type_::COMPACT)
                .color(t.fg_muted)
                .grow(1.0),
        )
        .child(icon(if open { &CHEVRON_DOWN } else { &CHEVRON_RIGHT }, 16.0).color(t.fg_faint));
    let mut section = col()
        .w_full()
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle)
        .child(header);
    if open {
        let mut content = col().w_full().gap(6.0).pt(2.0).pb(8.0);
        if installation.evidence.is_empty() {
            content = content.child(
                text("No installation evidence recorded.")
                    .font(type_::METADATA)
                    .color(t.fg_faint),
            );
        } else {
            content = content.children(installation.evidence.iter().map(|evidence| {
                text(evidence.clone())
                    .font(type_::METADATA)
                    .color(t.fg_muted)
                    .wrap_anywhere()
            }));
        }
        for target in targets {
            if target.evidence.is_empty() {
                continue;
            }
            content = content.child(
                text(target.title.clone())
                    .font(type_::LABEL)
                    .color(t.fg_muted),
            );
            content = content.children(target.evidence.iter().map(|evidence| {
                text(format!("{} · {}", evidence.kind, evidence.detail))
                    .font(type_::METADATA)
                    .color(t.fg_faint)
                    .wrap_anywhere()
            }));
        }
        let shortcut_matches: Vec<&ShortcutMatch> = targets
            .iter()
            .filter_map(|target| {
                matches
                    .iter()
                    .find(|shortcut| shortcut.candidate_id == target.id)
            })
            .collect();
        let debug = serde_json::json!({
            "installation": installation,
            "targets": targets,
            "shortcutMatches": shortcut_matches,
        });
        content = content.child(
            text(
                serde_json::to_string_pretty(&debug)
                    .unwrap_or_else(|_| "The debug report could not be rendered.".to_owned()),
            )
            .font(type_::MONO)
            .color(t.fg_faint)
            .wrap_anywhere(),
        );
        section = section.child(content);
    }
    section
}

pub(super) fn confidence(t: &Theme, label: &str, value: Confidence) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(status_dot(confidence_color(t, value)))
        .child(
            text(format!("{label}: {}", confidence_label(value)))
                .font(type_::METADATA)
                .color(t.fg_muted),
        )
}

fn confidence_color(t: &Theme, value: Confidence) -> Color {
    match value {
        Confidence::High => t.success,
        Confidence::Medium => t.warning,
        Confidence::Low => t.danger,
        Confidence::Unknown => t.fg_faint,
    }
}

fn confidence_label(value: Confidence) -> &'static str {
    match value {
        Confidence::High => "High",
        Confidence::Medium => "Medium",
        Confidence::Low => "Low",
        Confidence::Unknown => "Unknown",
    }
}
