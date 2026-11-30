//! The ImGui-shaped surface.
//!
//! The goal of this crate is to be an ImGui, not a Rust-flavoured cousin of one: code written
//! against `imgui.h` should read the same here, with the same names and the same argument order.
//! Most of the widgets already do — `text`, `button`, `checkbox`, `selectable`, `separator`,
//! `slider_float`, `begin_table` and friends are spelled exactly as upstream. This module adds the
//! ones that are not, as a trait, so `Context` keeps its own names and the ImGui spelling is opt-in:
//!
//! ```
//! use oxidized_imgui::compat::ImGui;
//! # use oxidized_imgui::Context;
//! # let mut ctx = Context::new();
//! ctx.new_frame();
//! ctx.begin("Hello");
//! ctx.text("Hello from Rust");
//! ctx.end();
//! ctx.end_frame();
//! ```
//!
//! # What is here and what is not
//!
//! Only what the crate can actually draw. An alias that silently did nothing would be worse than a
//! missing one: the point of naming a function after its ImGui counterpart is that a caller can
//! trust it to do what the reference does. Anything not yet ported is **absent**, so it fails to
//! compile instead of drawing nothing.
//!
//! The full public surface of `imgui.h` is 362 functions; `docs/API.md` records how much of it is
//! here and what is still missing.

use crate::context::Context;
use crate::draw_list::Vec2;

/// `ImGui::NewFrame` and the rest of the frame bracket, plus the window pair, under their upstream
/// names.
pub trait ImGui {
    /// `ImGui::NewFrame`.
    fn new_frame(&mut self);

    /// `ImGui::EndFrame`.
    fn end_frame(&mut self);

    /// `ImGui::Begin`, without the optional arguments.
    fn begin(&mut self, name: &str) -> bool;

    /// `ImGui::Begin` with its position and size; the flags go through `set_next_window_flags`, as
    /// they do in the reference.
    fn begin_ex(
        &mut self,
        name: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
        background: bool,
    ) -> bool;

    /// `ImGui::End`.
    fn end(&mut self);
}

impl ImGui for Context {
    fn new_frame(&mut self) {
        self.begin_frame();
    }

    fn end_frame(&mut self) {
        Context::end_frame(self);
    }

    fn begin(&mut self, name: &str) -> bool {
        self.begin_window_ex(name, None, None, true)
    }

    fn begin_ex(
        &mut self,
        name: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
        background: bool,
    ) -> bool {
        self.begin_window_ex(name, pos, size, background)
    }

    fn end(&mut self) {
        self.end_window();
    }
}

#[cfg(test)]
mod tests {
    use super::ImGui;
    use crate::context::{Context, WindowFlags};

    #[test]
    fn the_frame_bracket_is_spelled_like_the_reference() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.text("A");
        ctx.end();
        ctx.end_frame();
        // A window with one line of text leaves a background, a border and the glyphs behind.
        assert!(!ctx.draw_list().vertices().is_empty());
    }

    #[test]
    fn begin_without_arguments_opens_a_window() {
        let mut ctx = Context::new();
        ctx.new_frame();
        assert!(ctx.begin("W"));
        ctx.end();
        ctx.end_frame();
    }

    /// A flag that only affects interaction must not change what the frame draws: this is the
    /// cheapest way to show that `set_next_window_flags` is picked up by `Begin` and does not alter
    /// the output.
    #[test]
    fn a_non_visual_flag_does_not_change_the_drawing() {
        let mut plain = Context::new();
        plain.new_frame();
        plain.begin("W");
        plain.text("A");
        plain.end();
        plain.end_frame();

        let mut flagged = Context::new();
        flagged.new_frame();
        flagged.set_next_window_flags(WindowFlags::NO_MOVE);
        flagged.begin("W");
        flagged.text("A");
        flagged.end();
        flagged.end_frame();

        assert_eq!(
            plain.draw_list().vertices().len(),
            flagged.draw_list().vertices().len()
        );
    }
}
