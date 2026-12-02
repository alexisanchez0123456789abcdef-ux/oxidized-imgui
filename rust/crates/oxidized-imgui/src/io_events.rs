//! The platform input event queue: `ImGuiIO::AddMousePosEvent` and friends, and the trickling that
//! `UpdateInputEvents` applies in `NewFrame` before anything consumes the input state.
//!
//! A platform backend pushes events as the window system delivers them and the library decides how
//! many of them fit in one frame. With trickling on (the reference default) at most one mouse move, a
//! single change per mouse button, one wheel batch, one change per key and the text run are applied
//! per frame, and the rest wait for the next one; with it off the queue is flattened into the state
//! and intermediate values are lost.
//!
//! The state the queue writes into is passed in, so the rules are testable without a `Context`.

use crate::Vec2;

/// `ImGuiInputEventType_*`: one delivered input event.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum InputEvent {
    /// `AddMousePosEvent`: the cursor moved. `x` and `y` are `f32::MAX` for "unknown", which is how
    /// the reference reports a mouse that left the window.
    MousePos { x: f32, y: f32 },
    /// `AddMouseButtonEvent`.
    MouseButton { button: u8, down: bool },
    /// `AddMouseWheelEvent`: a wheel batch, both axes at once.
    MouseWheel { wheel_x: f32, wheel_y: f32 },
    /// `AddKeyEvent`.
    Key { key: u32, down: bool },
    /// A text code point, what the backend decodes from a key press.
    Text { c: u32 },
    /// `AddFocusEvent`: the application gained or lost focus.
    Focus { focused: bool },
}

/// The part of the input state the queue writes.
#[derive(Clone, Debug, Default)]
pub struct InputState {
    pub mouse_pos: Option<Vec2>,
    pub mouse_down: [bool; 5],
    pub mouse_wheel: Vec2,
    /// Per key: down state and analog value.
    pub keys: Vec<(u32, bool, f32)>,
    /// Characters decoded from the key events, in order.
    pub input_characters: Vec<u32>,
    pub app_focus_lost: bool,
    /// `io.WantSetMousePos`: while the library is teleporting the cursor, queued moves are dropped.
    pub want_set_mouse_pos: bool,
    /// `ImGuiConfigFlags_NoKeyboard`.
    pub no_keyboard: bool,
}

impl InputState {
    fn key_mut(&mut self, key: u32) -> Option<&mut (u32, bool, f32)> {
        self.keys.iter_mut().find(|(k, _, _)| *k == key)
    }

    /// `GetKeyData`: keys start as unknown and are created on their first event.
    fn key(&mut self, key: u32) -> &mut (u32, bool, f32) {
        if self.keys.iter().all(|(k, _, _)| *k != key) {
            self.keys.push((key, false, 0.0));
        }
        self.key_mut(key).expect("just inserted")
    }
}
/// The queue a backend fills and the frame drains.
#[derive(Clone, Debug, Default)]
pub struct EventQueue {
    pub events: Vec<InputEvent>,
}

