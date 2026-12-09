//! A window backend for Oxidized-ImGui: `winit` for the window and `softbuffer` for the pixels.
//!
//! `oxidized-imgui` produces the draw lists and `oxidized-imgui-soft` turns them into pixels, so a
//! backend only has to do three things: open a window, keep the input the crate reads, and copy the
//! pixels out. That is what this does.
//!
//! What it is: one window, resizable, a frame every sixtieth of a second, with mouse, wheel and
//! keyboard forwarded through the same queue the reference's platform backends fill. What it is not:
//! multiple windows or viewports, per-monitor DPI scaling beyond what `winit` reports, clipboard
//! text, IME, gamepads, or a second window. Each of those is a piece of work on its own and none of
//! them is pretended here.
//!
//! Three details are worth knowing before changing it, because each one was a visible defect the
//! first time the window was opened on a real screen:
//!
//! - `softbuffer` wants `0x00RRGGBB` and the crate packs `0xAABBGGRR`, so the channel order has to be
//!   swapped on the way out. Getting that backwards paints every blue title bar red.
//! - The crate paints untextured geometry with `TexUvWhitePixel`, which is a constant of the
//!   *reference's* atlas. This backend builds its own atlas, reserves an opaque white texel in it and
//!   rewrites those coordinates on the way to the rasterizer; without that every filled rectangle
//!   samples whatever the packer happened to put at that texel.
//! - The rasterizer needs the font atlas as a texture. A one-by-one white texture draws shapes fine
//!   and turns every glyph into a solid block.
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
use std::time::{Duration, Instant};

use oxidized_imgui::draw_list::DEFAULT_WHITE_UV;
use oxidized_imgui::font_atlas::build_atlas;
use oxidized_imgui::io::{Key, MouseCursor};
use oxidized_imgui::{Context, Font, Vec2};
use oxidized_imgui_soft::{Rasterizer, Texture};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::window::{CursorIcon, Window, WindowId};

/// The font the atlas is baked from: the ProggyClean the reference ships as its default font, embedded
/// so a binary built from this crate runs without the repository next to it.
const FONT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../misc/fonts/ProggyClean.ttf"
));

/// The size the glyphs are rasterized at, which is the size the reference's default font is baked at.
const FONT_SIZE: f32 = 13.0;
/// The ascent the layout uses for that size.
const FONT_ASCENT: f32 = 10.0;
/// The descent the layout uses for that size (negative, as the reference keeps it).
const FONT_DESCENT: f32 = -4.0;
/// The atlas is square and large enough for printable ASCII plus Latin-1 at 13 pixels.
const ATLAS_SIZE: usize = 512;

/// What the window is cleared to before the frame is painted: `0xAABBGGRR`, the crate's order.
const BACKGROUND: u32 = 0xFF1E_1E1E;

/// The gap between frames, which is the frame limiter: sixty frames a second.
const FRAME_TIME: Duration = Duration::from_micros(16_667);

/// What a frame draws. The context is already inside a frame when this is called.
pub type DrawFrame = dyn FnMut(&mut Context);

/// Opens a window and runs the event loop until it closes.
///
/// The closure is called once per frame, between `begin_frame` and `render`, so a caller only writes
/// widgets and never touches the event loop or the pixels. The window closes with the close button, or
/// with `Escape` while no item holds the keyboard.
/// `0xAABBGGRR` (the crate's packing) to `0x00RRGGBB` (what `softbuffer` wants).
fn pack(source: u32) -> u32 {
    let red = source & 0xFF;
    let green = (source >> 8) & 0xFF;
    let blue = (source >> 16) & 0xFF;
    (red << 16) | (green << 8) | blue
}

/// Copy the rasterized frame into the surface's buffer, one row at a time.
///
/// The two are not always the same width: `softbuffer` hands back a buffer for the window's physical
/// size, and the rasterizer is only recreated when the resize event arrives, so for a frame the frame
/// can be narrower (or wider) than the surface. Copying the buffer as one flat run of pixels then
/// shifts every row by the difference, and the rows wrap around the edges -- which is the loose
/// letters that used to show at the window's borders. Rows are matched here, and everything the frame
/// does not cover is the background.
fn copy_frame(
    surface: &mut [u32],
    frame: &[u32],
    surface_width: usize,
    surface_height: usize,
    frame_width: usize,
    frame_height: usize,
) {
    for y in 0..surface_height {
        for x in 0..surface_width {
            let Some(destination) = surface.get_mut(y * surface_width + x) else {
                return;
            };
            let source = if x < frame_width && y < frame_height {
                frame
                    .get(y * frame_width + x)
                    .copied()
                    .unwrap_or(BACKGROUND)
            } else {
                BACKGROUND
            };
            *destination = pack(source);
        }
    }
}

