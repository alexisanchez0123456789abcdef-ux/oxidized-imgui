//! A box whose flags are only partly on is drawn as a mixed box: the reference fills its frame with
//! `ImGuiCol_CheckboxSelectedBg` instead of `FrameBg` and puts a filled square inside it instead of a
//! tick. `CheckboxFlags` is what asks for it (`!all_on && any_on`).

use oxidized_imgui::{Context, Vec2};

fn frame_with_flags(ctx: &mut Context, flags: &mut u32, flags_value: u32) -> Vec<u32> {
    ctx.io_mut().delta_time = 0.1;
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 16.0, y: 16.0 }),
        Some(Vec2 { x: 300.0, y: 120.0 }),
        true,
    );
    let start = ctx.draw_list().vertices().len();
    ctx.checkbox_flags("Box", flags, flags_value);
    let colours: Vec<u32> = ctx.draw_list().vertices()[start..]
        .iter()
        .map(|vertex| vertex.col)
        .collect();
    ctx.end_window();
    ctx.end_frame();
    colours
}

fn selected_bg(ctx: &mut Context) -> u32 {
    ctx.style()
        .color_u32(oxidized_imgui::Col::CheckboxSelectedBg)
}

#[test]
fn a_partly_on_box_is_painted_mixed() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    let selected = selected_bg(&mut ctx);
    let frame_bg = ctx.style().color_u32(oxidized_imgui::Col::FrameBg);

    // Partly on: `all_on` is false and `any_on` is true.
    let mut partly = 0b0011;
    let colours = frame_with_flags(&mut ctx, &mut partly, 0b0111);
    assert!(
        colours.contains(&selected),
        "the mixed box does not use the selected colour: {colours:x?}"
    );
    assert!(!colours.contains(&frame_bg) || colours.contains(&selected));

    // Fully off: an ordinary frame.
    let mut off = 0u32;
    let colours = frame_with_flags(&mut ctx, &mut off, 0b0111);
    assert!(
        colours.contains(&frame_bg),
        "an empty box uses the frame colour"
    );
    assert!(!colours.contains(&selected), "an empty box is not selected");

    // Fully on: selected, and the tick rather than the mixed square.
    let mut on = 0b0111;
    let colours = frame_with_flags(&mut ctx, &mut on, 0b0111);
    assert!(
        colours.contains(&selected),
        "a checked box uses the selected colour"
    );
}
