//! `ShowMetricsWindow`: the debugger window opens, reports the frame's numbers, and lists the windows.
//!
//! What it leaves out against the reference (the rectangles drawn over the frame, each window's draw
//! commands, and the whole `Tables` section) is said in the method's doc, because those need draw-data
//! inspection and the tables' private rects.

use oxidized_imgui::{Context, Vec2};

#[test]
fn the_metrics_window_opens_and_lists_the_windows() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    let mut size = Vec2::default();
    for _frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "Panel",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.button("Pulsar");
        ctx.end_window();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.show_metrics_window(None);
        size = ctx
            .last_window()
            .map(|window| window.size)
            .unwrap_or_default();
        ctx.end_frame();
    }
    assert!(
        size.x > 0.0 && size.y > 0.0,
        "the window settled on {size:?}"
    );
    // It is more than the five lines of numbers: the Tools and Windows trees add to it.
    assert!(size.y > ctx.get_font_size() * 5.0, "{} tall", size.y);
}