impl EventQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ImGuiIO::AddMousePosEvent`.
    pub fn push_mouse_pos(&mut self, x: f32, y: f32) {
        self.events.push(InputEvent::MousePos { x, y });
    }

    /// `FindLatestInputEvent` for a mouse move: the most recent queued position, if the queue holds
    /// one. What `ImGuiIO::AddMousePosEvent` compares against before queueing a repeat.
    pub fn latest_mouse_pos(&self) -> Option<(f32, f32)> {
        self.events.iter().rev().find_map(|event| match *event {
            InputEvent::MousePos { x, y } => Some((x, y)),
            _ => None,
        })
    }

    /// `FindLatestInputEvent` for one mouse button: the state the queue already holds for it.
    pub fn latest_mouse_button(&self, button: u8) -> Option<bool> {
        self.events.iter().rev().find_map(|event| match *event {
            InputEvent::MouseButton {
                button: queued,
                down,
            } if queued == button => Some(down),
            _ => None,
        })
    }

    /// `ImGuiIO::AddMouseButtonEvent`.
    pub fn push_mouse_button(&mut self, button: u8, down: bool) {
        self.events.push(InputEvent::MouseButton { button, down });
    }

    /// `ImGuiIO::AddMouseWheelEvent`.
    pub fn push_mouse_wheel(&mut self, wheel_x: f32, wheel_y: f32) {
        self.events
            .push(InputEvent::MouseWheel { wheel_x, wheel_y });
    }

    /// `ImGuiIO::AddKeyEvent`.
    pub fn push_key(&mut self, key: u32, down: bool) {
        self.events.push(InputEvent::Key { key, down });
    }

    pub fn push_text(&mut self, c: u32) {
        self.events.push(InputEvent::Text { c });
    }

    /// `ImGuiIO::AddFocusEvent`.
    pub fn push_focus(&mut self, focused: bool) {
        self.events.push(InputEvent::Focus { focused });
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// `UpdateInputEvents`: apply as many queued events as the trickling rules allow and keep the
    /// rest for the next frame. Returns how many were consumed.
    ///
    /// One flag per kind of interaction records what has already been applied this frame, and the
    /// next event of an incompatible kind stops the walk instead of overwriting it. That is what
    /// makes a down/up/down sequence take two frames instead of collapsing into "up".
    pub fn process(&mut self, state: &mut InputState, trickle_fast_inputs: bool) -> usize {
        let mut mouse_moved = false;
        let mut mouse_wheeled = false;
        let mut key_changed = false;
        let mut text_inputted = false;
        let mut mouse_button_changed = 0u8;
        let mut key_changed_mask: Vec<u32> = Vec::new();

        let mut consumed = 0usize;
        for event in &self.events {
            match *event {
                InputEvent::MousePos { x, y } => {
                    if state.want_set_mouse_pos {
                        continue;
                    }
                    // Trickling Rule: stop if a button, the wheel, a key or text already landed.
                    if trickle_fast_inputs
                        && (mouse_button_changed != 0
                            || mouse_wheeled
                            || key_changed
                            || text_inputted)
                    {
                        break;
                    }
                    state.mouse_pos = Some(Vec2 { x, y });
                    mouse_moved = true;
                }
                InputEvent::MouseButton { button, down } => {
                    // Trickling Rule: stop if this button already changed, or the wheel did.
                    if trickle_fast_inputs
                        && ((mouse_button_changed & (1 << button)) != 0 || mouse_wheeled)
                    {
                        break;
                    }
                    if let Some(slot) = state.mouse_down.get_mut(button as usize) {
                        *slot = down;
                    }
                    mouse_button_changed |= 1 << button;
                }
                InputEvent::MouseWheel { wheel_x, wheel_y } => {
                    // Trickling Rule: stop if the mouse or a button already changed.
                    if trickle_fast_inputs && (mouse_moved || mouse_button_changed != 0) {
                        break;
                    }
                    state.mouse_wheel.x += wheel_x;
                    state.mouse_wheel.y += wheel_y;
                    mouse_wheeled = true;
                }
                InputEvent::Key { key, down } => {
                    if state.no_keyboard {
                        continue;
                    }
                    let slot = state.key(key);
                    let was_down = slot.1;
                    // Trickling Rule: stop if this key already changed, or a button did.
                    if trickle_fast_inputs
                        && was_down != down
                        && (key_changed_mask.contains(&key) || mouse_button_changed != 0)
                    {
                        break;
                    }
                    if was_down != down {
                        key_changed = true;
                        key_changed_mask.push(key);
                    }
                    let slot = state.key(key);
                    slot.1 = down;
                }
                InputEvent::Text { c } => {
                    if state.no_keyboard {
                        continue;
                    }
                    // Trickling Rule: stop if keys or the mouse have been interacted with.
                    if trickle_fast_inputs
                        && (mouse_button_changed != 0 || mouse_moved || mouse_wheeled)
                    {
                        break;
                    }
                    // The reference truncates to `ImWchar` and turns anything above the Unicode
                    // maximum into the replacement point.
                    state
                        .input_characters
                        .push(if c <= 0x10FFFF { c } else { 0xFFFD });
                    text_inputted = true;
                }
                InputEvent::Focus { focused } => {
                    // Overwrites every queued focus change and is processed in `NewFrame`, so a
                    // backend can queue lost then gained in the same frame.
                    state.app_focus_lost = !focused;
                }
            }
            consumed += 1;
        }
        self.events.drain(0..consumed);
        consumed
    }
}

#[cfg(test)]
mod filtering_tests {
    use super::*;

    /// The latest queued values are what the deduplicating `Add*Event` helpers compare against.
    #[test]
    fn the_queue_reports_its_latest_values() {
        let mut queue = EventQueue::new();
        assert_eq!(queue.latest_mouse_pos(), None);
        assert_eq!(queue.latest_mouse_button(0), None);
        queue.push_mouse_pos(1.0, 2.0);
        queue.push_mouse_pos(3.0, 4.0);
        queue.push_mouse_button(0, true);
        queue.push_mouse_pos(5.0, 6.0);
        assert_eq!(queue.latest_mouse_pos(), Some((5.0, 6.0)));
        assert_eq!(queue.latest_mouse_button(0), Some(true));
        assert_eq!(queue.latest_mouse_button(1), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> InputState {
        InputState::default()
    }

    #[test]
    fn a_single_move_lands_and_leaves_the_queue_empty() {
        let mut queue = EventQueue::new();
        queue.push_mouse_pos(10.0, 20.0);
        let mut s = state();
        assert_eq!(queue.process(&mut s, true), 1);
        assert_eq!(s.mouse_pos, Some(Vec2 { x: 10.0, y: 20.0 }));
        assert!(queue.is_empty());
    }

    #[test]
    fn successive_moves_collapse_because_they_are_idempotent() {
        // Trickling does not stop on a repeated move: moves overwrite each other and the last one
        // wins, which is the reference behaviour (`io.MousePos = event_pos` on every move event).
        let mut queue = EventQueue::new();
        queue.push_mouse_pos(1.0, 1.0);
        queue.push_mouse_pos(2.0, 2.0);
        queue.push_mouse_pos(3.0, 3.0);
        let mut s = state();
        assert_eq!(queue.process(&mut s, true), 3);
        assert_eq!(s.mouse_pos, Some(Vec2 { x: 3.0, y: 3.0 }));
        assert!(queue.is_empty());
    }

    #[test]
    fn without_trickling_the_last_value_wins() {
        let mut queue = EventQueue::new();
        queue.push_mouse_pos(1.0, 1.0);
        queue.push_mouse_pos(2.0, 2.0);
        queue.push_mouse_pos(3.0, 3.0);
        let mut s = state();
        assert_eq!(queue.process(&mut s, false), 3);
        assert_eq!(s.mouse_pos, Some(Vec2 { x: 3.0, y: 3.0 }));
        assert!(queue.is_empty());
    }

    #[test]
    fn a_second_change_of_the_same_button_waits_for_the_next_frame() {
        let mut queue = EventQueue::new();
        queue.push_mouse_button(0, true);
        queue.push_mouse_button(0, false);
        let mut s = state();
        assert_eq!(queue.process(&mut s, true), 1);
        assert!(s.mouse_down[0]);
        // Without the rule the second event would have turned it off in the same frame and the click
        // would be lost, which is exactly what trickling exists to prevent.
        assert_eq!(queue.process(&mut s, true), 1);
        assert!(!s.mouse_down[0]);
    }

    #[test]
    fn a_move_after_a_button_change_waits_and_a_wheel_batches() {
        let mut queue = EventQueue::new();
        queue.push_mouse_button(0, true);
        queue.push_mouse_pos(5.0, 5.0);
        queue.push_mouse_wheel(0.0, 1.0);
        queue.push_mouse_wheel(0.0, 2.0);
        let mut s = state();
        assert_eq!(queue.process(&mut s, true), 1);
        assert_eq!(s.mouse_pos, None);
        assert_eq!(queue.events.len(), 3);
        // The next frame takes the move, then the two wheel batches, which accumulate.
        queue.process(&mut s, true);
        assert_eq!(s.mouse_pos, Some(Vec2 { x: 5.0, y: 5.0 }));
        let rest = queue.process(&mut s, true);
        assert_eq!(rest, 2);
        assert_eq!(s.mouse_wheel.y, 3.0);
    }

    #[test]
    fn keys_trickle_per_key_and_text_after_a_move_waits() {
        let mut queue = EventQueue::new();
        queue.push_key(65, true);
        queue.push_key(65, false);
        let mut s = state();
        assert_eq!(queue.process(&mut s, true), 1);
        assert_eq!(s.keys, vec![(65, true, 0.0)]);
        // A different key may land in the same frame; the same one may not.
        queue.push_key(66, true);
        assert_eq!(queue.process(&mut s, true), 2);
        assert!(s.keys.iter().any(|(k, down, _)| *k == 65 && !*down));
        assert!(s.keys.iter().any(|(k, down, _)| *k == 66 && *down));
    }

    #[test]
    fn text_after_a_mouse_move_waits_for_the_next_frame() {
        let mut queue = EventQueue::new();
        queue.push_mouse_pos(1.0, 2.0);
        queue.push_text(65);
        let mut s = state();
        assert_eq!(queue.process(&mut s, true), 1);
        assert!(s.input_characters.is_empty());
        assert_eq!(queue.process(&mut s, true), 1);
        assert_eq!(s.input_characters, vec![65]);
    }

    #[test]
    fn focus_overwrites_and_a_teleporting_cursor_drops_moves() {
        let mut queue = EventQueue::new();
        queue.push_focus(false);
        queue.push_focus(true);
        let mut s = state();
        queue.process(&mut s, true);
        // Lost then gained in one frame ends up focused, which is what a multi-viewport backend needs.
        assert!(!s.app_focus_lost);

        let mut queue = EventQueue::new();
        queue.push_mouse_pos(9.0, 9.0);
        let mut s = state();
        s.want_set_mouse_pos = true;
        queue.process(&mut s, true);
        assert_eq!(s.mouse_pos, None);
    }
}
