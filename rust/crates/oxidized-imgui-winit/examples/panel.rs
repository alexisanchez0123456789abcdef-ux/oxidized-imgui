//! The windowed example: a real `winit` window with a few widgets in it, which is what a screenshot
//! can be taken of.
//!
//! It is called `panel` and not `hello` on purpose: `oxidized-imgui` has an example called `hello`
//! that writes a PNG without opening a window, and two examples with the same name collide in the
//! build (cargo keeps one and drops the other, which is how the windowed one disappeared).
//!
//! Run with `cargo run -p oxidized-imgui-winit --example panel`. It needs a display; on a machine
//! without one it fails at the window creation step, which is `winit` doing its job.

use oxidized_imgui::{Context, Vec2};

fn main() {
    // The state the widgets write to lives outside the closure, so it survives between frames.
    let mut clicked = 0u32;
    let mut value = 2.5f32;
    let mut label = String::from("escribe aqui");

    oxidized_imgui_winit::run("Oxidized-ImGui", 640, 420, move |ctx: &mut Context| {
        ctx.begin_window_ex(
            "Panel",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 400.0, y: 300.0 }),
            true,
        );
        ctx.text("Oxidized-ImGui, en Rust puro");
        ctx.separator();
        if ctx.button("Pulsar") {
            clicked += 1;
        }
        ctx.text(&format!("pulsado {clicked} veces"));
        ctx.drag_float("Valor", &mut value, 0.01, 0.0, 10.0);
        ctx.slider_float("Deslizador", &mut value, 0.0, 10.0, 200.0);
        ctx.input_text("Texto", &mut label);
        ctx.text(&label);
        ctx.end_window();
    });
}
