//! A window backend for Oxidized-ImGui: `winit` for the window and `softbuffer` for the pixels.
//!
//! The crate was missing this last step. `oxidized-imgui` produces the draw lists and
//! `oxidized-imgui-soft` turns them into pixels, so a backend only has to do three things: open a
//! window, keep the input the crate reads, and copy the pixels out. That is what this does.
//!
//! What it is: one window, resizable, with mouse, keyboard and wheel input forwarded, redrawing on
//! every event. What it is not: multiple windows or viewports, HiDPI scaling beyond what `winit`
//! reports, clipboard, IME, or a frame limiter. Each of those is a piece of work on its own and none
//! of them is pretended here.
//!
//! ```no_run
//! use oxidized_imgui::{Context, Vec2};
//!
//! oxidized_imgui_winit::run("Hola", 640, 400, move |ctx| {
//!     ctx.begin_window_ex("Mi ventana", Some(Vec2 { x: 16.0, y: 16.0 }), None, true);
//!     ctx.text("Hola desde Rust");
//!     ctx.end_window();
//! });
//! ```

use std::num::NonZeroU32;
use std::sync::Arc;

use oxidized_imgui::{Context, Vec2};
use oxidized_imgui_soft::{Rasterizer, Texture};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

/// What a frame draws. The context is already inside a frame when this is called.
pub type DrawFrame = dyn FnMut(&mut Context);

/// Opens a window and runs the event loop until it closes.
///
/// The closure is called once per redraw, between `begin_frame` and `render`, so a caller only
/// writes widgets and never touches the event loop or the pixels.
pub fn run(title: &str, width: u32, height: u32, draw: impl FnMut(&mut Context) + 'static) {
    let event_loop = EventLoop::new().expect("an event loop");
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App {
        title: title.to_string(),
        width,
        height,
        window: None,
        surface: None,
        rasterizer: Rasterizer::new(width as usize, height as usize),
        texture: Texture::solid(1, 1, 0xFFFF_FFFF),
        ctx: Context::new(),
        draw: Box::new(draw),
        mouse: Vec2 { x: 0.0, y: 0.0 },
    };
    event_loop.run_app(&mut app).expect("the event loop ran");
}

struct App {
    title: String,
    width: u32,
    height: u32,
    window: Option<Arc<Window>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    rasterizer: Rasterizer,
    texture: Texture,
    ctx: Context,
    draw: Box<DrawFrame>,
    mouse: Vec2,
}

impl App {
    /// One whole frame: the closure draws, the rasterizer paints and the surface is presented.
    fn redraw(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let Some(surface) = self.surface.as_mut() else {
            return;
        };

        // The input the crate reads lives in its own io, so it is copied in before the frame.
        let size = window.inner_size();
        self.ctx.io_mut().display_size = Vec2 {
            x: size.width as f32,
            y: size.height as f32,
        };
        self.ctx.io_mut().mouse_pos = Some(self.mouse);

        self.ctx.begin_frame();
        (self.draw)(&mut self.ctx);

        // Every list of the frame, in submission order, painted into the same target.
        self.rasterizer.clear(0xFF1E_1E1E);
        for (_, list) in self.ctx.render() {
            self.rasterizer.render(
                list.vertices(),
                list.indices(),
                &list.cmd_buffer,
                &self.texture,
            );
        }

        let mut buffer = surface.buffer_mut().expect("a surface buffer");
        for (destination, source) in buffer.iter_mut().zip(self.rasterizer.pixels()) {
            // `softbuffer` wants `0x00RRGGBB` and the crate packs `0xAABBGGRR`.
            let red = source & 0xFF;
            let green = (source >> 8) & 0xFF;
            let blue = (source >> 16) & 0xFF;
            *destination = blue << 16 | green << 8 | red;
        }
        buffer.present().expect("the frame was presented");
        window.request_redraw();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(self.title.clone())
            .with_inner_size(winit::dpi::LogicalSize::new(self.width, self.height));
        let window = Arc::new(event_loop.create_window(attributes).expect("a window"));
        let context = softbuffer::Context::new(window.clone()).expect("a softbuffer context");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("a surface");
        self.window = Some(window);
        self.surface = Some(surface);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    if let Some(surface) = self.surface.as_mut() {
                        let _ = surface.resize(width, height);
                    }
                    self.rasterizer = Rasterizer::new(size.width as usize, size.height as usize);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = Vec2 {
                    x: position.x as f32,
                    y: position.y as f32,
                };
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let index = match button {
                    MouseButton::Left => 0usize,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                    _ => return,
                };
                let down = state == ElementState::Pressed;
                let previous = self.ctx.io().mouse_down[index];
                self.ctx.io_mut().mouse_down[index] = down;
                self.ctx.io_mut().mouse_clicked[index] = down && !previous;
                self.ctx.io_mut().mouse_released[index] = !down && previous;
                self.redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.ctx.io_mut().mouse_wheel = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 40.0,
                };
                self.redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // Only the escape key does something, and it closes the window: the crate has no
                // keyboard navigation, so character input has nothing to feed yet.
                if event.logical_key == Key::Named(NamedKey::Escape)
                    && event.state == ElementState::Pressed
                {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }
}
