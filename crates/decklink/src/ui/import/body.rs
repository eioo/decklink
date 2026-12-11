use rune::{Color, El, SurfaceFit, col, el, icon, row, text};

use crate::app::AppState;
use crate::app::import_ui::{ImportMode, ImportOutcome, ImportUi};
use crate::discovery::candidate::{CandidateStatus, ScanCandidate};
use crate::discovery::executable::ExecutableKind;
use crate::steam::identity::{executable_key, title_key};
use crate::steam::offline_import::SkipReason;
use crate::ui::components::status_dot;
use crate::ui::cover_tone;
use crate::ui::icons::IMAGE;
use crate::ui::theme::{RADIUS, Theme, type_};

pub(super) fn status_block(import: &ImportUi, t: &Theme) -> El {
    let (color, label, copy) = if import.running {
        (
            t.accent,
            "Writing to Steam",
            "Keep DeckLink open until the shortcut is verified.".to_owned(),
        )
    } else if let Some(outcome) = &import.outcome {
        (
            if outcome.warnings.is_empty() {
                t.success
            } else {
                t.warning
            },
            if outcome.warnings.is_empty() {
                "Import complete"
            } else {
                "Import completed with warnings"
            },
            if outcome.updated {
                "The existing Steam shortcut was updated.".to_owned()
            } else {
                "The shortcut was added to your Steam library.".to_owned()
            },
        )
    } else if let Some(error) = &import.error {
        (
            t.warning,
            if import.mode == ImportMode::Unavailable {
                "Import unavailable"
            } else {
                "Import blocked"
            },
            error.clone(),
        )
    } else if import.checking {
        (
            t.fg_faint,
            "Checking Steam",
            "Checking the live client, duplicate shortcuts and offline fallback.".to_owned(),
        )
    } else {
        match import.mode {
            ImportMode::Live => (
                t.success,
                "Live Steam",
                format!(
                    "Writing through {} · Steam verifies the result.",
                    import
                        .status
                        .as_ref()
                        .and_then(|status| status.target_title.clone())
                        .unwrap_or_else(|| "the running client".to_owned())
                ),
            ),
            ImportMode::Offline => (
                t.success,
                if import.updates_existing() {
                    "Offline update"
                } else {
                    "Offline import"
                },
                "Steam is closed · shortcuts are backed up and verified.".to_owned(),
            ),
            ImportMode::Unavailable => (
                t.warning,
                "Import unavailable",
                import
                    .error
                    .clone()
                    .or_else(|| import.status.as_ref().map(|status| status.message.clone()))
                    .unwrap_or_else(|| "Steam cannot import this game right now.".to_owned()),
            ),
            ImportMode::Checking => (
                t.fg_faint,
                "Checking Steam",
                "DeckLink is checking the available import mode.".to_owned(),
            ),
        }
    };
    row()
        .key("import-status")
        .w_full()
        .gap(8.0)
        .items_start()
        .padding(12.0)
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line_subtle)
        .child(row().pt(4.0).child(status_dot(color)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(label).font(type_::COMPACT).color(t.fg))
                .child(
                    text(copy)
                        .font(type_::METADATA)
                        .color(t.fg_muted)
                        .wrap_anywhere(),
                ),
        )
}

pub(super) fn review_row(
    s: &AppState,
    t: &Theme,
    import: &ImportUi,
    candidate: &ScanCandidate,
) -> El {
    let tone = cover_tone(&candidate.title, t);
    let mut cover = el()
        .size(40.0, 60.0)
        .radius(RADIUS)
        .clip_rounded(RADIUS)
        .border(1.0, t.line)
        .fill(tone);
    if let Some(image) = s.artwork_for(&candidate.id) {
        cover = cover.child(
            el().w_full()
                .h_full()
                .pixels_fit(image.pixels(), SurfaceFit::Fill),
        );
    } else {
        cover = cover.child(icon(&IMAGE, 16.0).color(t.fg_faint));
        cover = cover.center();
    }
    let (state_color, state) = review_state(import, candidate, t);
    row()
        .key("import-review-row")
        .w_full()
        .gap(12.0)
        .items_start()
        .padding(12.0)
        .radius(RADIUS)
        .fill(t.surface)
        .border(1.0, t.line)
        .child(cover)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text(candidate.title.clone())
                        .font(type_::COMPACT)
                        .color(t.fg)
                        .max_lines(1),
                )
                .child(
                    text(format!(
                        "{} · {}",
                        platform_label(candidate.kind),
                        if candidate.manual {
                            "Manual selection"
                        } else {
                            "Discovered game"
                        }
                    ))
                    .font(type_::METADATA)
                    .color(t.fg_faint)
                    .max_lines(1),
                )
                .child(
                    text(candidate.executable.clone())
                        .font(type_::MONO)
                        .color(t.fg_muted)
                        .max_lines(2)
                        .wrap_anywhere(),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(status_dot(state_color))
                .child(text(state).font(type_::METADATA).color(state_color)),
        )
}

