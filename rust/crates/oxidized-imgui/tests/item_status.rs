//! The per item status queries against the reference dump.
//!
//! `item_status.txt` is the output of `rust/tools/ranges/item_status_probe.cpp`, which drives the
//! reference through the same schedule this test replays: a button pressed and released, a checkbox
//! toggled twice, a slider grabbed and dragged, and a text field activated, typed into and left by
//! clicking elsewhere. Each frame dumps, for every item, what the reference answers to
//! `IsItemEdited`, `IsItemActivated`, `IsItemDeactivated`, `IsItemDeactivatedAfterEdit`,
//! `IsItemActive` and `IsItemHovered`.
//!
//! The rectangles are relative to the first item's corner, because the two implementations do not
//! place the window frame the same way and this test is about the items, not the frame. The mouse is
//! aimed at each implementation's own rectangles, so a layout difference shows in the rectangle
//! columns instead of turning every predicate into a mystery.

use oxidized_imgui::{Context, Vec2};

/// What the probe printed, byte for byte.
const GOLDEN: &str = include_str!("item_status.txt");

/// Which item the frame aims at. `None` keeps the mouse out of the window, which is what the probe
/// does with an invalid position.
#[derive(Clone, Copy, PartialEq)]
enum Target {
    None,
    Button,
    Checkbox,
    Slider,
    Input,
    Selectable,
    Tree,
    Separator,
    Bullet,
}

/// `(target, button down, x offset from the item centre, text typed)`.
const STEPS: &[(Target, bool, f32, &str)] = &[
    (Target::None, false, 0.0, ""),       // 0: measure the rectangles
    (Target::Button, false, 0.0, ""),     // 1: over the button
    (Target::Button, true, 0.0, ""),      // 2: press it
    (Target::Button, false, 0.0, ""),     // 3: release: pressed
    (Target::Checkbox, false, 0.0, ""),   // 4: over the checkbox
    (Target::Checkbox, true, 0.0, ""),    // 5: toggles on the press
    (Target::Checkbox, false, 0.0, ""),   // 6
    (Target::Checkbox, true, 0.0, ""),    // 7: toggles back
    (Target::Checkbox, false, 0.0, ""),   // 8
    (Target::Slider, false, 0.0, ""),     // 9: over the slider
    (Target::Slider, true, 0.0, ""),      // 10: grab it
    (Target::Slider, true, 40.0, ""),     // 11: drag: edited
    (Target::Slider, true, 80.0, ""),     // 12: drag again
    (Target::Slider, false, 80.0, ""),    // 13: release: deactivated after edit
    (Target::Input, false, 0.0, ""),      // 14: over the text field
    (Target::Input, true, 0.0, ""),       // 15: activate it
    (Target::Input, false, 0.0, ""),      // 16
    (Target::None, false, 0.0, "x"),      // 17: type with the mouse away
    (Target::None, false, 0.0, "yz"),     // 18
    (Target::Button, true, 0.0, ""),      // 19: clicking elsewhere deactivates the field
    (Target::Button, false, 0.0, ""),     // 20
    (Target::Selectable, false, 0.0, ""), // 21: over the selectable
    (Target::Selectable, true, 0.0, ""),  // 22: press it
    (Target::Selectable, false, 0.0, ""), // 23: release: selected and edited
    (Target::None, false, 0.0, ""),       // 24: away, the delayed click ticks here
    (Target::None, false, 0.0, ""),       // 25
    (Target::None, false, 0.0, ""),       // 26
    (Target::Tree, false, 0.0, ""),       // 27: over the tree node
    (Target::Tree, true, 0.0, ""),        // 28: press it
    (Target::Tree, false, 0.0, ""),       // 29: release: it opens, toggled
    (Target::Tree, false, 0.0, ""),       // 30
    (Target::Tree, true, 0.0, ""),        // 31: press again
    (Target::Tree, false, 0.0, ""),       // 32: release: it closes, toggled
    (Target::None, false, 0.0, ""),       // 33: the separator and the bullet are
    (Target::None, false, 0.0, ""),       // 34  identifier-less items
    (Target::None, false, 0.0, ""),       // 35
];

/// The index into the rectangle table.
fn slot(target: Target) -> usize {
    match target {
        Target::Button => 0,
        Target::Checkbox => 1,
        Target::Slider => 2,
        Target::Input => 3,
        Target::Selectable => 4,
        Target::Tree => 5,
        Target::Separator => 6,
        Target::Bullet => 7,
        Target::None => 7,
    }
}

