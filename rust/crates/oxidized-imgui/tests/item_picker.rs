//! `DebugStartItemPicker`: the picker follows the item the mouse was over when the last frame ended,
//! and a click on it records its id and stops.
//!
//! The tooltip it draws has no reference golden yet: the reference aborts part-way through the click
//! frame (it expects a debugger hook there) and the crate's tooltip is measured on its first frame, so
//! the two dumps do not line up. The scenario `item_picker` and `item_picker_dump()` are in place but
//! deliberately not registered; this test pins the picking itself.

use oxidized_imgui::{Context, Vec2};

fn frame(ctx: &mut Context, mouse: Vec2, down: bool) -> u32 {
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(mouse);
    ctx.io_mut().mouse_down[0] = down;
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 16.0, y: 16.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        true,
    );
    ctx.button("Pick me");
    let id = ctx.last_item_id();
    ctx.end_window();
    ctx.end_frame();
    id
}

#[test]
fn a_click_on_the_hovered_item_records_its_id_and_stops_the_picker() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.debug_start_item_picker();
    assert!(ctx.debug_item_picker_active(), "the picker starts");

    // Frame 0 hovers the button, and the picker only sees who was hovered when the frame ended, so the
    // press has to come later.
    let over_button = Vec2 { x: 30.0, y: 30.0 };
    let id = frame(&mut ctx, over_button, false);
    assert_ne!(id, 0, "the button has an id");
    assert_eq!(ctx.debug_item_picker_break_id(), 0, "nothing picked yet");

    frame(&mut ctx, over_button, false);
    // The second frame's picker saw the hover from the first one, and now the press picks it.
    frame(&mut ctx, over_button, true);
    assert_eq!(
        ctx.debug_item_picker_break_id(),
        id,
        "the clicked item is the one recorded"
    );
    assert!(!ctx.debug_item_picker_active(), "picking stops the picker");
}

#[test]
fn escape_aborts_without_picking_anything() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.debug_start_item_picker();
    frame(&mut ctx, Vec2 { x: 0.0, y: 0.0 }, false);
    // `add_key_event` is what a platform backend would push; Escape then reaches the picker.
    ctx.io_mut()
        .add_key_event(oxidized_imgui::Key::Escape, true);
    frame(&mut ctx, Vec2 { x: 0.0, y: 0.0 }, false);
    assert!(!ctx.debug_item_picker_active(), "Escape aborts the picker");
    assert_eq!(ctx.debug_item_picker_break_id(), 0, "nothing was picked");
}
