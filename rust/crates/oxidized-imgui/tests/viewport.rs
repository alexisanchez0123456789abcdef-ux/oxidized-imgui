//! The one viewport, against the reference dump.
//!
//! `viewport.txt` is the output of `rust/tools/ranges/viewport_probe.cpp`: the reference's
//! `GetMainViewport`, `GetWindowViewport` and `FindViewportByID` for two frames, the second after the
//! display grew from 400x300 to 640x480.
//!
//! What it pins: the identifier, the flags (`IsPlatformWindow | OwnedByApp | CanHostOtherWindows`),
//! the position and size, the usable area, and that the size follows `io.display_size` frame by frame.

use oxidized_imgui::{Context, Vec2};

/// What the probe printed, byte for byte.
const GOLDEN: &str = include_str!("viewport.txt");

/// The same line the probe prints for one viewport.
fn line(tag: &str, viewport: &oxidized_imgui::context::Viewport) -> String {
    format!(
        "{tag} id {:08X} pos {:.2} {:.2} size {:.2} {:.2} work_pos {:.2} {:.2} work_size {:.2} {:.2} flags {:08X} dpi {:.2}\n",
        viewport.id,
        viewport.pos.x,
        viewport.pos.y,
        viewport.size.x,
        viewport.size.y,
        viewport.work_pos.x,
        viewport.work_pos.y,
        viewport.work_size.x,
        viewport.work_size.y,
        viewport.flags.bits(),
        viewport.dpi_scale
    )
}

fn run() -> String {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 400.0, y: 300.0 };
    ctx.io_mut().delta_time = 1.0 / 60.0;
    let mut out = String::new();

    for frame in 0..2 {
        if frame == 1 {
            // A resize between frames: the viewport follows io.display_size.
            ctx.io_mut().display_size = Vec2 { x: 640.0, y: 480.0 };
        }
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 200.0, y: 120.0 }),
            true,
        );
        ctx.text("hello");
        out.push_str(&format!("frame {frame}\n"));
        let main = ctx.get_main_viewport();
        out.push_str(&line("main", &main));
        out.push_str(&line("window", &ctx.get_window_viewport()));
        let by_id = ctx.find_viewport_by_id(main.id).expect("the main viewport");
        out.push_str(&line("by_id", &by_id));
        out.push_str(&format!(
            "  frame_begin {:.2} {:.2} frame_end {:.2} {:.2}\n",
            main.pos.x,
            main.pos.y,
            main.pos.x + main.size.x,
            main.pos.y + main.size.y
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

#[test]
fn the_viewport_matches_the_reference() {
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
