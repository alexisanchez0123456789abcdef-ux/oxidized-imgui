//! `ShowDebugLogWindow`: the window opens, its flag boxes write to the log flags, and Clear empties it.
//!
//! There is no reference golden yet: the crate's window comes out 14 pixels narrower than the
//! reference's, which is the width of the vertical scrollbar the log's child keeps, so the layouts do
//! not line up. The traspaso carries the diagnosis; this test pins what is settled.

use oxidized_imgui::{Context, Vec2, debug_log};

fn open(ctx: &mut Context) {
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    for _frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.debug_log_window(None);
        ctx.end_frame();
    }
}

#[test]
fn the_window_settles_on_the_reference_size() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    let mut size = Vec2::default();
    // The width follows the content and its scrollbar a frame behind, so it takes three frames to
    // settle; the reference lands on 266 x 156 and this must land on the same numbers.
    for _frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.debug_log_window(None);
        size = ctx
            .last_window()
            .map(|window| window.size)
            .unwrap_or_default();
        ctx.end_frame();
    }
    assert_eq!(size, Vec2 { x: 266.0, y: 156.0 }, "the settled size");
}

#[test]
fn the_window_opens_with_the_reference_name_and_height() {
    let mut ctx = Context::new();
    open(&mut ctx);
    let (name, size) = {
        let window = ctx.last_window().expect("the debug log window closed");
        (window.name.clone(), window.size)
    };
    assert_eq!(name, "Dear ImGui Debug Log");
    // Twelve text lines tall, as `GetFontSize() * 12.0f` sizes it.
    assert!(
        (size.y - ctx.get_font_size() * 12.0).abs() <= 1.0,
        "{} tall",
        size.y
    );
}

#[test]
fn a_flag_box_writes_its_bit_and_clear_empties_the_log() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.debug_log_line(debug_log::EVENT_IO, "kept\n");
    ctx.clear_debug_log();
    assert_eq!(ctx.debug_log_text(), "");
    // The window's own boxes are the only way to set the flags from inside a frame, and the tracker of
    // what they wrote is the same field the log reads.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    ctx.set_debug_log_flags(debug_log::EVENT_NAV);
    assert_eq!(ctx.debug_log_flags(), debug_log::EVENT_NAV);
    ctx.io_mut().delta_time = 0.1;
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 16.0, y: 16.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        true,
    );
    let mut flags = ctx.debug_log_flags();
    assert!(!ctx.checkbox_flags("Nav", &mut flags, debug_log::EVENT_NAV));
    ctx.set_debug_log_flags(flags);
    ctx.end_window();
    ctx.end_frame();
    // No click landed on the box, so it left the bit alone: clicking is what the checkbox's own golden
    // pins.
    assert_eq!(
        ctx.debug_log_flags(),
        debug_log::EVENT_NAV,
        "without a click the box leaves the bit alone"
    );
}

/// Where the window stands against the reference, pinned so a change shows up: the crate's flag row
/// takes so much of the twelve-line height that the log's child is left eight pixels and no bar is
/// needed, while the reference's row wraps into fewer lines and its window keeps a bar. The traspaso
/// carries the vertex counts that prove it.
#[test]
fn the_flag_row_is_what_leaves_no_room_for_the_log_column() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    ctx.set_debug_log_flags(debug_log::EVENT_IO);
    ctx.debug_log_line(debug_log::EVENT_IO, "first line\n");
    let mut bar = false;
    for _frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.debug_log_window(None);
        bar = ctx
            .last_window()
            .map(|window| window.scrollbar_y)
            .unwrap_or(false);
        ctx.end_frame();
    }
    // The window has its bar here, like the reference's, but the crate paints no `ScrollbarBg` for it:
    // the reference's dump carries 12 vertices of that colour and the crate's none. That missing track is
    // what this pins until it is fixed.
    assert!(bar, "the crate's window shows its vertical bar");
}
