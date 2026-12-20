//! gilrs worker: controller hotplug, button mapping and stick repeat.
//!
//! A dedicated thread owns `gilrs::Gilrs` so the UI never polls the controller
//! and idle frames do not wake for input. Only recognised actions, presence
//! changes and button presses reach `AppHandle::update`.

use std::thread;
use std::time::{Duration, Instant};

use gilrs::{Axis, Button, EventType, Gilrs};
use rune::AppHandle;

use crate::app::{AppState, GamepadAction};

/// Axes need a deliberate push before they start moving focus.
const AXIS_ENTER: f32 = 0.55;
/// Once moving, hold the direction until the stick comes back near centre.
const AXIS_LEAVE: f32 = 0.35;
/// Wait before a held direction starts repeating.
const REPEAT_DELAY: Duration = Duration::from_millis(320);
/// Repeat cadence while a direction stays held.
const REPEAT_INTERVAL: Duration = Duration::from_millis(110);
const POLL_CONNECTED: Duration = Duration::from_millis(4);
const POLL_IDLE: Duration = Duration::from_millis(250);

pub fn spawn(handle: AppHandle<AppState>) {
    let _ = thread::Builder::new()
        .name("decklink-gamepad".to_owned())
        .spawn(move || run(handle));
}

fn run(handle: AppHandle<AppState>) {
    let Ok(mut gilrs) = Gilrs::new() else {
        eprintln!("DeckLink: gamepad input is unavailable");
        return;
    };
    let mut mapper = Mapper::default();
    let mut attached = presence(&gilrs);
    if attached.is_some() {
        publish_presence(&handle, attached.clone());
    }

    loop {
        let now = Instant::now();
        let mut actions = Vec::new();
        let mut reset = false;
        while let Some(event) = gilrs.next_event() {
            match event.event {
                EventType::ButtonPressed(button, _) => {
                    mapper.button_pressed(button, now, &mut actions);
                }
                EventType::ButtonReleased(button, _) => {
                    mapper.button_released(button, now, &mut actions);
                }
                EventType::AxisChanged(axis, value, _) => {
                    mapper.axis_changed(axis, value, now, &mut actions);
                }
                EventType::Disconnected => reset = true,
                _ => {}
            }
        }
        if reset {
            mapper.reset();
        }
        mapper.tick(now, &mut actions);

        if !actions.is_empty() {
            handle.update(move |state, tx| {
                for action in actions {
                    state.apply_gamepad_action(action, tx);
                }
            });
        }

        let current = presence(&gilrs);
        if current != attached {
            attached.clone_from(&current);
            publish_presence(&handle, current);
        }
        thread::sleep(if attached.is_some() {
            POLL_CONNECTED
        } else {
            POLL_IDLE
        });
    }
}

fn presence(gilrs: &Gilrs) -> Option<String> {
    let (_, gamepad) = gilrs.gamepads().next()?;
    Some(gamepad.name().to_owned())
}

