use rune::{Color, Cursor, El, col, icon, row, text};

use crate::app::AppState;
use crate::discovery::candidate::ScanCandidate;
use crate::discovery::duplicates::{ShortcutMatch, ShortcutMatchKind};
use crate::discovery::model::{Confidence, Installation};
use crate::ui::components::{Variant, button, status_dot};
use crate::ui::icons::{CHEVRON_DOWN, CHEVRON_RIGHT, SHIELD};
use crate::ui::theme::{Theme, type_};

pub(super) fn view(s: &AppState, t: &Theme) -> El {
    let Some(library) = &s.library else {
        return col();
    };
    let scan_folders = s.roots.as_ref().map_or(0, Vec::len);
    let matches = library.shortcut_matches.len();
    let scanned = library
        .scanned_at
        .as_deref()
        .map(|scan| format!("scanned {scan}"))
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
    let heading = row()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    row()
                        .gap(8.0)
                        .items_start()
                        .child(
                            text(installation.title.clone())
                                .font(type_::SECTION)
                                .color(t.fg)
                                .max_lines(1),
                        )
                        .child(if installation.provisional {
                            text("Provisional").font(type_::METADATA).color(t.warning)
                        } else {
                            text("Confirmed").font(type_::METADATA).color(t.success)
                        }),
                )
                .child(
                    text(installation.root.clone())
                        .font(type_::MONO)
                        .color(t.fg_faint)
                        .wrap_anywhere(),
                )
                .child(row().gap(12.0).flex_wrap().children([
                    confidence(t, "Root", installation.root_confidence),
                    confidence(t, "Identity", installation.identity_confidence),
                    confidence(t, "Launch", installation.launch_confidence),
                ])),
        )
        .child(identity_summary(t, installation));

    let mut body = col()
        .w_full()
        .gap(2.0)
        .py(12.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.line_subtle)
        .child(heading);
    if targets.is_empty() {
        body = body.child(
            text("No launch targets remain for this installation.")
                .font(type_::METADATA)
                .color(t.fg_muted),
        );
    } else {
        body = body.child(
            col()
                .w_full()
                .gap(2.0)
                .children(targets.iter().map(|target| {
                    target_row(
                        t,
                        installation,
                        target,
                        matches
                            .iter()
                            .find(|shortcut| shortcut.candidate_id == target.id),
                    )
                })),
        );
    }
    body.child(evidence(s, t, installation, &targets))
}

fn identity_summary(t: &Theme, installation: &Installation) -> El {
    let identity = &installation.identity;
    let app_id = identity
        .app_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| "None".to_owned());
    let source = identity
        .app_id_source
        .as_deref()
        .unwrap_or("unknown source");
    let sgdb = match (&identity.sgdb_game_id, &identity.sgdb_name) {
        (Some(id), Some(name)) => format!("{id} · {name}"),
        (Some(id), None) => id.to_string(),
        _ => "None".to_owned(),
    };
    let pics = if identity.pics_validated {
        match &identity.pics_name {
            Some(name) => format!("PICS validated · {name}"),
            None => "PICS validated".to_owned(),
        }
    } else {
        "PICS not validated".to_owned()
    };
    col()
        .w(260.0)
        .min_w(180.0)
        .gap(2.0)
        .child(line(t, "App ID", &format!("{app_id} · {source}")))
        .child(line(t, "SteamGridDB", &sgdb))
        .child(line(
            t,
            "Launch options",
            &format!("{} from PICS", identity.pics_launch_options.len()),
        ))
        .child(
            text(pics)
                .font(type_::METADATA)
                .color(if identity.pics_validated {
                    t.success
                } else {
                    t.fg_faint
                }),
        )
}

fn target_row(
    t: &Theme,
    installation: &Installation,
    target: &ScanCandidate,
    shortcut: Option<&ShortcutMatch>,
) -> El {
    let recommended = installation.recommended_target.as_deref() == Some(target.id.as_str());
    let mut badges = row().gap(8.0).flex_wrap();
    if recommended {
        badges = badges.child(text("Preferred").font(type_::METADATA).color(t.accent));
    }
    if target.recommended && !recommended {
        badges = badges.child(text("Recommended").font(type_::METADATA).color(t.success));
    }
    if target.auxiliary {
        badges = badges.child(text("Auxiliary").font(type_::METADATA).color(t.fg_faint));
    }
    if target.ignored {
        badges = badges.child(text("Ignored").font(type_::METADATA).color(t.danger));
    }
    if let Some(shortcut) = shortcut {
        let (color, label) = match shortcut.kind {
            ShortcutMatchKind::Executable => (t.success, "Existing shortcut"),
            ShortcutMatchKind::Name => (t.warning, "Name conflict"),
        };
        badges = badges
            .child(status_dot(color))
            .child(text(label).font(type_::METADATA).color(color));
    }

    col()
        .key(format!("report-target-{}", target.id))
        .w_full()
        .gap(2.0)
        .py(6.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_start()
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
                        .child(row().gap(12.0).flex_wrap().children([
                            confidence(t, "Selection", target.selection_confidence),
                            confidence(t, "Launch", target.launch_confidence),
                        ])),
                )
                .child(
                    text(target.role.label())
                        .font(type_::METADATA)
                        .color(t.fg_muted),
                ),
        )
        .child(if let Some(shortcut) = shortcut {
            text(format!(
                "{} · App ID {}",
                shortcut.app_name, shortcut.app_id
            ))
            .font(type_::METADATA)
            .color(t.fg_muted)
            .wrap_anywhere()
        } else {
            text("No existing shortcut")
                .font(type_::METADATA)
                .color(t.fg_faint)
        })
}

fn evidence(
    s: &AppState,
    t: &Theme,
    installation: &Installation,
    targets: &[&ScanCandidate],
) -> El {
    let open = s.report_evidence.contains(&installation.id);
    let header = row()
        .key(format!("report-evidence-{}", installation.id))
        .role("button")
        .label("Evidence and debug report")
        .min_h(40.0)
        .w_full()
        .gap(8.0)
        .center_y()
        .radius(crate::ui::theme::RADIUS)
        .focusable(true)
        .press_on_return()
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
        let debug = serde_json::json!({
            "installation": installation,
            "targets": targets,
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

fn line(t: &Theme, label: &str, value: &str) -> El {
    row()
        .w_full()
        .gap(6.0)
        .items_start()
        .child(
            text(label.to_owned())
                .font(type_::METADATA)
                .color(t.fg_faint),
        )
        .child(
            text(value.to_owned())
                .font(type_::METADATA)
                .color(t.fg_muted)
                .wrap_anywhere(),
        )
}

fn confidence(t: &Theme, label: &str, value: Confidence) -> El {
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
