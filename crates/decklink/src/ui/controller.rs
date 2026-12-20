//! Controller hint band shown only while a gamepad is detected.

use std::sync::OnceLock;

use rune::{El, Pixels, SurfaceFit, el, row, text};

use crate::app::{AppState, Screen};
use crate::ui::theme::{STATUS_RAIL, Theme, type_};

struct Hint {
    buttons: &'static [ControllerButton],
    action: &'static str,
}

#[derive(Clone, Copy)]
enum ControllerButton {
    Dpad,
    A,
    B,
    X,
    L1,
    R1,
    Menu,
}

struct ControllerIcons {
    dpad: Pixels,
    a: Pixels,
    b: Pixels,
    x: Pixels,
    l1: Pixels,
    r1: Pixels,
    menu: Pixels,
}

impl ControllerIcons {
    fn get(&self, button: ControllerButton) -> &Pixels {
        match button {
            ControllerButton::Dpad => &self.dpad,
            ControllerButton::A => &self.a,
            ControllerButton::B => &self.b,
            ControllerButton::X => &self.x,
            ControllerButton::L1 => &self.l1,
            ControllerButton::R1 => &self.r1,
            ControllerButton::Menu => &self.menu,
        }
    }
}

fn controller_icons() -> &'static ControllerIcons {
    static ICONS: OnceLock<ControllerIcons> = OnceLock::new();
    ICONS.get_or_init(|| ControllerIcons {
        dpad: decode(include_bytes!(
            "../../../../assets/button-icons/SteamDeck_Dpad.png"
        )),
        a: decode(include_bytes!(
            "../../../../assets/button-icons/SteamDeck_A.png"
        )),
        b: decode(include_bytes!(
            "../../../../assets/button-icons/SteamDeck_B.png"
        )),
        x: decode(include_bytes!(
            "../../../../assets/button-icons/SteamDeck_X.png"
        )),
        l1: decode(include_bytes!(
            "../../../../assets/button-icons/SteamDeck_L1.png"
        )),
        r1: decode(include_bytes!(
            "../../../../assets/button-icons/SteamDeck_R1.png"
        )),
        menu: decode(include_bytes!(
            "../../../../assets/button-icons/SteamDeck_Menu.png"
        )),
    })
}

fn decode(bytes: &[u8]) -> Pixels {
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .expect("embedded controller button icon is a valid PNG")
        .to_rgba8();
    let (width, height) = image.dimensions();
    Pixels::from_rgba(width, height, image.into_raw())
}

pub fn footer(s: &AppState, t: &Theme) -> Option<El> {
    if !s.gamepad.connected {
        return None;
    }

    let mut hints: Vec<Hint> = vec![Hint {
        buttons: &[ControllerButton::Dpad],
        action: "Navigate",
    }];
    if s.top_overlay().is_some() || s.menu.request.is_some() {
        hints.push(Hint {
            buttons: &[ControllerButton::A],
            action: "Select",
        });
        let can_close = s
            .top_overlay()
            .is_none_or(|overlay| s.can_close_overlay(overlay));
        if can_close {
            hints.push(Hint {
                buttons: &[ControllerButton::B],
                action: "Back",
            });
        }
    } else if s.screen == Screen::Settings {
        hints.push(Hint {
            buttons: &[ControllerButton::A],
            action: "Select",
        });
        hints.push(Hint {
            buttons: &[ControllerButton::Menu],
            action: "Sidebar",
        });
    } else if s.selection_mode {
        hints.push(Hint {
            buttons: &[ControllerButton::A],
            action: "Toggle",
        });
        hints.push(Hint {
            buttons: &[ControllerButton::B],
            action: "Exit",
        });
        hints.push(Hint {
            buttons: &[ControllerButton::L1, ControllerButton::R1],
            action: "Filter",
        });
        hints.push(Hint {
            buttons: &[ControllerButton::Menu],
            action: "Sidebar",
        });
    } else {
        hints.push(Hint {
            buttons: &[ControllerButton::A],
            action: "Select",
        });
        let selectable = s.library.as_ref().is_some_and(|library| {
            library.candidates.iter().any(|candidate| {
                candidate.status == crate::discovery::candidate::CandidateStatus::Discovered
            })
        });
        if selectable {
            hints.push(Hint {
                buttons: &[ControllerButton::X],
                action: "Select games",
            });
        }
        hints.push(Hint {
            buttons: &[ControllerButton::L1, ControllerButton::R1],
            action: "Filter",
        });
        hints.push(Hint {
            buttons: &[ControllerButton::Menu],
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
            // Centers the first 28px glyph on the navigation rail's icon axis
            // (56px rail, 44px targets): 14 + 28 / 2 = 28.
            .px(14.0)
            .gap(20.0)
            .center_y()
            .fill(t.sunken)
            .border_sides([1.0, 0.0, 0.0, 0.0], t.line)
            .children(hints.into_iter().map(|hint| {
                row()
                    .gap(6.0)
                    .center_y()
                    .children(hint.buttons.iter().map(|button| button_icon(*button)))
                    .child(
                        text(hint.action)
                            .font(type_::METADATA)
                            .color(t.fg_muted)
                            .max_lines(1),
                    )
            })),
    )
}

fn button_icon(button: ControllerButton) -> El {
    el().size(28.0, 28.0)
        .a11y_hidden()
        .pixels_fit(controller_icons().get(button), SurfaceFit::Fit)
}
