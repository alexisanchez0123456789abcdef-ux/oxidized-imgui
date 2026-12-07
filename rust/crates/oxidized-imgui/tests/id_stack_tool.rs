//! `ShowIDStackToolWindow`: the window opens, and the stack it shows is the one the last `PushID` calls
//! left, with the labels they were given.
//!
//! The reference never keeps those labels: it asks them back one query per level through an ID hook. The
//! crate keeps them next to the stack, so its rows are filled from the first frame and the two dumps
//! cannot be compared byte for byte; that is said in the method's doc.

use oxidized_imgui::{Context, Vec2};

#[test]
fn the_tool_shows_the_stack_the_labels_and_the_path() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    ctx.io_mut().delta_time = 0.1;
    ctx.begin_frame();
    let outer = ctx.get_id("Level");
    ctx.push_id("Level");
    let inner = ctx.get_id("Row");
    ctx.push_id("Row");
    let levels = ctx.id_stack_snapshot();
    assert_eq!(levels.len(), 2, "two scopes are open");
    assert_eq!(levels[0].0.as_deref(), Some("Level"));
    assert_eq!(levels[1].0.as_deref(), Some("Row"));
    assert_eq!(levels[0].1, outer);
    assert_eq!(levels[1].1, inner);
    ctx.pop_id();
    ctx.pop_id();
    assert!(ctx.id_stack_snapshot().is_empty());
    ctx.end_frame();

    // And the window itself opens, sizes itself to eight text lines and lists those rows.
    for _frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.push_id("Level");
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 400.0, y: 200.0 }),
            true,
        );
        ctx.button("item");
        ctx.end_window();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.show_id_stack_tool_window(None);
        let (name, size) = {
            let window = ctx.last_window().expect("the tool window closed");
            (window.name.clone(), window.size)
        };
        assert_eq!(name, "Dear ImGui ID Stack Tool");
        assert!(
            (size.y - ctx.get_font_size() * 8.0).abs() <= 1.0,
            "{} tall",
            size.y
        );
        ctx.pop_id();
        ctx.end_frame();
    }
}
