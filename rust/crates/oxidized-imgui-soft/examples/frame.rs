//! Draws one frame into a buffer, which is what a window does with it.
//!
//! Run with `cargo run -p oxidized-imgui-soft --example frame`. It writes a PPM next to the current
//! directory so the result can be looked at without a display.

use oxidized_imgui::{Context, Vec2};
use oxidized_imgui_soft::{Rasterizer, Texture};

fn main() {
    let mut ctx = Context::new();

    // One frame: the port draws into its own list, not into a window's.
    ctx.begin_frame();
    ctx.set_next_window_flags(oxidized_imgui::WindowFlags::NO_MOVE);
    ctx.begin_window_ex(
        "Hola",
        Some(Vec2 { x: 16.0, y: 16.0 }),
        Some(Vec2 { x: 288.0, y: 168.0 }),
        true,
    );
    ctx.text("Oxidized-ImGui");
    ctx.button("Pulsar");
    ctx.drag_float("Valor", &mut 1.0f32, 0.01, 0.0, 10.0);
    ctx.end_window();

    // The frame's draw list, rasterized into 320x200 pixels.
    let list = ctx.draw_list();
    let mut target = Rasterizer::new(320, 200);
    target.clear(0xFF20_2020);
    target.render(
        list.vertices(),
        list.indices(),
        &list.cmd_buffer,
        &Texture::solid(1, 1, 0xFFFF_FFFF),
    );

    // A PPM is the least a picture can be, and it needs no crates.
    let mut ppm = format!("P6\n{} {}\n255\n", target.width(), target.height()).into_bytes();
    for pixel in target.pixels() {
        let [r, g, b, _] = [
            (pixel & 0xFF) as u8,
            ((pixel >> 8) & 0xFF) as u8,
            ((pixel >> 16) & 0xFF) as u8,
            ((pixel >> 24) & 0xFF) as u8,
        ];
        ppm.extend_from_slice(&[r, g, b]);
    }
    let path = std::env::temp_dir().join("oxidized-imgui-frame.ppm");
    std::fs::write(&path, &ppm).expect("write the frame");
    println!(
        "{}x{} at {} ({} vertices)",
        target.width(),
        target.height(),
        path.display(),
        list.vertices().len()
    );
}
