//! Key ownership and the chord check, against the reference dump.
//!
//! `key_owner.txt` is the output of `rust/tools/ranges/key_owner_probe.cpp`, which drives the reference
//! through the same schedule this test replays: two buttons, one of them under the mouse claiming a
//! key, a Ctrl+S chord pressed and released, the other button trying to take the key away, and a claim
//! that comes with a this-frame lock.
//!
//! What it pins: `SetItemKeyOwner` taking the key only while its item is hovered and refusing it when
//! somebody else owns it, `GetKeyOwner` after the per-frame promotion, `TestKeyOwner` from a specific
//! owner, and `IsKeyChordPressed` — which reads the key with `ImGuiKeyOwner_Any` — going quiet while a
//! locked owner holds it.

use oxidized_imgui::key_names::MOD_CTRL;
use oxidized_imgui::{Context, Key, Vec2};

/// What the probe printed, byte for byte.
const GOLDEN: &str = include_str!("key_owner.txt");

/// `ImGuiMod_Ctrl | ImGuiKey_S`, the chord the probe plays.
fn probe_chord() -> u32 {
    MOD_CTRL | Key::S as u32
}

/// Which button the mouse is over.
#[derive(Clone, Copy, PartialEq)]
enum Target {
    None,
    A,
    B,
}

/// What the keyboard does in the frame.
#[derive(Clone, Copy, PartialEq)]
enum Keys {
    None,
    CtrlS,
    Released,
}

/// One frame of the schedule, in the probe's order.
struct Step {
    target: Target,
    keys: Keys,
    /// Claim the key with `ImGuiInputFlags_LockThisFrame` as well.
    lock: bool,
}

const STEPS: &[Step] = &[
    Step {
        target: Target::None,
        keys: Keys::None,
        lock: false,
    },
    Step {
        target: Target::A,
        keys: Keys::None,
        lock: false,
    },
    Step {
        target: Target::A,
        keys: Keys::CtrlS,
        lock: false,
    },
    Step {
        target: Target::A,
        keys: Keys::CtrlS,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::CtrlS,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::Released,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::None,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::None,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::CtrlS,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::Released,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::None,
        lock: true,
    },
    Step {
        target: Target::B,
        keys: Keys::CtrlS,
        lock: true,
    },
    Step {
        target: Target::B,
        keys: Keys::Released,
        lock: false,
    },
    Step {
        target: Target::B,
        keys: Keys::None,
        lock: false,
    },
];

fn run() -> String {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 400.0, y: 300.0 };
    ctx.io_mut().delta_time = 1.0 / 60.0;
    // The buttons are framed widgets; their border is an anti-aliased stroke, which needs the atlas
    // line table. The entries do not matter here, only that the stroke has somewhere to sample.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);

    let mut a_min = Vec2::default();
    let mut a_max = Vec2::default();
    let mut b_min = Vec2::default();
    let mut b_max = Vec2::default();
    let mut ctrl_down = false;
    let mut s_down = false;
    let mut out = String::new();

    for (frame, step) in STEPS.iter().enumerate() {
        match step.target {
            Target::None => ctx.io_mut().add_mouse_pos_unknown(),
            Target::A => ctx
                .io_mut()
                .add_mouse_pos((a_min.x + a_max.x) * 0.5, (a_min.y + a_max.y) * 0.5),
            Target::B => ctx
                .io_mut()
                .add_mouse_pos((b_min.x + b_max.x) * 0.5, (b_min.y + b_max.y) * 0.5),
        }
        let want_ctrl = step.keys == Keys::CtrlS;
        let want_s = step.keys == Keys::CtrlS;
        if want_ctrl != ctrl_down {
            // A backend submits the modifier flag and the physical key together.
            ctx.io_mut().add_key_event(Key::ModCtrl, want_ctrl);
            ctx.io_mut().add_key_event(Key::LeftCtrl, want_ctrl);
            ctrl_down = want_ctrl;
        }
        if want_s != s_down {
            ctx.io_mut().add_key_event(Key::S, want_s);
            s_down = want_s;
        }

        ctx.begin_frame();
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.button("A");
        if frame == 0 {
            a_min = ctx.item_rect_min();
            a_max = ctx.item_rect_max();
        }
        let set_a = ctx.set_item_key_owner(Key::S as u32);
        if step.lock && ctx.is_item_hovered() {
            let id = ctx.get_item_id();
            ctx.set_key_owner(Key::S, id, oxidized_imgui::key_owner::LOCK_THIS_FRAME);
        }
        ctx.button("B");
        if frame == 0 {
            b_min = ctx.item_rect_min();
            b_max = ctx.item_rect_max();
        }
        let set_b = ctx.set_item_key_owner(Key::S as u32);
        if step.lock && ctx.is_item_hovered() {
            let id = ctx.get_item_id();
            ctx.set_key_owner(Key::S, id, oxidized_imgui::key_owner::LOCK_THIS_FRAME);
        }

        let item_a = ctx.get_id("A");
        let item_b = ctx.get_id("B");
        out.push_str(&format!("frame {frame}\n"));
        out.push_str(&format!(
            "  after set_a {} set_b {} owner_s {:08X} chord {} press_any {} press_a {} press_b {} test_a {} test_b {}\n",
            set_a as u8,
            set_b as u8,
            ctx.get_key_owner(Key::S),
            ctx.is_key_chord_pressed(probe_chord()) as u8,
            ctx.is_key_pressed_with_owner(Key::S, oxidized_imgui::key_owner::ANY_OWNER) as u8,
            ctx.is_key_pressed_with_owner(Key::S, item_a) as u8,
            ctx.is_key_pressed_with_owner(Key::S, item_b) as u8,
            ctx.test_key_owner(Key::S, item_a) as u8,
            ctx.test_key_owner(Key::S, item_b) as u8,
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

#[test]
fn key_ownership_and_the_chord_match_the_reference() {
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