pub fn run(title: &str, width: u32, height: u32, draw: impl FnMut(&mut Context) + 'static) {
    let event_loop = EventLoop::new().expect("an event loop");
    event_loop.set_control_flow(ControlFlow::Wait);

    let (texture, white_uv, font) = font_texture();
    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let now = Instant::now();
    let mut app = App {
        title: title.to_string(),
        width,
        height,
        window: None,
        surface: None,
        rasterizer: Rasterizer::new(width as usize, height as usize),
        texture,
        white_uv,
        ctx,
        draw: Box::new(draw),
        last_frame: now,
        next_frame: now,
        cursor: None,
        buttons: [false; 5],
        held: Vec::new(),
        animate: false,
        dirty: false,
    };
    event_loop.run_app(&mut app).expect("the event loop ran");
}

/// The atlas as a texture the rasterizer can sample, the coordinate of its white texel, and the font
/// the layout measures with.
///
/// The three have to come from the same atlas: the glyph quads carry the atlas's coordinates, so a
/// texture built from a different bake would draw the wrong part of the wrong glyph.
fn font_texture() -> (Texture, Vec2, Font) {
    let codepoints: Vec<u32> = (0x20u32..=0x7E).chain(0xA0..=0xFF).collect();
    let atlas = build_atlas(FONT, &codepoints, FONT_SIZE, ATLAS_SIZE, ATLAS_SIZE, 1)
        .expect("the embedded ProggyClean is a valid font");
    // The atlas stores coverage in one byte, and the rasterizer samples RGBA and modulates it by the
    // vertex colour: white with the coverage in the alpha is what text wants.
    let pixels: Vec<u32> = atlas
        .texture
        .pixels()
        .iter()
        .map(|&coverage| ((coverage as u32) << 24) | 0x00FF_FFFF)
        .collect();
    let texture = Texture {
        width: atlas.texture.width(),
        height: atlas.texture.height(),
        pixels,
    };
    let white_uv = Vec2 {
        x: atlas.white_uv[0],
        y: atlas.white_uv[1],
    };
    let font = Font::from_atlas(&atlas, FONT_ASCENT, FONT_DESCENT);
    (texture, white_uv, font)
}

/// The state of the window: the platform handles, the pixels and the input the crate has not consumed
/// yet.
struct App {
    title: String,
    width: u32,
    height: u32,
    window: Option<Arc<Window>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    rasterizer: Rasterizer,
    texture: Texture,
    white_uv: Vec2,
    ctx: Context,
    draw: Box<DrawFrame>,
    last_frame: Instant,
    next_frame: Instant,
    /// The cursor last handed to the window, so it is only set when it changes.
    cursor: Option<CursorIcon>,
    /// The buttons the backend has told the crate about, which is what a lost focus has to release.
    buttons: [bool; 5],
    /// The keys the backend has told the crate are down, for the same reason.
    held: Vec<Key>,
    /// Whether the last frame asked for another one straight away: a text caret blinking or an item
    /// being dragged needs sixty frames a second, an idle window needs none.
    animate: bool,
    /// Whether input arrived since the last frame, which is a reason to draw one more.
    dirty: bool,
}

