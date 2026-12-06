//! Keyboard focus by API, against the reference dump.
//!
//! `nav_focus.txt` is the output of `rust/tools/ranges/nav_focus_probe.cpp`, which drives the reference
//! through the same schedule this test replays: a window that appears and hands its focus to the item
//! `SetItemDefaultFocus` names instead of its first one, `SetKeyboardFocusHere` aimed at a text field
//! (which is focused *and* activated) and
//! at a button (only focused), the navigation cursor hidden and shown, and the `-1` form that lands on
//! the item submitted before the call.

use oxidized_imgui::{Context, Vec2};

/// What the probe printed, byte for byte.
const GOLDEN: &str = include_str!("nav_focus.txt");

/// Where the focus request goes in a frame.
#[derive(Clone, Copy, PartialEq)]
enum Focus {
    None,
    /// Before the text field.
    BeforeText,
    /// Before the button.
    BeforeButton,
    /// The `-1` form, after the checkbox.
    LastItem,
}

/// One frame of the schedule, in the probe's order.
struct Step {
    focus: Focus,
    /// `None` leaves the cursor alone, `Some(false)` hides it, `Some(true)` shows it.
    cursor: Option<bool>,
}

const STEPS: &[Step] = &[
    Step {
        focus: Focus::None,
        cursor: None,
    },
    Step {
        focus: Focus::BeforeText,
        cursor: None,
    },
    Step {
        focus: Focus::None,
        cursor: None,
    },
    Step {
        focus: Focus::None,
        cursor: None,
    },
    Step {
        focus: Focus::BeforeButton,
        cursor: None,
    },
    Step {
        focus: Focus::None,
        cursor: None,
    },
    Step {
        focus: Focus::BeforeText,
        cursor: None,
    },
    Step {
        focus: Focus::None,
        cursor: None,
    },
    Step {
        focus: Focus::None,
        cursor: Some(false),
    },
    Step {
        focus: Focus::None,
        cursor: Some(true),
    },
    Step {
        focus: Focus::LastItem,
        cursor: None,
    },
    Step {
        focus: Focus::None,
        cursor: None,
    },
];

fn run() -> String {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 400.0, y: 300.0 };
    ctx.io_mut().delta_time = 1.0 / 60.0;

    let mut text = String::from("abc");
    let mut checked = false;
    let mut out = String::new();
    let (mut id_t, mut id_b, mut id_c) = (0u32, 0u32, 0u32);

    for (frame, step) in STEPS.iter().enumerate() {
        ctx.io_mut().mouse_pos = None;
        ctx.io_mut().mouse_down[0] = false;

        ctx.begin_frame();
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        out.push_str(&format!("frame {frame}\n"));

        if step.focus == Focus::BeforeText {
            ctx.set_keyboard_focus_here(0);
        }
        ctx.input_text("T", &mut text);
        if frame == 0 {
            id_t = ctx.get_item_id();
        }
        out.push_str(&format!(
            "T id {id_t:08X}  focus {} active {}\n",
            ctx.is_item_focused() as u8,
            ctx.is_item_active() as u8
        ));

        if step.focus == Focus::BeforeButton {
            ctx.set_keyboard_focus_here(0);
        }
        ctx.button("B");
        if frame == 0 {
            id_b = ctx.get_item_id();
        }
        out.push_str(&format!(
            "B id {id_b:08X}  focus {} active {}\n",
            ctx.is_item_focused() as u8,
            ctx.is_item_active() as u8
        ));

        ctx.checkbox("C", &mut checked);
        if frame == 0 {
            id_c = ctx.get_item_id();
        }
        out.push_str(&format!(
            "C id {id_c:08X}  focus {} active {}\n",
            ctx.is_item_focused() as u8,
            ctx.is_item_active() as u8
        ));
        if frame == 0 {
            // The window is appearing on its first frame, which is the only time this one acts.
            ctx.set_item_default_focus();
        }
        if step.focus == Focus::LastItem {
            ctx.set_keyboard_focus_here(-1);
        }

        if let Some(visible) = step.cursor {
            ctx.set_nav_cursor_visible(visible);
        }
        out.push_str(&format!(
            "  any {} focus_id {:08X}\n",
            ctx.is_any_item_focused() as u8,
            ctx.get_focus_id()
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

#[test]
fn keyboard_focus_matches_the_reference() {
    let produced = run();
    let expected = GOLDEN.replace("\r\n", "\n");
    if produced != expected {
        let produced_lines: Vec<&str> = produced.lines().collect();
        let expected_lines: Vec<&str> = expected.lines().collect();
        for (index, (mine, reference)) in
            produced_lines.iter().zip(expected_lines.iter()).enumerate()
        {
            if mine != reference {
                panic!("line {index} differs\n  port      {mine}\n  reference {reference}");
            }
        }
        panic!(
            "the dumps have different lengths: port {}, reference {}",
            produced_lines.len(),
            expected_lines.len()
        );
    }
}