fn review_state(import: &ImportUi, candidate: &ScanCandidate, t: &Theme) -> (Color, String) {
    if let Some(outcome) = &import.outcome {
        let label = if outcome.updated {
            "Updated in Steam"
        } else {
            "Added to Steam"
        };
        return (
            if outcome.warnings.is_empty() && outcome.verified {
                t.success
            } else {
                t.warning
            },
            if outcome.warnings.is_empty() && outcome.verified {
                label.to_owned()
            } else {
                format!("{label} with warnings")
            },
        );
    }
    if import.running {
        return (t.accent, "Importing…".to_owned());
    }
    if import.checking {
        return (t.fg_faint, "Checking…".to_owned());
    }
    if candidate.status == CandidateStatus::Unavailable {
        return (t.danger, "Unavailable".to_owned());
    }
    if let Some(conflict) = &import.name_conflict {
        return (
            t.warning,
            format!("Name already used by {}", conflict.app_name),
        );
    }
    if import.duplicate.is_some() {
        return (t.success, "Ready to update".to_owned());
    }
    if let Some(plan) = &import.plan {
        if plan
            .updates
            .iter()
            .any(|update| update.candidate_id == candidate.id)
        {
            return (t.success, "Ready to update".to_owned());
        }
        if plan
            .shortcuts
            .iter()
            .any(|shortcut| shortcut.candidate_id == candidate.id)
        {
            return (t.success, "Ready to import".to_owned());
        }
        if let Some(skipped) = plan.skipped.iter().find(|skipped| {
            executable_key(&skipped.executable) == executable_key(&candidate.executable)
                || title_key(&skipped.name) == title_key(&candidate.title)
        }) {
            return (
                skip_color(skipped.reason, t),
                skip_label(skipped.reason).to_owned(),
            );
        }
    }
    if import.mode == ImportMode::Unavailable {
        return (t.warning, "Not ready".to_owned());
    }
    (t.fg_faint, "Reviewing…".to_owned())
}

pub(super) fn details_block(t: &Theme, import: &ImportUi, candidate: &ScanCandidate) -> El {
    let mut details = col().w_full().gap(8.0);
    if let Some(duplicate) = &import.duplicate {
        details = details.child(
            tip(
                t,
                format!(
                    "Existing shortcut: {} · App ID {}. DeckLink updates its fields and keeps unknown Steam fields and artwork.",
                    duplicate.app_name, duplicate.app_id
                ),
            ),
        );
    }
    if let Some(conflict) = &import.name_conflict {
        details = details.child(
            warning(
                t,
                format!(
                    "Steam already has a different shortcut named {}. Rename this game in DeckLink or Steam before importing.",
                    conflict.app_name
                ),
            ),
        );
    }
    if let Some(plan) = &import.plan {
        if let Some(update) = plan
            .updates
            .iter()
            .find(|update| update.candidate_id == candidate.id)
        {
            details = details.child(tip(
                t,
                format!(
                    "Existing shortcut: {} · App ID {}. Only the editable fields and saved artwork are updated.",
                    update.expected_name, update.app_id
                ),
            ));
        }
        for skipped in &plan.skipped {
            details = details.child(warning(
                t,
                format!("{}: {}", skipped.name, skip_explanation(skipped.reason)),
            ));
        }
        if !plan.target_path.is_empty() {
            details = details.child(
                text(format!("Steam file: {}", plan.target_path))
                    .font(type_::METADATA)
                    .color(t.fg_faint)
                    .wrap_anywhere(),
            );
        }
    }
    if let Some(error) = &import.error {
        details = details.child(
            text(error.clone())
                .role("alert")
                .font(type_::METADATA)
                .color(t.danger)
                .wrap_anywhere(),
        );
    }
    if let Some(outcome) = &import.outcome {
        details = details.child(outcome_block(t, outcome));
    }
    let warnings = warnings(import);
    if !warnings.is_empty() {
        details = details.child(
            col()
                .w_full()
                .gap(3.0)
                .child(text("Warnings").font(type_::LABEL).color(t.fg_muted))
                .children(warnings.into_iter().map(|warning| {
                    text(warning)
                        .font(type_::METADATA)
                        .color(t.warning)
                        .wrap_anywhere()
                })),
        );
    }
    details = details.child(
        text("DeckLink never writes Steam files while Steam is running, and never force-kills Steam.")
            .font(type_::METADATA)
            .color(t.fg_faint)
            .wrap(),
    );
    details
}