impl App {
    /// One whole frame: the input the events queued is applied, the closure draws, the rasterizer paints
    /// and the surface is presented.
    fn frame(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let Some(surface) = self.surface.as_mut() else {
            return;
        };

        // Real time, not a fixed step: the crate's animations, its double-click window and the caret
        // blink all read `DeltaTime`. A long stall is clamped so a frame does not jump a second.
        let now = Instant::now();
        let delta_time = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        self.next_frame = now + FRAME_TIME;

        let size = window.inner_size();
        self.ctx.io_mut().display_size = Vec2 {
            x: size.width as f32,
            y: size.height as f32,
        };
        self.ctx.io_mut().delta_time = delta_time;

        self.ctx.begin_frame();
        (self.draw)(&mut self.ctx);
        // `ImGui::EndFrame`: the windows' measured sizes and the list of windows that existed go into
        // the state the next frame reads. Without it nothing is ever hovered and no click reaches a
        // widget, which is not a subtle failure: the frame draws and the interface is inert.
        self.ctx.end_frame();
        let lists = self.ctx.render();

        self.rasterizer.clear(BACKGROUND);
        for (_, list) in &lists {
            // The draw list paints untextured geometry with the reference atlas's white pixel; this
            // atlas has its own, and this is where one becomes the other.
            let mut vertices = list.vertices().to_vec();
            for vertex in &mut vertices {
                if vertex.uv == DEFAULT_WHITE_UV {
                    vertex.uv = self.white_uv;
                }
            }
            self.rasterizer
                .render(&vertices, list.indices(), &list.cmd_buffer, &self.texture);
        }

        let Ok(mut buffer) = surface.buffer_mut() else {
            return;
        };
        copy_frame(
            &mut buffer,
            self.rasterizer.pixels(),
            size.width as usize,
            size.height as usize,
            self.rasterizer.width(),
            self.rasterizer.height(),
        );
        let _ = buffer.present();

        self.update_cursor();
        let io = self.ctx.io();
        // What has to keep moving: the caret of an active text field, and any item being held (a
        // slider or a window being dragged). Everything else only needs a frame when something
        // happens, which is what keeps an idle window off the CPU.
        self.animate = io.want_text_input || io.want_capture_keyboard;
        self.dirty = false;
    }