fn publish_presence(handle: &AppHandle<AppState>, name: Option<String>) {
    handle.update(move |state, _| {
        state.gamepad.set(name.is_some(), name);
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const fn action(self) -> GamepadAction {
        match self {
            Self::Up => GamepadAction::Up,
            Self::Down => GamepadAction::Down,
            Self::Left => GamepadAction::Left,
            Self::Right => GamepadAction::Right,
        }
    }
}

#[derive(Default)]
struct Mapper {
    held: Option<Direction>,
    repeat_at: Option<Instant>,
    dpad_x: i8,
    dpad_y: i8,
    dpad_axis_x: f32,
    dpad_axis_y: f32,
    stick_x: f32,
    stick_y: f32,
    stick_lock: Option<Direction>,
}

impl Mapper {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn button_pressed(&mut self, button: Button, now: Instant, out: &mut Vec<GamepadAction>) {
        if let Some(action) = action_for_button(button) {
            out.push(action);
            return;
        }
        match button {
            Button::DPadUp => self.dpad_y = -1,
            Button::DPadDown => self.dpad_y = 1,
            Button::DPadLeft => self.dpad_x = -1,
            Button::DPadRight => self.dpad_x = 1,
            _ => return,
        }
        self.refresh(now, out);
    }

    fn button_released(&mut self, button: Button, now: Instant, out: &mut Vec<GamepadAction>) {
        match button {
            Button::DPadUp if self.dpad_y < 0 => self.dpad_y = 0,
            Button::DPadDown if self.dpad_y > 0 => self.dpad_y = 0,
            Button::DPadLeft if self.dpad_x < 0 => self.dpad_x = 0,
            Button::DPadRight if self.dpad_x > 0 => self.dpad_x = 0,
            _ => return,
        }
        self.refresh(now, out);
    }

    fn axis_changed(&mut self, axis: Axis, value: f32, now: Instant, out: &mut Vec<GamepadAction>) {
        match axis {
            Axis::LeftStickX => {
                self.stick_x = value;
                self.update_stick_lock();
            }
            Axis::LeftStickY => {
                // gilrs normalises vertical axes so +1 is up; the focus
                // direction helpers use screen coordinates (+1 is down).
                self.stick_y = -value;
                self.update_stick_lock();
            }
            Axis::DPadX => self.dpad_axis_x = value,
            Axis::DPadY => self.dpad_axis_y = -value,
            _ => return,
        }
        self.refresh(now, out);
    }

    /// Emits the initial move and then repeats while a direction stays held.
    fn tick(&mut self, now: Instant, out: &mut Vec<GamepadAction>) {
        if let (Some(direction), Some(at)) = (self.held, self.repeat_at)
            && now >= at
        {
            out.push(direction.action());
            self.repeat_at = Some(now + REPEAT_INTERVAL);
        }
    }

    fn refresh(&mut self, now: Instant, out: &mut Vec<GamepadAction>) {
        let desired = self.dpad_direction().or(self.stick_lock);
        if desired == self.held {
            return;
        }
        self.held = desired;
        match desired {
            Some(direction) => {
                out.push(direction.action());
                self.repeat_at = Some(now + REPEAT_DELAY);
            }
            None => self.repeat_at = None,
        }
    }

    fn dpad_direction(&self) -> Option<Direction> {
        let x = f32::from(self.dpad_x) + self.dpad_axis_x;
        let y = f32::from(self.dpad_y) + self.dpad_axis_y;
        dominant(x, y, AXIS_ENTER)
    }

    /// Keeps one stick axis until it returns near centre, so a diagonal hold
    /// cannot flicker between two directions.
    fn update_stick_lock(&mut self) {
        if let Some(locked) = self.stick_lock {
            let (ax, ay) = (self.stick_x.abs(), self.stick_y.abs());
            let still_held = match locked {
                Direction::Left | Direction::Right => ax >= AXIS_LEAVE,
                Direction::Up | Direction::Down => ay >= AXIS_LEAVE,
            };
            if still_held {
                return;
            }
            self.stick_lock = None;
        }
        self.stick_lock = dominant(self.stick_x, self.stick_y, AXIS_ENTER);
    }
}

fn dominant(x: f32, y: f32, threshold: f32) -> Option<Direction> {
    let (ax, ay) = (x.abs(), y.abs());
    if ax.max(ay) < threshold {
        return None;
    }
    if ax > ay {
        Some(if x < 0.0 {
            Direction::Left
        } else {
            Direction::Right
        })
    } else if y < 0.0 {
        Some(Direction::Up)
    } else {
        Some(Direction::Down)
    }
}

fn action_for_button(button: Button) -> Option<GamepadAction> {
    match button {
        Button::South => Some(GamepadAction::Confirm),
        Button::East => Some(GamepadAction::Back),
        Button::West => Some(GamepadAction::Selection),
        // In gilrs, `LeftTrigger`/`RightTrigger` are the physical L1/R1 shoulder
        // buttons (`BTN_TL`/`BTN_RT`); `LeftTrigger2`/`RightTrigger2` are the
        // analog L2/R2 triggers.
        Button::LeftTrigger => Some(GamepadAction::FilterPrev),
        Button::RightTrigger => Some(GamepadAction::FilterNext),
        Button::Start => Some(GamepadAction::FocusRail),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pressed(button: Button, mapper: &mut Mapper, now: Instant) -> Vec<GamepadAction> {
        let mut out = Vec::new();
        mapper.button_pressed(button, now, &mut out);
        out
    }

    #[test]
    fn face_buttons_map_to_confirm_back_selection_filters_and_the_rail() {
        assert_eq!(
            action_for_button(Button::South),
            Some(GamepadAction::Confirm)
        );
        assert_eq!(action_for_button(Button::East), Some(GamepadAction::Back));
        assert_eq!(
            action_for_button(Button::West),
            Some(GamepadAction::Selection)
        );
        assert_eq!(
            action_for_button(Button::LeftTrigger),
            Some(GamepadAction::FilterPrev)
        );
        assert_eq!(
            action_for_button(Button::RightTrigger),
            Some(GamepadAction::FilterNext)
        );
        assert_eq!(
            action_for_button(Button::Start),
            Some(GamepadAction::FocusRail)
        );
        assert_eq!(action_for_button(Button::LeftTrigger2), None);
        assert_eq!(action_for_button(Button::RightTrigger2), None);
    }

    #[test]
    fn dpad_moves_immediately_and_repeats_only_after_the_delay() {
        let start = Instant::now();
        let mut mapper = Mapper::default();
        assert_eq!(
            pressed(Button::DPadRight, &mut mapper, start),
            vec![GamepadAction::Right]
        );

        let mut out = Vec::new();
        mapper.tick(start + REPEAT_DELAY / 2, &mut out);
        assert!(out.is_empty(), "no repeat before the initial delay");

        mapper.tick(start + REPEAT_DELAY, &mut out);
        assert_eq!(out, vec![GamepadAction::Right]);

        mapper.button_released(Button::DPadRight, start + REPEAT_DELAY, &mut out);
        out.clear();
        mapper.tick(start + REPEAT_DELAY * 2, &mut out);
        assert!(out.is_empty(), "release stops the repeat");
    }

    #[test]
    fn releasing_one_dpad_direction_hands_over_to_the_other() {
        let start = Instant::now();
        let mut mapper = Mapper::default();
        let mut out = pressed(Button::DPadUp, &mut mapper, start);
        assert_eq!(out, vec![GamepadAction::Up]);

        out.clear();
        mapper.button_pressed(Button::DPadRight, start, &mut out);
        assert!(out.is_empty(), "diagonal stays on the first direction");

        mapper.button_released(Button::DPadUp, start, &mut out);
        assert_eq!(out, vec![GamepadAction::Right]);
    }

    #[test]
    fn left_stick_needs_a_push_then_releases_with_hysteresis() {
        let start = Instant::now();
        let mut mapper = Mapper::default();
        let mut out = Vec::new();

        mapper.axis_changed(Axis::LeftStickX, 0.4, start, &mut out);
        assert!(out.is_empty(), "inside the deadzone");

        mapper.axis_changed(Axis::LeftStickX, 0.9, start, &mut out);
        assert_eq!(out, vec![GamepadAction::Right]);

        out.clear();
        mapper.axis_changed(Axis::LeftStickX, 0.4, start, &mut out);
        assert!(out.is_empty(), "stays held above the leave threshold");

        mapper.axis_changed(Axis::LeftStickX, 0.1, start, &mut out);
        assert!(out.is_empty(), "returning to centre emits nothing");
        assert_eq!(mapper.held, None);
    }

    #[test]
    fn a_diagonal_stick_hold_stays_on_one_axis() {
        let start = Instant::now();
        let mut mapper = Mapper::default();
        let mut out = Vec::new();
        mapper.axis_changed(Axis::LeftStickX, 0.9, start, &mut out);
        mapper.axis_changed(Axis::LeftStickY, 0.8, start, &mut out);
        assert_eq!(out, vec![GamepadAction::Right]);

        out.clear();
        mapper.axis_changed(Axis::LeftStickY, 0.95, start, &mut out);
        assert!(out.is_empty(), "the locked axis does not flip");

        mapper.axis_changed(Axis::LeftStickX, 0.1, start, &mut out);
        assert_eq!(
            out,
            vec![GamepadAction::Up],
            "returning the locked axis hands over deliberately"
        );
    }

    #[test]
    fn stick_up_is_up_and_stick_down_is_down() {
        let start = Instant::now();
        let mut up = Mapper::default();
        let mut out = Vec::new();
        up.axis_changed(Axis::LeftStickY, 0.9, start, &mut out);
        assert_eq!(out, vec![GamepadAction::Up], "gilrs +Y points up");

        let mut down = Mapper::default();
        out.clear();
        down.axis_changed(Axis::LeftStickY, -0.9, start, &mut out);
        assert_eq!(out, vec![GamepadAction::Down], "gilrs -Y points down");
    }

    #[test]
    fn diagonal_sticks_choose_the_dominant_axis() {
        assert_eq!(dominant(0.9, 0.5, AXIS_ENTER), Some(Direction::Right));
        assert_eq!(dominant(-0.5, -0.9, AXIS_ENTER), Some(Direction::Up));
        assert_eq!(dominant(0.2, 0.2, AXIS_ENTER), None);
    }
}
