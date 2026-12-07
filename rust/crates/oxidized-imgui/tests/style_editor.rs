//! `ShowStyleEditor`: the window opens, edits the sizes it shows, and the saved copy is what Revert
//! puts back.
//!
//! What it leaves out against the reference (the `Colors` tab with its `ColorEdit4` and `Export`, the
//! font atlas tree, and the style fields the crate does not hold) is said in the method's doc.

use oxidized_imgui::{Context, Vec2};

#[test]
fn the_style_editor_opens_and_the_saved_copy_is_the_one_revert_restores() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    let mut name = String::new();
    let mut size = Vec2::default();
    for _frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.set_next_window_pos(Vec2 { x: 16.0, y: 16.0 });
        ctx.show_style_editor(std::ptr::null_mut());
        let window = ctx.last_window().expect("the style editor closed");
        name = window.name.clone();
        size = window.size;
        ctx.end_frame();
    }
    assert_eq!(name, "Dear ImGui Style Editor");
    assert!(size.x > 0.0 && size.y > 0.0, "it settled on {size:?}");

    // The saved copy is a clone: editing the live style does not touch it, and putting it back restores
    // the values.
    let before = ctx.style().window_padding;
    ctx.style_mut().window_padding = Vec2 { x: 3.0, y: 3.0 };
    assert_eq!(ctx.style().window_padding, Vec2 { x: 3.0, y: 3.0 });
    ctx.revert_style_to_saved();
    assert_eq!(
        ctx.style().window_padding,
        before,
        "revert restores the saved copy"
    );
}