    /// Makes the surface and the rasterizer follow a new window size.
    fn resize(&mut self, width: u32, height: u32) {
        let (Some(width), Some(height)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            // A zero-sized window has nothing to paint; it keeps its surface until it comes back.
            return;
        };
        if let Some(surface) = self.surface.as_mut() {
            let _ = surface.resize(width, height);
        }
        self.rasterizer = Rasterizer::new(width.get() as usize, height.get() as usize);
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    /// Applies one key event: the key itself, and the text it produced when it is a press.
    fn key(&mut self, event: &KeyEvent) {
        let PhysicalKey::Code(code) = event.physical_key else {
            return;
        };
        let Some(key) = key_from(code) else {
            return;
        };
        let down = event.state == ElementState::Pressed;
        if down {
            if !self.held.contains(&key) {
                self.held.push(key);
            }
        } else {
            self.held.retain(|held| *held != key);
        }
        self.ctx.io_mut().add_key_event(key, down);
        let Some(text) = &event.text else {
            return;
        };
        if !down {
            return;
        }
        // `text` also carries what a key stands for rather than types: Enter is "\r", Tab "\t" and
        // Backspace "\u{8}". The reference's backend filters those out and lets the key events drive
        // editing, so only real text reaches the character queue.
        let printable: String = text
            .chars()
            .filter(|character| !character.is_control())
            .collect();
        if !printable.is_empty() {
            self.ctx.io_mut().add_input_characters_utf8(&printable);
        }
    }

    /// Turns the modifier state into the four keys the crate derives `io.KeyCtrl` and friends from.
    fn modifiers(&mut self, state: ModifiersState) {
        let modifiers = [
            (Key::ModCtrl, state.control_key()),
            (Key::ModShift, state.shift_key()),
            (Key::ModAlt, state.alt_key()),
            (Key::ModSuper, state.super_key()),
        ];
        for (key, down) in modifiers {
            self.ctx.io_mut().add_key_event(key, down);
            match (down, self.held.contains(&key)) {
                (true, false) => self.held.push(key),
                (false, true) => self.held.retain(|held| *held != key),
                _ => {}
            }
        }
    }

    /// Releases every button and key still held, which is what a window that loses focus has to do.
    ///
    /// The crate does not model `io.AppFocusLost` (there is no such field to set), so without this a
    /// button held while the window loses focus would stay held forever and the interface would think
    /// the user is still dragging.
    fn release_all(&mut self) {
        let buttons = self.buttons;
        for (index, down) in buttons.iter().enumerate() {
            if *down {
                self.ctx.io_mut().add_mouse_button(index, false);
                self.buttons[index] = false;
            }
        }
        let held = std::mem::take(&mut self.held);
        for key in held {
            self.ctx.io_mut().add_key_event(key, false);
        }
    }

    /// Shows the cursor the crate asked for, and only touches the window when it changes.
    fn update_cursor(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let wanted = cursor_icon(self.ctx.io().mouse_cursor);
        if self.cursor == Some(wanted) {
            return;
        }
        window.set_cursor(wanted);
        self.cursor = Some(wanted);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(self.width, self.height));
        let window = Arc::new(event_loop.create_window(attributes).expect("a window"));
        let context = softbuffer::Context::new(window.clone()).expect("a softbuffer context");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("a surface");
        self.window = Some(window.clone());
        self.surface = Some(surface);
        // A window that is never asked to redraw stays blank until the first event arrives.
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Input is a reason to draw a frame: the widgets under the pointer answer it. The redraw
        // request itself is not, or every frame would ask for the next one.
        if !matches!(event, WindowEvent::RedrawRequested) {
            self.dirty = true;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.resize(size.width, size.height),
            WindowEvent::CursorMoved { position, .. } => {
                // The queue applies at most one move per frame, which is what trickling means and what
                // keeps a fast mouse from skipping the geometry the frame is about to draw.
                self.ctx
                    .io_mut()
                    .add_mouse_pos(position.x as f32, position.y as f32);
            }
            WindowEvent::CursorLeft { .. } => {
                // The reference reports whether the mouse is valid at all; here `None` is that. Without
                // it the last position stays current and the item under it keeps the hover after the
                // pointer has left the window. It goes through the queue like every other move, so the
                // frame that reads it sees it in the order the window delivered it.
                self.ctx.io_mut().add_mouse_pos_unknown();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let index = match button {
                    MouseButton::Left => 0usize,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                    MouseButton::Back => 3,
                    MouseButton::Forward => 4,
                    MouseButton::Other(_) => return,
                };
                let down = state == ElementState::Pressed;
                self.buttons[index] = down;
                self.ctx.io_mut().add_mouse_button(index, down);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                // A line is a notch of the wheel; a pixel delta is what a precision touchpad sends, and
                // forty pixels to a line is the ratio the reference's backends use.
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 40.0,
                };
                self.ctx.io_mut().add_mouse_wheel(0.0, lines);
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers(modifiers.state()),
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed
                    && event.physical_key == PhysicalKey::Code(KeyCode::Escape)
                    && !self.ctx.io().want_capture_keyboard
                {
                    // Escape closes the window unless an item has the keyboard, so it can still cancel
                    // an edit. The key event is forwarded first: the frame that runs afterwards is the
                    // one the item reads it in.
                    self.key(&event);
                    event_loop.exit();
                    return;
                }
                self.key(&event);
            }
            WindowEvent::Focused(false) => self.release_all(),
            WindowEvent::RedrawRequested => self.frame(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // The frame limiter, and why there is no busy loop: waiting until a deadline lets the process
        // sleep between frames instead of spinning on `request_redraw`. When nothing animates and no
        // input has arrived the control flow is a plain `Wait`, so an idle window costs nothing.
        if !self.animate && !self.dirty {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        let now = Instant::now();
        if now >= self.next_frame {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
            self.next_frame = now + FRAME_TIME;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }
}

/// The crate's `ImGuiMouseCursor` as the window system's cursor.
fn cursor_icon(cursor: MouseCursor) -> CursorIcon {
    match cursor {
        MouseCursor::Arrow => CursorIcon::Default,
        MouseCursor::TextInput => CursorIcon::Text,
        MouseCursor::ResizeAll => CursorIcon::Move,
        MouseCursor::ResizeNS => CursorIcon::NsResize,
        MouseCursor::ResizeEW => CursorIcon::EwResize,
        MouseCursor::ResizeNESW => CursorIcon::NeswResize,
        MouseCursor::ResizeNWSE => CursorIcon::NwseResize,
        MouseCursor::Hand => CursorIcon::Grab,
        MouseCursor::NotAllowed => CursorIcon::NotAllowed,
    }
}

/// A physical key as the crate names it.
///
/// The physical key is what is mapped, not the label on it: the reference keys are positions, so `A`
/// is the key where a US keyboard has its `A`, whatever the layout says. Keys the crate does not model
/// -- the media keys, the browser keys that are not the two back and forward ones, `Fn` -- are dropped.
fn key_from(code: KeyCode) -> Option<Key> {
    let key = match code {
        KeyCode::Backquote => Key::GraveAccent,
        KeyCode::Backslash => Key::Backslash,
        KeyCode::BracketLeft => Key::LeftBracket,
        KeyCode::BracketRight => Key::RightBracket,
        KeyCode::Comma => Key::Comma,
        KeyCode::Equal => Key::Equal,
        KeyCode::IntlBackslash => Key::Oem102,
        KeyCode::Minus => Key::Minus,
        KeyCode::Period => Key::Period,
        KeyCode::Quote => Key::Apostrophe,
        KeyCode::Semicolon => Key::Semicolon,
        KeyCode::Slash => Key::Slash,
        KeyCode::Digit0 => Key::Key0,
        KeyCode::Digit1 => Key::Key1,
        KeyCode::Digit2 => Key::Key2,
        KeyCode::Digit3 => Key::Key3,
        KeyCode::Digit4 => Key::Key4,
        KeyCode::Digit5 => Key::Key5,
        KeyCode::Digit6 => Key::Key6,
        KeyCode::Digit7 => Key::Key7,
        KeyCode::Digit8 => Key::Key8,
        KeyCode::Digit9 => Key::Key9,
        KeyCode::KeyA => Key::A,
        KeyCode::KeyB => Key::B,
        KeyCode::KeyC => Key::C,
        KeyCode::KeyD => Key::D,
        KeyCode::KeyE => Key::E,
        KeyCode::KeyF => Key::F,
        KeyCode::KeyG => Key::G,
        KeyCode::KeyH => Key::H,
        KeyCode::KeyI => Key::I,
        KeyCode::KeyJ => Key::J,
        KeyCode::KeyK => Key::K,
        KeyCode::KeyL => Key::L,
        KeyCode::KeyM => Key::M,
        KeyCode::KeyN => Key::N,
        KeyCode::KeyO => Key::O,
        KeyCode::KeyP => Key::P,
        KeyCode::KeyQ => Key::Q,
        KeyCode::KeyR => Key::R,
        KeyCode::KeyS => Key::S,
        KeyCode::KeyT => Key::T,
        KeyCode::KeyU => Key::U,
        KeyCode::KeyV => Key::V,
        KeyCode::KeyW => Key::W,
        KeyCode::KeyX => Key::X,
        KeyCode::KeyY => Key::Y,
        KeyCode::KeyZ => Key::Z,
        KeyCode::AltLeft => Key::LeftAlt,
        KeyCode::AltRight => Key::RightAlt,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::CapsLock => Key::CapsLock,
        KeyCode::ContextMenu => Key::Menu,
        KeyCode::ControlLeft => Key::LeftCtrl,
        KeyCode::ControlRight => Key::RightCtrl,
        KeyCode::Enter => Key::Enter,
        KeyCode::ShiftLeft => Key::LeftShift,
        KeyCode::ShiftRight => Key::RightShift,
        KeyCode::Space => Key::Space,
        KeyCode::SuperLeft => Key::LeftSuper,
        KeyCode::SuperRight => Key::RightSuper,
        KeyCode::Tab => Key::Tab,
        KeyCode::Delete => Key::Delete,
        KeyCode::End => Key::End,
        KeyCode::Home => Key::Home,
        KeyCode::Insert => Key::Insert,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::ArrowDown => Key::DownArrow,
        KeyCode::ArrowLeft => Key::LeftArrow,
        KeyCode::ArrowRight => Key::RightArrow,
        KeyCode::ArrowUp => Key::UpArrow,
        KeyCode::NumLock => Key::NumLock,
        KeyCode::Numpad0 => Key::Keypad0,
        KeyCode::Numpad1 => Key::Keypad1,
        KeyCode::Numpad2 => Key::Keypad2,
        KeyCode::Numpad3 => Key::Keypad3,
        KeyCode::Numpad4 => Key::Keypad4,
        KeyCode::Numpad5 => Key::Keypad5,
        KeyCode::Numpad6 => Key::Keypad6,
        KeyCode::Numpad7 => Key::Keypad7,
        KeyCode::Numpad8 => Key::Keypad8,
        KeyCode::Numpad9 => Key::Keypad9,
        KeyCode::NumpadAdd => Key::KeypadAdd,
        KeyCode::NumpadDecimal => Key::KeypadDecimal,
        KeyCode::NumpadDivide => Key::KeypadDivide,
        KeyCode::NumpadEnter => Key::KeypadEnter,
        KeyCode::NumpadEqual => Key::KeypadEqual,
        KeyCode::NumpadMultiply => Key::KeypadMultiply,
        KeyCode::NumpadSubtract => Key::KeypadSubtract,
        KeyCode::Escape => Key::Escape,
        KeyCode::PrintScreen => Key::PrintScreen,
        KeyCode::ScrollLock => Key::ScrollLock,
        KeyCode::Pause => Key::Pause,
        KeyCode::BrowserBack => Key::AppBack,
        KeyCode::BrowserForward => Key::AppForward,
        KeyCode::F1 => Key::F1,
        KeyCode::F2 => Key::F2,
        KeyCode::F3 => Key::F3,
        KeyCode::F4 => Key::F4,
        KeyCode::F5 => Key::F5,
        KeyCode::F6 => Key::F6,
        KeyCode::F7 => Key::F7,
        KeyCode::F8 => Key::F8,
        KeyCode::F9 => Key::F9,
        KeyCode::F10 => Key::F10,
        KeyCode::F11 => Key::F11,
        KeyCode::F12 => Key::F12,
        KeyCode::F13 => Key::F13,
        KeyCode::F14 => Key::F14,
        KeyCode::F15 => Key::F15,
        KeyCode::F16 => Key::F16,
        KeyCode::F17 => Key::F17,
        KeyCode::F18 => Key::F18,
        KeyCode::F19 => Key::F19,
        KeyCode::F20 => Key::F20,
        KeyCode::F21 => Key::F21,
        KeyCode::F22 => Key::F22,
        KeyCode::F23 => Key::F23,
        KeyCode::F24 => Key::F24,
        _ => return None,
    };
    Some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The atlas is built from the embedded font and has the white texel everything untextured samples.
    #[test]
    fn the_embedded_font_builds_a_texture_with_a_white_texel() {
        let (texture, white_uv, font) = font_texture();
        assert_eq!(texture.width, ATLAS_SIZE);
        assert_eq!(texture.height, ATLAS_SIZE);
        let x = (white_uv.x * texture.width as f32) as usize;
        let y = (white_uv.y * texture.height as f32) as usize;
        let pixel = texture.pixels[y * texture.width + x];
        assert_eq!(pixel, 0xFFFF_FFFF, "the white texel is opaque white");
        // And the font measures text with the atlas it came from: every advance is positive.
        assert!(font.advance_of('H', FONT_SIZE) > 0.0);
        // The atlas covers the printable ASCII the widgets label themselves with.
        assert!(font.glyph('H').is_some() && font.glyph('a').is_some());
    }

    /// The keys the backend maps are the ones the crate models, and the physical position is what is
    /// mapped: the letter keys are letters whatever the keyboard layout says.
    #[test]
    fn physical_keys_become_the_crate_keys() {
        assert_eq!(key_from(KeyCode::KeyA), Some(Key::A));
        assert_eq!(key_from(KeyCode::Digit0), Some(Key::Key0));
        assert_eq!(key_from(KeyCode::NumpadEnter), Some(Key::KeypadEnter));
        assert_eq!(key_from(KeyCode::ArrowUp), Some(Key::UpArrow));
        assert_eq!(key_from(KeyCode::ControlLeft), Some(Key::LeftCtrl));
        // A key the crate does not model is dropped instead of being mapped to something else.
        assert_eq!(key_from(KeyCode::MediaPlayPause), None);
    }

    /// Every cursor the crate can ask for has a window-system cursor.
    #[test]
    fn every_cursor_maps() {
        for cursor in [
            MouseCursor::Arrow,
            MouseCursor::TextInput,
            MouseCursor::ResizeAll,
            MouseCursor::ResizeNS,
            MouseCursor::ResizeEW,
            MouseCursor::ResizeNESW,
            MouseCursor::ResizeNWSE,
            MouseCursor::Hand,
            MouseCursor::NotAllowed,
        ] {
            let _ = cursor_icon(cursor);
        }
    }

    /// The frame limiter's period is the sixtieth of a second the documentation claims.
    #[test]
    fn the_frame_period_is_sixty_frames_a_second() {
        assert!((FRAME_TIME.as_secs_f32() - 1.0 / 60.0).abs() < 1e-5);
    }
}