/// One item's four queries, in the shape the probe printed them.
fn dump(ctx: &Context, out: &mut String, name: &str, origin: Vec2) {
    let id = ctx.get_item_id();
    let min = ctx.item_rect_min();
    let max = ctx.item_rect_max();
    out.push_str(&format!(
        "{name} id {id:08X} rect {:.0},{:.0},{:.0},{:.0} ed {} act {} deact {} afteredit {} active {} hov {}\n",
        min.x - origin.x,
        min.y - origin.y,
        max.x - origin.x,
        max.y - origin.y,
        ctx.is_item_edited() as u8,
        ctx.is_item_activated() as u8,
        ctx.is_item_deactivated() as u8,
        ctx.is_item_deactivated_after_edit() as u8,
        ctx.is_item_active() as u8,
        ctx.is_item_hovered() as u8,
    ));
    out.push_str(&format!("  toggled {}\n", ctx.is_item_toggled_open() as u8));
    // The delayed single click is about the mouse, not the item, so it gets its own line.
    out.push_str(&format!(
        "  delay {}\n",
        ctx.is_mouse_released_with_delay(0, 0.02) as u8
    ));
}

/// The whole scenario, as text.
fn run() -> String {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 400.0, y: 300.0 };
    ctx.io_mut().delta_time = 1.0 / 60.0;
    // The checkbox tick and the slider bar are anti-aliased strokes, and in the crate those sample the
    // atlas line table, which a real backend gets from the font atlas. The entries do not matter here:
    // this test reads the item state, not the pixels.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);

    let mut checked = false;
    let mut value = 5.0f32;
    let mut text = String::from("ab");
    let mut rect_min = [Vec2::default(); 8];
    let mut rect_max = [Vec2::default(); 8];
    let mut origin = Vec2::default();
    let mut out = String::new();

    for (frame, step) in STEPS.iter().enumerate() {
        // The input the probe feeds before the frame, through the same queue.
        if step.0 == Target::None {
            ctx.io_mut().add_mouse_pos_unknown();
        } else {
            let index = slot(step.0);
            let centre = Vec2 {
                x: (rect_min[index].x + rect_max[index].x) * 0.5,
                y: (rect_min[index].y + rect_max[index].y) * 0.5,
            };
            ctx.io_mut().add_mouse_pos(centre.x + step.2, centre.y);
        }
        ctx.io_mut().add_mouse_button(0, step.1);
        for character in step.3.chars() {
            ctx.io_mut().input_events.push_text(character as u32);
        }

        ctx.begin_frame();
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        out.push_str(&format!("frame {frame}\n"));
        ctx.button("A");
        if frame == 0 {
            origin = ctx.item_rect_min();
        }
        dump(&ctx, &mut out, "A", origin);
        if frame == 0 {
            rect_min[slot(Target::Button)] = ctx.item_rect_min();
            rect_max[slot(Target::Button)] = ctx.item_rect_max();
        }
        ctx.checkbox("C", &mut checked);
        dump(&ctx, &mut out, "C", origin);
        if frame == 0 {
            rect_min[slot(Target::Checkbox)] = ctx.item_rect_min();
            rect_max[slot(Target::Checkbox)] = ctx.item_rect_max();
        }
        // 195 is `CalcItemWidth` for the reference's 300 pixel window (65 % of it): the crate takes the
        // width as a parameter where the reference reads it from the window, so the caller supplies the
        // same number the reference would have computed.
        ctx.slider_float("S", &mut value, 0.0, 10.0, 195.0);
        dump(&ctx, &mut out, "S", origin);
        if frame == 0 {
            rect_min[slot(Target::Slider)] = ctx.item_rect_min();
            rect_max[slot(Target::Slider)] = ctx.item_rect_max();
        }
        ctx.input_text("T", &mut text);
        dump(&ctx, &mut out, "T", origin);
        if frame == 0 {
            rect_min[slot(Target::Input)] = ctx.item_rect_min();
            rect_max[slot(Target::Input)] = ctx.item_rect_max();
        }
        ctx.selectable("Sel", false);
        dump(&ctx, &mut out, "Sel", origin);
        if frame == 0 {
            rect_min[slot(Target::Selectable)] = ctx.item_rect_min();
            rect_max[slot(Target::Selectable)] = ctx.item_rect_max();
        }
        if ctx.tree_node("N") {
            ctx.text("child");
            ctx.tree_pop();
        }
        dump(&ctx, &mut out, "N", origin);
        if frame == 0 {
            rect_min[slot(Target::Tree)] = ctx.item_rect_min();
            rect_max[slot(Target::Tree)] = ctx.item_rect_max();
        }
        ctx.separator();
        dump(&ctx, &mut out, "Sep", origin);
        if frame == 0 {
            rect_min[slot(Target::Separator)] = ctx.item_rect_min();
            rect_max[slot(Target::Separator)] = ctx.item_rect_max();
        }
        ctx.bullet_text("b");
        dump(&ctx, &mut out, "Bul", origin);
        if frame == 0 {
            rect_min[slot(Target::Bullet)] = ctx.item_rect_min();
            rect_max[slot(Target::Bullet)] = ctx.item_rect_max();
        }
        out.push_str(&format!(
            "state checked {} value {value:.2} text {text}\n",
            checked as u8
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

#[test]
fn the_item_status_queries_match_the_reference() {
    let produced = run();
    // The dump was captured through `cmd` redirection, which writes CRLF.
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