fn outcome_block(t: &Theme, outcome: &ImportOutcome) -> El {
    let mut lines = col().w_full().gap(2.0).child(
        text(if outcome.updated {
            "Existing shortcut updated."
        } else {
            "Shortcut added."
        })
        .font(type_::COMPACT)
        .color(if outcome.verified {
            t.success
        } else {
            t.warning
        }),
    );
    if outcome.app_id != 0 {
        lines = lines.child(
            text(format!("App ID {}", outcome.app_id))
                .font(type_::MONO)
                .color(t.fg_muted),
        );
    }
    if !outcome.verified {
        lines = lines.child(
            text("Steam did not confirm the written shortcut.")
                .font(type_::METADATA)
                .color(t.warning)
                .wrap(),
        );
    }
    lines
        .padding(12.0)
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line_subtle)
}

fn warnings(import: &ImportUi) -> Vec<String> {
    let mut values = import.plan_warnings.clone();
    if let Some(outcome) = &import.outcome {
        for warning in &outcome.warnings {
            if !values.contains(warning) {
                values.push(warning.clone());
            }
        }
    }
    values
}

fn tip(t: &Theme, copy: String) -> El {
    text(copy)
        .font(type_::METADATA)
        .color(t.fg_muted)
        .wrap_anywhere()
        .padding(10.0)
        .radius(RADIUS)
        .fill(t.sunken)
        .border(1.0, t.line_subtle)
}

fn warning(t: &Theme, copy: String) -> El {
    text(copy)
        .font(type_::METADATA)
        .color(t.warning)
        .wrap_anywhere()
        .padding(10.0)
        .radius(RADIUS)
        .fill(t.warning.alpha(0.08))
        .border(1.0, t.warning.alpha(0.35))
}

fn platform_label(kind: ExecutableKind) -> &'static str {
    match kind {
        ExecutableKind::WindowsPe => "Windows",
        ExecutableKind::LinuxElf => "Linux",
        ExecutableKind::AppImage => "AppImage",
        ExecutableKind::Script => "Script",
    }
}

fn skip_color(reason: SkipReason, t: &Theme) -> Color {
    match reason {
        SkipReason::AlreadyInSteam => t.success,
        SkipReason::NameConflict | SkipReason::AppIdCollision | SkipReason::DuplicateInPlan => {
            t.warning
        }
    }
}

fn skip_label(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::AlreadyInSteam => "Already in Steam",
        SkipReason::NameConflict => "Name already in Steam",
        SkipReason::AppIdCollision => "Shortcut conflict",
        SkipReason::DuplicateInPlan => "Duplicate in plan",
    }
}

fn skip_explanation(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::AlreadyInSteam => {
            "an existing shortcut with the same executable is queued for update"
        }
        SkipReason::NameConflict => "another Steam shortcut already uses this name",
        SkipReason::AppIdCollision => "Steam assigned a conflicting App ID",
        SkipReason::DuplicateInPlan => "another item in this import uses the same target",
    }
}
