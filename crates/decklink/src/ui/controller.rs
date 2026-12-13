//! Controller hint band shown only while a gamepad is connected.

use rune::{El, row, text};

use crate::app::{AppState, Screen};
use crate::ui::icons::GAMEPAD;
use crate::ui::theme::{RADIUS, STATUS_RAIL, Theme, type_};

struct Hint {
    keys: &'static [&'static str],
    action: &'static str,
}

pub fn footer(s: &AppState, t: &Theme) -> Option<El> {
    if !s.gamepad.connected {
        return None;
    }

    let mut hints: Vec<Hint> = vec![Hint {
        keys: &["D-pad"],
        action: "Navigate",
    }];
    if s.top_overlay().is_some() || s.menu.request.is_some() {
        hints.push(Hint {
            keys: &["A"],
            action: "Select",
        });
        let can_close = s
            .top_overlay()
            .is_none_or(|overlay| s.can_close_overlay(overlay));
        if can_close {
            hints.push(Hint {
                keys: &["B"],
                action: "Back",
            });
        }
    } else if s.screen == Screen::Settings {
        hints.push(Hint {
            keys: &["A"],
            action: "Select",
        });
        hints.push(Hint {
            keys: &["Start"],
            action: "Sidebar",
        });
    } else if s.selection_mode {
        hints.push(Hint {
            keys: &["A"],
            action: "Toggle",
        });
        hints.push(Hint {
            keys: &["B"],
            action: "Exit",
        });
        hints.push(Hint {
            keys: &["L1", "R1"],
            action: "Filter",
        });
        hints.push(Hint {
            keys: &["Start"],
            action: "Sidebar",
        });
    } else {
        hints.push(Hint {
            keys: &["A"],
            action: "Select",
        });
        let selectable = s.library.as_ref().is_some_and(|library| {
            library.candidates.iter().any(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
        });
        if selectable {
            hints.push(Hint {
                keys: &["X"],
                action: "Select games",
            });
        }
        hints.push(Hint {
            keys: &["L1", "R1"],
            action: "Filter",
        });
        hints.push(Hint {
            keys: &["Start"],
            action: "Sidebar",
        });
    }

    Some(
        row()
            .key("controller-footer")
            .role("group")
            .label("Controller controls")
            .w_full()
            .h(STATUS_RAIL)
            .px(24.0)
            .gap(20.0)
            .center_y()
            .fill(t.sunken)
            .border_sides([1.0, 0.0, 0.0, 0.0], t.line)
            .child(rune::icon(&GAMEPAD, 16.0).color(t.fg_faint))
            .children(hints.into_iter().map(|hint| {
                row()
                    .gap(6.0)
                    .center_y()
                    .children(hint.keys.iter().map(|key| key_cap(key, t)))
                    .child(
                        text(hint.action)
                            .font(type_::METADATA)
                            .color(t.fg_muted)
                            .max_lines(1),
                    )
            })),
    )
}

fn key_cap(label: &str, t: &Theme) -> El {
    text(label)
        .font(type_::LABEL)
        .color(t.fg)
        .h(20.0)
        .min_w(20.0)
        .px(6.0)
        .center()
        .radius(RADIUS)
        .fill(t.raised)
        .border(1.0, t.line_hover)
}
