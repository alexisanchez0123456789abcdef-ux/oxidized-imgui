//! `ShowStyleSelector` against the reference, frame by frame.
//!
//! `style_selector.txt` is the output of `rust/tools/ranges/style_selector_probe.cpp`: the selector is
//! submitted for eleven frames while the mouse opens the combo and picks the second row, and each frame
//! prints what the call returned and the five colours the three sets differ on.
//!
//! What it pins: the combo opens where the reference opens it, the rows are selectable, the pick is
//! reported on the frame it happens, and the style really becomes the Light set (the colours are
//! compared as raw bits, so a one-ulp difference fails).

use oxidized_imgui::style::Col;
use oxidized_imgui::{Context, Vec2};

/// What the probe printed.
const GOLDEN: &str = include_str!("style_selector.txt");

/// The five colours the probe reads, in its order.
const PICKED: [Col; 5] = [
    Col::WindowBg,
    Col::FrameBg,
    Col::Text,
    Col::SliderGrab,
    Col::Button,
];

/// One line of the dump, exactly as the probe formats it.
fn style_line(prefix: &str, ctx: &Context) -> String {
    let mut line = prefix.to_string();
    for colour in PICKED {
        line.push_str(&format!(" {:08X}", ctx.style().color_u32(colour)));
    }
    line.push('\n');
    line
}

fn run() -> String {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 400.0, y: 300.0 };
    // The combo's arrow is an anti-aliased stroke, and in the crate those sample the atlas line table
    // that a real backend gets from the font atlas. The entries do not matter here: this test reads the
    // style and what the call returned, not the pixels.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    let mut out = style_line("start", &ctx);
    // The same eleven mouse positions the probe used: the combo at (24,43)-(239,62), its rows under it.
    let steps: [(f32, f32, bool); 11] = [
        (0.0, 0.0, false),
        (60.0, 33.0, false),
        (60.0, 33.0, true),
        (60.0, 33.0, false),
        (60.0, 51.0, false),
        (60.0, 70.0, false),
        (60.0, 70.0, true),
        (60.0, 70.0, false),
        (5.0, 5.0, false),
        (60.0, 33.0, false),
        (5.0, 5.0, false),
    ];
    for (frame, (x, y, down)) in steps.into_iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x, y });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 260.0, y: 160.0 }),
            true,
        );
        let picked = ctx.show_style_selector("Colors");
        ctx.end_window();
        ctx.end_frame();
        out.push_str(&format!(
            "frame {frame} picked {}\n",
            if picked { 1 } else { 0 }
        ));
        out.push_str(&style_line("  style", &ctx));
    }
    out
}

#[test]
fn the_style_selector_matches_the_reference() {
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
