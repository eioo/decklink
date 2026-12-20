//! Controller presence and controller-to-keyboard actions.
//!
//! The gilrs worker owns the platform device handle and translates gamepad
//! input into [`GamepadAction`]s. Actions stay in app code so synthetic keys
//! travel through the same focus, dialog and selection paths as the keyboard.

use rune::{Key, KeyEvent, Mods, Tx};

use crate::app::{AppState, Screen};

/// Text fields keep Left/Right for the caret, but the controller must be able
/// to leave them with Up/Down. Rune does not expose a generic "focused field"
/// flag, so these are the authored text-input keys.
const TEXT_ENTRY_KEYS: &[&str] = &[
    "library-search",
    "artwork-picker-query",
    "steam-match-query",
    "settings-artwork-key",
    "inspector-name",
    "inspector-executable",
    "inspector-working-directory",
    "inspector-launch-options",
];

/// Whether a controller is available and what the platform called it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GamepadState {
    pub connected: bool,
    pub name: Option<String>,
}

impl GamepadState {
    pub fn set(&mut self, connected: bool, name: Option<String>) {
        self.connected = connected;
        self.name = if connected { name } else { None };
    }
}

/// A controller input after mapping and repeat handling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamepadAction {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Selection,
    FilterPrev,
    FilterNext,
    FocusRail,
}

impl AppState {
    pub fn apply_gamepad_action(&mut self, action: GamepadAction, tx: &mut Tx) {
        match action {
            GamepadAction::Up => send_vertical_move(tx, -1),
            GamepadAction::Down => send_vertical_move(tx, 1),
            GamepadAction::Left => send_horizontal_move(tx, -1),
            GamepadAction::Right => {
                if on_rail(tx) {
                    leave_rail(tx);
                } else {
                    send_horizontal_move(tx, 1);
                }
            }
            GamepadAction::Confirm => {
                if tx.focused().is_none() {
                    tx.send_key(KeyEvent::from(Key::Down));
                }
                tx.send_key(KeyEvent::from(Key::Enter));
            }
            GamepadAction::Back => {
                if on_rail(tx) {
                    leave_rail(tx);
                } else {
                    self.handle_escape(tx);
                }
            }
            GamepadAction::Selection => {
                if self.screen == Screen::Library
                    && self.top_overlay().is_none()
                    && self.menu.request.is_none()
                {
                    let selectable = self.library.as_ref().is_some_and(|library| {
                        library.candidates.iter().any(|candidate| {
                            candidate.status
                                == crate::discovery::candidate::CandidateStatus::Discovered
                        })
                    });
                    if self.selection_mode || selectable {
                        self.toggle_selection_mode(tx);
                    }
                }
            }
            GamepadAction::FilterPrev => self.cycle_filter_from_controller(-1),
            GamepadAction::FilterNext => self.cycle_filter_from_controller(1),
            GamepadAction::FocusRail => {
                if self.top_overlay().is_none() && self.menu.request.is_none() {
                    let key = if self.screen == Screen::Settings {
                        "nav-settings"
                    } else {
                        "nav-library"
                    };
                    tx.focus(key, true);
                }
            }
        }
    }

    /// L1/R1 cycle the shelf filters; they do nothing where the list is hidden
    /// or another surface already owns the D-pad.
    fn cycle_filter_from_controller(&mut self, steps: i8) {
        if self.screen == Screen::Library
            && self.top_overlay().is_none()
            && self.menu.request.is_none()
        {
            self.cycle_filter(steps);
        }
    }
}

/// Whether keyboard focus sits on one of the sidebar screen buttons.
fn on_rail(tx: &Tx) -> bool {
    tx.focused().is_some_and(|key| key.starts_with("nav-"))
}

/// Returns from the sidebar to the active pane, as a Deck user expects from
/// Right or B: focus drops, and the pane's cold entry lands on its first
/// control (the first card in the Library).
fn leave_rail(tx: &mut Tx) {
    tx.blur();
    tx.send_key(KeyEvent::from(Key::Down));
}

fn send_vertical_move(tx: &mut Tx, direction: i8) {
    if on_text_entry(tx) {
        send_tab(tx, direction < 0);
    } else if direction < 0 {
        tx.send_key(KeyEvent::from(Key::Up));
    } else {
        tx.send_key(KeyEvent::from(Key::Down));
    }
}

/// Text fields keep Left/Right for the caret on the keyboard, but the
/// controller uses every D-pad direction to leave them through Tab.
fn send_horizontal_move(tx: &mut Tx, direction: i8) {
    if on_text_entry(tx) {
        send_tab(tx, direction < 0);
    } else if direction < 0 {
        tx.send_key(KeyEvent::from(Key::Left));
    } else {
        tx.send_key(KeyEvent::from(Key::Right));
    }
}

fn on_text_entry(tx: &Tx) -> bool {
    tx.focused()
        .is_some_and(|key| TEXT_ENTRY_KEYS.contains(&key))
}

fn send_tab(tx: &mut Tx, shift: bool) {
    tx.send_key(KeyEvent {
        key: Key::Tab,
        mods: Mods {
            shift,
            ..Mods::default()
        },
    });
}
