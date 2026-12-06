//! `DebugFlashStyleColor` against the reference's animation.
//!
//! `flash.txt` is the output of `rust/tools/ranges/flash_probe.cpp`: the colour `TitleBg` is flashed on
//! the first frame and eight frames print how much of the half second is left and the packed colour the
//! slot holds.
//!
//! What it pins: the hue-wheel animation lands on the same colours, the timer counts down the same way,
//! and the borrowed slot goes back to what it was on the frame the timer runs out. The comparison is on
//! the **packed** value, because the crate stores style colours packed while the reference animates an
//! `ImVec4`; that is what a renderer draws either way.

use oxidized_imgui::style::Col;
use oxidized_imgui::{Context, Vec2};

/// What the probe printed.
const GOLDEN: &str = include_str!("flash.txt");

fn run() -> String {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 400.0, y: 300.0 };
    let mut out = String::new();
    for frame in 0..8 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        if frame == 0 {
            ctx.flash_style_color(Col::TitleBg);
        }
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 200.0, y: 100.0 }),
            true,
        );
        ctx.text("A");
        ctx.end_window();
        ctx.end_frame();
        out.push_str(&format!(
            "frame {frame} time {:08x} packed {:08X}\n",
            ctx.debug_flash_style_time().to_bits(),
            ctx.style().color_u32(Col::TitleBg)
        ));
    }
    out
}

#[test]
fn the_flash_animation_matches_the_reference() {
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
