//! `ShowFontSelector` against the reference, frame by frame.
//!
//! `font_selector.txt` is the output of `rust/tools/ranges/font_selector_probe.cpp`: the selector is
//! submitted for eleven frames while the mouse opens the combo and picks its one row, and each frame
//! prints the name the combo shows, whether `io.FontDefault` is the current font, and where the last
//! item landed.
//!
//! With one font the visible effect of a pick is only `io.FontDefault`, which is exactly what this
//! pins: the name the reference reports (`ProggyClean.ttf`), the combo's geometry, and the moment the
//! default is set.

use oxidized_imgui::{Context, Vec2};

/// What the probe printed.
const GOLDEN: &str = include_str!("font_selector.txt");

fn run() -> String {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 400.0, y: 300.0 };
    // The combo's arrow is an anti-aliased stroke sampling the atlas line table, as in the other tests.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    // The same eleven mouse positions the probe used: the combo at (24,24)-(239,43), its row under it.
    let steps: [(f32, f32, bool); 11] = [
        (0.0, 0.0, false),
        (60.0, 33.0, false),
        (60.0, 33.0, true),
        (60.0, 33.0, false),
        (60.0, 51.0, false),
        (60.0, 51.0, true),
        (60.0, 51.0, false),
        (5.0, 5.0, false),
        (60.0, 33.0, false),
        (60.0, 33.0, true),
        (60.0, 33.0, false),
    ];
    let mut out = String::new();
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
        ctx.show_font_selector("Font");
        let name = ctx.get_font().debug_name().to_string();
        // `io.FontDefault == font`: with one font that is true exactly when a pick was recorded.
        let default = usize::from(ctx.io().font_default == Some(0));
        let cursor = ctx.get_cursor_pos();
        out.push_str(&format!("frame {frame}\n"));
        out.push_str(&format!(
            "  preview \"{name}\" default {default} cursor {:08x} {:08x}\n",
            cursor.x.to_bits(),
            cursor.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

#[test]
fn the_font_selector_matches_the_reference() {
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
