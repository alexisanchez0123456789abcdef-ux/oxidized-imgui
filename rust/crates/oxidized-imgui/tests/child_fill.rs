//! A child asked for with a zero size fills what is left of its host, which is what
//! `BeginChild("##log", ImVec2(0, 0))` relies on. Without the rule the child collapses to nothing.

use oxidized_imgui::{Context, Vec2};

#[test]
fn a_zero_sized_child_fills_the_region_left() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    ctx.io_mut().delta_time = 0.1;
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        true,
    );
    ctx.text("a line");
    let avail = ctx.get_content_region_avail();
    ctx.begin_child("##log", Vec2 { x: 0.0, y: 0.0 }, true);
    let (pos, size) = {
        let child = ctx.window();
        (child.pos, child.size)
    };
    // The child starts where the cursor was and takes the whole region that was left.
    assert!(
        size.x > 0.0 && size.y > 0.0,
        "the child collapsed: {size:?}"
    );
    assert!(
        (size.y - avail.y).abs() <= 1.0,
        "the child took {size:?} of an available {avail:?}"
    );
    assert!(pos.y >= 60.0);
    ctx.end_child();
    ctx.end_window();
    ctx.end_frame();
}
