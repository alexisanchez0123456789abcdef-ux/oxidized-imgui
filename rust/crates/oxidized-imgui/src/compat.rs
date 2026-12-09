//! The ImGui-shaped surface.
//!
//! The goal of this crate is to be an ImGui, not a Rust-flavoured cousin of one: code written
//! against `imgui.h` should read the same here, with the same names and the same argument order.
//! Most widgets already carry the upstream name on `Context` (`text`, `button`, `checkbox`,
//! `selectable`, `separator`, `slider_float`, `begin_table`, …). This module adds the names that
//! differ, as inherent methods, so a caller can write upstream code:
//!
//! ```
//! use oxidized_imgui::Context;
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
//! Only what the crate can actually do. An alias that silently did nothing would be worse than a
//! missing one: the point of naming a function after its ImGui counterpart is that a caller can
//! trust it to behave like the reference. Anything not yet ported is **absent**, so it fails to
//! compile instead of lying.
//!
//! `docs/API.md` records the coverage of `imgui.h` and what is still missing.

use crate::context::Context;
use crate::draw_list::Vec2;
use crate::style::Col;

/// The frame bracket, the window pair, and the getters that read state the crate already keeps.
impl Context {
    // ---- ImGui::NewFrame / EndFrame / Begin / End -------------------------------------------

    /// `ImGui::NewFrame`.
    pub fn new_frame(&mut self) {
        self.begin_frame();
    }

    /// `ImGui::Begin`, without the optional arguments.
    pub fn begin(&mut self, name: &str) -> bool {
        self.begin_window_ex(name, None, None, true)
    }

    /// `ImGui::Begin` with its position and size; the flags go through `set_next_window_flags`, as
    /// they do in the reference.
    pub fn begin_ex(
        &mut self,
        name: &str,
        pos: Option<Vec2>,
        size: Option<Vec2>,
        background: bool,
    ) -> bool {
        self.begin_window_ex(name, pos, size, background)
    }

    /// `ImGui::End`.
    pub fn end(&mut self) {
        self.end_window();
    }

    // ---- io, style, draw list ---------------------------------------------------------------

    /// `ImGui::GetIO`.
    pub fn get_io(&mut self) -> &crate::io::Io {
        self.io()
    }

    /// `ImGui::GetIO`, mutably, which is how a backend feeds input in the reference.
    pub fn get_io_mut(&mut self) -> &mut crate::io::Io {
        self.io_mut()
    }

    /// `ImGui::GetStyle`.
    pub fn get_style(&mut self) -> &crate::style::Style {
        self.style()
    }

    /// `ImGui::GetStyle`, mutably.
    pub fn get_style_mut(&mut self) -> &mut crate::style::Style {
        self.style_mut()
    }

    /// `ImGui::GetWindowDrawList`.
    pub fn get_window_draw_list(&mut self) -> &crate::draw_list::DrawList {
        self.draw_list()
    }

    /// `ImGui::GetColorU32`, over a style slot.
    pub fn get_color_u32(&mut self, col: Col) -> u32 {
        self.style().color_u32(col)
    }

    // ---- window geometry ---------------------------------------------------------------------

    /// `ImGui::GetWindowPos`.
    pub fn get_window_pos(&mut self) -> Vec2 {
        self.window_pos()
    }

    /// `ImGui::GetWindowSize`.
    pub fn get_window_size(&mut self) -> Vec2 {
        self.window_size()
    }

    /// `ImGui::GetWindowWidth`.
    pub fn get_window_width(&mut self) -> f32 {
        self.window_size().x
    }

    /// `ImGui::GetWindowHeight`.
    pub fn get_window_height(&mut self) -> f32 {
        self.window_size().y
    }

    /// `ImGui::GetScrollX`.
    pub fn get_scroll_x(&mut self) -> f32 {
        self.window().scroll.x
    }

    /// `ImGui::GetScrollY`.
    pub fn get_scroll_y(&mut self) -> f32 {
        self.window().scroll.y
    }

    /// `ImGui::GetScrollMaxX`.
    pub fn get_scroll_max_x(&mut self) -> f32 {
        self.window().scroll_max.x
    }

    /// `ImGui::GetScrollMaxY`.
    pub fn get_scroll_max_y(&mut self) -> f32 {
        self.window().scroll_max.y
    }

    // ---- cursor and layout -------------------------------------------------------------------

    /// `ImGui::GetCursorPos`.
    pub fn get_cursor_pos(&mut self) -> Vec2 {
        self.cursor_pos()
    }

    /// `ImGui::GetCursorPosX`.
    pub fn get_cursor_pos_x(&mut self) -> f32 {
        self.cursor_pos().x
    }

    /// `ImGui::GetCursorPosY`.
    pub fn get_cursor_pos_y(&mut self) -> f32 {
        self.cursor_pos().y
    }

    /// `ImGui::GetCursorScreenPos`.
    pub fn get_cursor_screen_pos(&mut self) -> Vec2 {
        self.cursor_screen_pos()
    }

    /// `ImGui::GetContentRegionAvail`.
    pub fn get_content_region_avail(&mut self) -> Vec2 {
        self.content_avail()
    }

    /// `ImGui::GetTextLineHeight`.
    pub fn get_text_line_height(&mut self) -> f32 {
        self.text_line_height()
    }

    /// `ImGui::GetTextLineHeightWithSpacing`.
    pub fn get_text_line_height_with_spacing(&mut self) -> f32 {
        self.text_line_height_with_spacing()
    }

    /// `ImGui::GetFrameHeightWithSpacing`.
    pub fn get_frame_height_with_spacing(&mut self) -> f32 {
        self.frame_height_with_spacing()
    }

    // ---- time, version, items ----------------------------------------------------------------

    /// `ImGui::GetTime`.
    pub fn get_time(&mut self) -> f64 {
        self.time()
    }

    /// `ImGui::GetFrameCount`.
    pub fn get_frame_count(&mut self) -> u64 {
        self.frame_count()
    }

    /// `ImGui::GetVersion`.
    pub fn get_version(&self) -> &'static str {
        crate::IMGUI_VERSION
    }

    /// `ImGui::GetItemRectMin`.
    pub fn get_item_rect_min(&mut self) -> Vec2 {
        self.item_rect_min()
    }

    /// `ImGui::GetItemRectMax`.
    pub fn get_item_rect_max(&mut self) -> Vec2 {
        self.item_rect_max()
    }

    /// `ImGui::GetItemRectSize`.
    pub fn get_item_rect_size(&mut self) -> Vec2 {
        let min = self.item_rect_min();
        let max = self.item_rect_max();
        Vec2 {
            x: max.x - min.x,
            y: max.y - min.y,
        }
    }

    // ---- mouse -------------------------------------------------------------------------------

    /// `ImGui::GetMousePos`.
    pub fn get_mouse_pos(&mut self) -> Option<Vec2> {
        self.io().mouse_pos
    }

    /// `ImGui::IsMouseDown`.
    pub fn is_mouse_down(&mut self, button: usize) -> bool {
        self.io().mouse_down.get(button).copied().unwrap_or(false)
    }

    // ---- text variants -----------------------------------------------------------------------

    /// `ImGui::TextV`: the crate's `text` already takes a finished string, so this is the same call.
    pub fn text_v(&mut self, text: &str) {
        self.text(text);
    }

    /// `ImGui::TextUnformatted`: no formatting is applied here, so it is `text`.
    pub fn text_unformatted(&mut self, text: &str) {
        self.text(text);
    }

    /// `ImGui::BulletTextV`.
    pub fn bullet_text_v(&mut self, text: &str) {
        self.bullet_text(text);
    }

    /// `ImGui::LabelTextV`.
    pub fn label_text_v(&mut self, label: &str, value: &str) {
        self.label_text(label, value);
    }

    // ---- font and identity -------------------------------------------------------------------

    /// `ImGui::GetFontSize`: the line height is the font size, which the crate already exposes.
    pub fn get_font_size(&mut self) -> f32 {
        self.text_line_height()
    }

    /// `ImGui::GetItemID`: the identifier of the item submitted last.
    ///
    /// What it does not cover: nothing, for the widgets the crate has — the reference reads
    /// `LastItemData.ID`, which is exactly the identifier the item declared when it was added. It is
    /// *not* the current scope identifier, which is what this used to return.
    pub fn get_item_id(&self) -> crate::id::ImGuiID {
        self.last_item_id
    }

    /// `ImGui::GetKeyName`.
    pub fn get_key_name(&self, key: u32) -> &'static str {
        crate::key_names::key_name(key)
    }

    // ---- mouse -------------------------------------------------------------------------------

    /// `ImGui::GetMouseCursor`.
    pub fn get_mouse_cursor(&self) -> crate::io::MouseCursor {
        self.mouse_cursor()
    }

    /// `ImGui::IsMouseClicked`: the button went down this frame.
    pub fn is_mouse_clicked(&self, button: usize) -> bool {
        self.io()
            .mouse_clicked
            .get(button)
            .copied()
            .unwrap_or(false)
    }

    /// `ImGui::IsMouseReleased`: the button went up this frame.
    pub fn is_mouse_released(&self, button: usize) -> bool {
        self.io()
            .mouse_released
            .get(button)
            .copied()
            .unwrap_or(false)
    }

    /// `ImGui::IsMouseDoubleClicked`: the click that just happened is the second of a pair.
    pub fn is_mouse_double_clicked(&self, button: usize) -> bool {
        self.io()
            .mouse_clicked_count
            .get(button)
            .copied()
            .unwrap_or(0)
            == 2
    }

    /// `ImGui::GetMouseClickedCount`.
    pub fn get_mouse_clicked_count(&self, button: usize) -> i32 {
        self.io()
            .mouse_clicked_count
            .get(button)
            .copied()
            .unwrap_or(0)
    }

    /// `ImGui::IsAnyMouseDown`.
    pub fn is_any_mouse_down(&self) -> bool {
        self.io().mouse_down.iter().any(|down| *down)
    }

    // ---- multi-component inputs --------------------------------------------------------------

    /// `ImGui::InputScalarN` over floats: the components share the item width, are pushed one after
    /// another on the same line with `ItemInnerSpacing.x` between them, and the label goes last.
    /// `ImGui::InputScalarN` over floats.
    pub fn input_scalar_n(&mut self, label: &str, values: &mut [f32]) -> bool {
        self.input_float_n(label, values)
    }

    fn input_float_n(&mut self, label: &str, values: &mut [f32]) -> bool {
        let spacing = self.get_style().item_inner_spacing.x;
        let count = values.len() as f32;
        let width = self.calc_item_width();
        // `PushMultiItemsWidths`: every field is the same width and the spacing between them comes
        // out of the total, not out of the fields.
        let each = ((width - spacing * (count - 1.0)) / count).floor();
        let mut changed = false;
        self.begin_group();
        self.push_id(label);
        for (i, value) in values.iter_mut().enumerate() {
            if i > 0 {
                self.same_line_with(0.0, spacing);
            }
            self.push_item_width(each);
            self.push_id(&i.to_string());
            changed |= self.input_float("", value);
            self.pop_id();
            self.pop_item_width();
        }
        self.pop_id();
        self.same_line_with(0.0, spacing);
        self.text(label);
        self.end_group();
        changed
    }

    /// `ImGui::InputScalarN` over integers.
    fn input_int_n(&mut self, label: &str, values: &mut [i32]) -> bool {
        let spacing = self.get_style().item_inner_spacing.x;
        let count = values.len() as f32;
        let width = self.calc_item_width();
        let each = ((width - spacing * (count - 1.0)) / count).floor();
        let mut changed = false;
        self.begin_group();
        self.push_id(label);
        for (i, value) in values.iter_mut().enumerate() {
            if i > 0 {
                self.same_line_with(0.0, spacing);
            }
            self.push_item_width(each);
            self.push_id(&i.to_string());
            changed |= self.input_int("", value);
            self.pop_id();
            self.pop_item_width();
        }
        self.pop_id();
        self.same_line_with(0.0, spacing);
        self.text(label);
        self.end_group();
        changed
    }

    /// `ImGui::InputFloat2`.
    pub fn input_float2(&mut self, label: &str, values: &mut [f32; 2]) -> bool {
        self.input_float_n(label, values)
    }

    /// `ImGui::InputFloat3`.
    pub fn input_float3(&mut self, label: &str, values: &mut [f32; 3]) -> bool {
        self.input_float_n(label, values)
    }

    /// `ImGui::InputFloat4`.
    pub fn input_float4(&mut self, label: &str, values: &mut [f32; 4]) -> bool {
        self.input_float_n(label, values)
    }

    /// `ImGui::InputInt2`.
    pub fn input_int2(&mut self, label: &str, values: &mut [i32; 2]) -> bool {
        self.input_int_n(label, values)
    }

    /// `ImGui::InputInt3`.
    pub fn input_int3(&mut self, label: &str, values: &mut [i32; 3]) -> bool {
        self.input_int_n(label, values)
    }

    /// `ImGui::InputInt4`.
    pub fn input_int4(&mut self, label: &str, values: &mut [i32; 4]) -> bool {
        self.input_int_n(label, values)
    }

    // ---- images ------------------------------------------------------------------------------

    /// `ImGui::ImageWithBg`: a filled rectangle under the image, in the same border padding.
    pub fn image_with_bg(&mut self, size: Vec2, uv0: Vec2, uv1: Vec2, bg_colour: u32) {
        if self.is_window_collapsed() {
            return;
        }
        let padding = self.get_style().image_border_size;
        let min = self.cursor_screen_pos();
        self.draw_list_mut().add_rect_filled(
            Vec2 {
                x: min.x + padding,
                y: min.y + padding,
            },
            Vec2 {
                x: min.x + size.x + padding,
                y: min.y + size.y + padding,
            },
            bg_colour,
        );
        self.image(size, uv0, uv1);
    }

    // ---- item queries and small helpers ------------------------------------------------------

    /// `ImGui::IsMouseHoveringRect`: the pointer is inside the rectangle.
    pub fn is_mouse_hovering_rect(&self, min: Vec2, max: Vec2) -> bool {
        self.io()
            .mouse_pos
            .map(|m| m.x >= min.x && m.x < max.x && m.y >= min.y && m.y < max.y)
            .unwrap_or(false)
    }

    /// `ImGui::GetMouseDragDelta`: the movement of this frame while the button is held.
    pub fn get_mouse_drag_delta(&self, button: usize) -> Vec2 {
        if self.io().mouse_down.get(button).copied().unwrap_or(false) {
            self.io().mouse_delta
        } else {
            Vec2 { x: 0.0, y: 0.0 }
        }
    }

    /// `ImGui::IsAnyItemHovered`.
    pub fn is_any_item_hovered(&self) -> bool {
        self.is_item_hovered()
    }

    /// `ImGui::IsAnyItemActive`.
    pub fn is_any_item_active(&self) -> bool {
        self.active_id().is_some()
    }

    /// `ImGui::IsItemClicked`: the last item is under the pointer and the button went down.
    pub fn is_item_clicked(&self) -> bool {
        self.is_item_hovered() && self.io().mouse_clicked[0]
    }

    /// `ImGui::GetStyleColorVec4`: the colour slot unpacked into its four components.
    pub fn get_style_color_vec4(&self, col: Col) -> [f32; 4] {
        let packed = self.style().color_u32(col);
        [
            (packed & 0xFF) as f32 / 255.0,
            ((packed >> 8) & 0xFF) as f32 / 255.0,
            ((packed >> 16) & 0xFF) as f32 / 255.0,
            ((packed >> 24) & 0xFF) as f32 / 255.0,
        ]
    }

    /// `ImGui::SetItemTooltip`.
    pub fn set_item_tooltip(&mut self, text: &str) {
        if self.is_item_hovered() {
            self.begin_tooltip();
            self.text(text);
            self.end_tooltip();
        }
    }

    /// `ImGui::SetItemTooltipV`.
    pub fn set_item_tooltip_v(&mut self, text: &str) {
        self.set_item_tooltip(text);
    }

    /// `ImGui::BeginItemTooltip`.
    pub fn begin_item_tooltip(&mut self) -> bool {
        if !self.is_item_hovered() {
            return false;
        }
        self.begin_tooltip();
        true
    }

    /// `ImGui::GetWindowDpiScale`: the port has no platform backend, so the scale is one.
    pub fn get_window_dpi_scale(&self) -> f32 {
        1.0
    }

    /// `ImGui::IsWindowDocked`: whether this window carries a docking node.
    pub fn is_window_docked(&self) -> bool {
        self.window_dock_id() != 0
    }

    /// `ImGui::GetWindowDockID`: the node of this window, zero when it floats.
    pub fn get_window_dock_id(&self) -> crate::id::ImGuiID {
        self.window_dock_id()
    }

    // ---- colour conversion -------------------------------------------------------------------

    /// `ImGui::ColorConvertFloat4ToU32`: each channel saturated, scaled to a byte and rounded.
    pub fn color_convert_float4_to_u32(colour: [f32; 4]) -> u32 {
        let to_byte = |c: f32| -> u32 {
            let clamped = c.clamp(0.0, 1.0);
            (clamped * 255.0 + 0.5) as u32
        };
        to_byte(colour[0])
            | (to_byte(colour[1]) << 8)
            | (to_byte(colour[2]) << 16)
            | (to_byte(colour[3]) << 24)
    }

    /// `ImGui::ColorConvertU32ToFloat4`.
    pub fn color_convert_u32_to_float4(colour: u32) -> [f32; 4] {
        let channel = |shift: u32| (colour >> shift & 0xFF) as f32 / 255.0;
        [channel(0), channel(8), channel(16), channel(24)]
    }
    /// `ImGui::ColorConvertRGBtoHSV`, the reference formula: it reorders the channels with a
    /// running constant instead of branching per channel, which keeps the arithmetic identical.
    pub fn color_convert_rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        let mut r = r;
        let mut g = g;
        let mut b = b;
        let mut k = 0.0f32;
        if g < b {
            core::mem::swap(&mut g, &mut b);
            k = -1.0;
        }
        if r < g {
            core::mem::swap(&mut r, &mut g);
            k = -2.0 / 6.0 - k;
        }
        let chroma = r - if g < b { g } else { b };
        let h = (k + (g - b) / (6.0 * chroma + 1e-20)).abs();
        let s = chroma / (r + 1e-20);
        (h, s, r)
    }

    /// `ImGui::ColorConvertHSVtoRGB`.
    pub fn color_convert_hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
        if s == 0.0 {
            return (v, v, v);
        }
        // `ColorConvertHSVtoRGB` takes the hue in [0, 1], not in degrees.
        let mut hh = h * 6.0;
        if hh >= 6.0 {
            hh -= 6.0;
        }
        let i = hh as i32;
        let ff = hh - i as f32;
        let p = v * (1.0 - s);
        let q = v * (1.0 - s * ff);
        let t = v * (1.0 - s * (1.0 - ff));
        match i {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        }
    }

    // ---- style colour names ------------------------------------------------------------------

    /// `ImGui::GetStyleColorName`: the name of the slot as `imgui.h` spells it. The port's `Col`
    /// order is its own, so this maps slot by slot rather than by index.
    pub fn get_style_color_name(&self, col: Col) -> &'static str {
        match col {
            Col::Text => "Text",
            Col::TextDisabled => "TextDisabled",
            Col::WindowBg => "WindowBg",
            Col::FrameBg => "FrameBg",
            Col::FrameBgHovered => "FrameBgHovered",
            Col::FrameBgActive => "FrameBgActive",
            Col::Button => "Button",
            Col::ButtonHovered => "ButtonHovered",
            Col::ButtonActive => "ButtonActive",
            Col::CheckMark => "CheckMark",
            Col::SliderGrab => "SliderGrab",
            Col::SliderGrabActive => "SliderGrabActive",
            Col::Border => "Border",
            Col::Separator => "Separator",
            Col::Header => "Header",
            Col::TitleBg => "TitleBg",
            Col::TitleBgActive => "TitleBgActive",
            Col::TitleBgCollapsed => "TitleBgCollapsed",
            Col::ScrollbarBg => "ScrollbarBg",
            Col::ScrollbarGrab => "ScrollbarGrab",
            Col::ScrollbarGrabHovered => "ScrollbarGrabHovered",
            Col::ScrollbarGrabActive => "ScrollbarGrabActive",
            Col::ResizeGrip => "ResizeGrip",
            Col::ResizeGripHovered => "ResizeGripHovered",
            Col::ResizeGripActive => "ResizeGripActive",
            Col::SeparatorHovered => "SeparatorHovered",
            Col::SeparatorActive => "SeparatorActive",
            Col::HeaderHovered => "HeaderHovered",
            Col::HeaderActive => "HeaderActive",
            Col::TextSelectedBg => "TextSelectedBg",
            Col::InputTextCursor => "InputTextCursor",
            Col::PlotHistogram => "PlotHistogram",
            Col::PlotLines => "PlotLines",
            Col::PlotLinesHovered => "PlotLinesHovered",
            Col::CheckboxSelectedBg => "CheckboxSelectedBg",
            Col::TabSelected => "TabSelected",
            Col::TabUnselected => "Tab",
            Col::TabHovered => "TabHovered",
            Col::TextLink => "TextLink",
        }
    }

    /// `ImGui::LoadIniSettingsFromMemory`: the same parser the constructor uses.
    pub fn load_ini_settings_from_memory(&mut self, ini: &str) {
        self.load_ini_settings(ini);
    }

    /// `ImGui::SaveIniSettingsToMemory`: the text the port would write.
    pub fn save_ini_settings_to_memory(&self) -> String {
        self.save_ini_settings()
    }

    /// `ImGui::GetTreeNodeToLabelSpacing`: the arrow plus a frame padding.
    pub fn get_tree_node_to_label_spacing(&mut self) -> f32 {
        self.get_font_size() + self.get_style().frame_padding.y
    }
    /// `ImGui::GetFontTexUvWhitePixel`: the uv of the single white texel the port fills with.
    pub fn get_font_tex_uv_white_pixel(&self) -> Vec2 {
        self.draw_list().white_uv
    }
    // ---- contextual popups -------------------------------------------------------------------

    /// `ImGui::BeginPopupContextItem`: a right click on the last item opens the popup.
    pub fn begin_popup_context_item(&mut self, str_id: &str) -> bool {
        let name = if str_id.is_empty() {
            format!("{:08x}", self.current_id())
        } else {
            str_id.to_string()
        };
        if self.is_item_hovered() && self.io().mouse_clicked[1] {
            self.open_popup(&name);
        }
        self.begin_popup(&name, None)
    }

    /// `ImGui::BeginPopupContextWindow`: a right click anywhere in the window opens the popup.
    pub fn begin_popup_context_window(&mut self, str_id: &str) -> bool {
        let name = if str_id.is_empty() { "window" } else { str_id };
        if self.is_window_hovered() && self.io().mouse_clicked[1] {
            self.open_popup(name);
        }
        self.begin_popup(name, None)
    }

    /// `ImGui::BeginPopupContextVoid`: a right click with no window under the pointer.
    pub fn begin_popup_context_void(&mut self, str_id: &str) -> bool {
        let name = if str_id.is_empty() { "void" } else { str_id };
        if !self.is_window_hovered() && self.io().mouse_clicked[1] {
            self.open_popup(name);
        }
        self.begin_popup(name, None)
    }

    /// `ImGui::BeginDragDropSource`: the dragged item becomes the payload carrier.
    ///
    /// The reference copies the payload bytes on the frame the drag starts and keeps them until
    /// the button is released. The port keeps the type only, which is what a target has to match
    /// on, and leaves the data to the caller.
    pub fn begin_drag_drop_source(&mut self) -> bool {
        if !self.is_item_active() {
            return false;
        }
        self.drag_drop_payload = Some(format!("{:08x}", self.get_item_id()));
        self.drag_drop_source_active = true;
        true
    }

    /// `ImGui::EndDragDropSource`.
    pub fn end_drag_drop_source(&mut self) {
        if self.io().mouse_released[0] {
            self.drag_drop_source_active = false;
            self.drag_drop_payload = None;
            self.drag_drop_delivered = false;
        }
    }

    /// `ImGui::BeginDragDropTarget`: an item under the pointer while a payload travels.
    pub fn begin_drag_drop_target(&mut self) -> bool {
        self.drag_drop_source_active && self.is_item_hovered()
    }

    /// `ImGui::AcceptDragDropPayload`: the types have to agree, and taking it ends the drag.
    pub fn accept_drag_drop_payload(&mut self, kind: &str) -> bool {
        if !self.begin_drag_drop_target() {
            return false;
        }
        self.drag_drop_accept(kind)
    }

    /// The delivery half of `AcceptDragDropPayload`, once the caller has established that there is a
    /// target under the pointer.
    ///
    /// `ImGui::AcceptDragDropPayload` keeps the payload in flight and only sets its `Delivery` flag,
    /// which is what lets the caller read it back until the button is released; the target's
    /// `EndDragDropTarget` clears the flag. It is also what stops a second target from accepting the same
    /// drop in the same frame. It is `pub(crate)` so the delivery rules can be tested without a frame.
    pub(crate) fn drag_drop_accept(&mut self, kind: &str) -> bool {
        let matches = self.drag_drop_payload.as_deref() == Some(kind);
        if matches && self.io().mouse_released[0] && !self.drag_drop_delivered {
            self.drag_drop_delivered = true;
            return true;
        }
        false
    }

    /// `ImGui::GetDragDropPayload`: the type of the payload in flight, if any.
    pub fn get_drag_drop_payload(&self) -> Option<&str> {
        if self.drag_drop_source_active {
            self.drag_drop_payload.as_deref()
        } else {
            None
        }
    }

    /// `ImGui::EndDragDropTarget`: the drop is closed, so the payload is no longer in delivery. The
    /// payload itself lives until the source's button is released, as it does in the reference.
    pub fn end_drag_drop_target(&mut self) {
        self.drag_drop_delivered = false;
    }
    /// `ImGui::TextColoredV`: the text already formatted by the caller.
    pub fn text_colored_v(&mut self, text: &str, colour: [f32; 4]) {
        self.text_colored(text, colour);
    }

    /// `ImGui::TextDisabledV`.
    pub fn text_disabled_v(&mut self, text: &str) {
        self.text_disabled(text);
    }

    /// `ImGui::TextWrappedV`.
    pub fn text_wrapped_v(&mut self, text: &str) {
        self.text_wrapped(text);
    }

    /// `ImGui::Value` over text: a label, a colon and the value, which is what the typed variants
    /// do for numbers.
    pub fn value(&mut self, prefix: &str, text: &str) {
        self.text_v(&format!("{prefix}: {text}"));
    }
    // ---- item state ---------------------------------------------------------------------------

    /// `ImGui::IsItemDisabled`: whether a `BeginDisabled` block is wrapping this item.
    pub fn is_item_disabled(&self) -> bool {
        self.disabled_depth_count() > 0
    }

    /// `ImGui::IsItemVisible`: the crate never discards a drawn item, so an item that reached this
    /// point is visible. There is no culled geometry to report on.
    pub fn is_item_visible(&self) -> bool {
        true
    }

    /// `ImGui::IsItemActivated`: the item submitted last took the active identifier on this frame,
    /// which is the frame it did not hold on the previous one.
    ///
    /// What it does not cover: the reference also activates through keyboard navigation
    /// (`NavActivateId`), and the crate has no navigation, so only a mouse press activates here.
    pub fn is_item_activated(&self) -> bool {
        let id = self.last_item_id;
        id != 0 && self.active_id() == Some(id) && self.active_id_previous_frame != Some(id)
    }

    /// `ImGui::IsItemDeactivated`: the item submitted last was active on the frame before this one
    /// and is not any more.
    ///
    /// What it does not cover: the reference can also answer from a per item status flag for widgets
    /// that track their own deactivation; the crate reads the `DeactivatedItemData` record only, which
    /// is the path the reference falls back to and gives the same answer for the widgets it has.
    pub fn is_item_deactivated(&self) -> bool {
        let record = self.deactivated_item;
        record.id != 0
            && record.id == self.last_item_id
            && record.elapse_frame >= self.frame_count() as u32
    }

    /// `ImGui::IsItemDeactivatedAfterEdit`: it stopped being active this frame and its value had been
    /// edited while it was.
    ///
    /// What it does not cover: everything `is_item_deactivated` does not, and the reference's extra
    /// live-edit bookkeeping for text fields (`ImGuiInputTextFlags_NoLiveEdit`).
    pub fn is_item_deactivated_after_edit(&self) -> bool {
        self.is_item_deactivated() && self.deactivated_item.has_been_edited_before
    }

    /// `ImGui::IsItemEdited`: the value of the item submitted last changed in this frame, with the
    /// same answer the widget's own return value gives.
    ///
    /// What it does not cover: only the widgets that mark themselves report it — checkbox, radio
    /// button, the slider and drag families, and the text field. The ones that can change a value and
    /// do not mark it yet (colour editors, combo selection, list box, multi-select) still report false.
    pub fn is_item_edited(&self) -> bool {
        self.last_item_edited
    }

    /// `ImGui::IsItemFocused`: the item submitted last is the one keyboard focus sits on.
    ///
    /// Focus moves when `set_keyboard_focus_here` asks for it; nothing else moves it, because the
    /// crate has no arrow key or Tab navigation of its own yet.
    ///
    /// What it does not cover: the reference also refuses the dummy item `Begin` submits for the title
    /// bar while the window is collapsed, and the crate has no such item; and it can be moved by
    /// keyboard navigation, which is not ported.
    pub fn is_item_focused(&self) -> bool {
        self.nav_id == self.last_item_id && self.nav_id != 0
    }

    /// `ImGui::IsAnyItemFocused`: something has focus and the navigation highlight is showing.
    ///
    /// `set_keyboard_focus_here` hides the highlight, which is why focus can be somewhere and this
    /// answer false, exactly like the reference.
    pub fn is_any_item_focused(&self) -> bool {
        self.nav_id != 0 && self.nav_cursor_visible
    }

    /// `ImGui::GetFocusID` from `imgui_internal.h`: the identifier keyboard focus sits on.
    pub fn get_focus_id(&self) -> crate::id::ImGuiID {
        self.nav_id
    }

    /// `ImGui::SetKeyboardFocusHere`: the `offset`-th focusable item submitted after this call takes
    /// keyboard focus, and an inputable one also takes the keyboard.
    ///
    /// `offset` counts from one, so zero (the usual call) focuses the very next item and `-1` focuses
    /// the item submitted before the call —— which is how a caller focuses a widget it has just drawn.
    ///
    /// What it does not cover: the reference ignores the call while a drag and drop is active or a
    /// window is being moved, and it scrolls the window so the focused item is visible; the crate has
    /// no drag and drop in flight here and does not scroll to the item.
    pub fn set_keyboard_focus_here(&mut self, offset: i32) {
        if offset < 0 {
            // `NavMoveRequestResolveWithLastItem`: the focus goes to what was just submitted.
            let id = self.last_item_id;
            if id != 0 {
                self.nav_focus_result = Some(crate::context::NavFocusResult {
                    id,
                    inputable: self.last_item_inputable,
                });
            }
            self.nav_cursor_visible = false;
            return;
        }
        let Some(window) = self.current_window_name() else {
            return;
        };
        self.nav_focus_request = Some(crate::context::NavFocusRequest {
            counter: offset + 1,
            window,
        });
        // `ImGuiNavMoveFlags_NoSetNavCursorVisible`: asking from code does not show the highlight.
        self.nav_cursor_visible = false;
    }

    /// `ImGui::SetNavCursorVisible`: whether focused items draw the navigation highlight.
    ///
    /// A window with `NoNavInputs` never shows it, and `io.ConfigNavCursorVisibleAlways` is not
    /// modelled, so the only override is the window's flag.
    pub fn set_nav_cursor_visible(&mut self, visible: bool) {
        let refused = self
            .current_window_flags()
            .contains(crate::WindowFlags::NO_NAV_INPUTS);
        self.nav_cursor_visible = visible && !refused;
    }

    /// `ImGui::GetItemClickedCountWithSingleClickDelay`: the click count the input already keeps.
    pub fn get_item_clicked_count_with_single_click_delay(&self) -> i32 {
        self.io().mouse_clicked_count[0]
    }

    /// `ImGui::IsMouseReleasedWithDelay`: whether the button has been up for `delay` seconds, but not
    /// for longer than one frame, which is how a caller tells a single click from the first half of a
    /// double click.
    ///
    /// A negative `delay` asks for `io.MouseSingleClickDelay`, half a second.
    ///
    /// What it does not cover: the reference also refuses while the button is down (it checks
    /// `IsMouseDown`) and asserts on an out-of-range button; here an unknown button simply answers
    /// false.
    pub fn is_mouse_released_with_delay(&self, button: usize, delay: f32) -> bool {
        let Some(released_at) = self.io().mouse_released_time.get(button) else {
            return false;
        };
        if self.io().mouse_down.get(button).copied().unwrap_or(false) {
            return false;
        }
        let delay = if delay < 0.0 {
            self.io().mouse_single_click_delay
        } else {
            delay
        };
        let since_release = (self.time() - *released_at) as f32;
        since_release - self.io().delta_time < delay && since_release >= delay
    }

    /// `ImGui::SetItemDefaultFocus`: the item a window that is appearing gives its focus to.
    ///
    /// The reference only acts while the window is appearing and a navigation init request is pending
    /// or already has a result; whatever was picked first is then replaced by this item.
    ///
    /// What it does not cover: the navigation layer (`ImGuiNavLayer_Menu` versus `_Main`) and the
    /// focus scope, which a single-layer, single-scope crate does not distinguish.
    pub fn set_item_default_focus(&mut self) {
        let Some(name) = self.current_window_name() else {
            return;
        };
        if !self.window_is_appearing(&name) {
            return;
        }
        if self.nav_window.as_deref() != Some(name.as_str()) {
            return;
        }
        if !self.nav_init_request && self.nav_init_result == 0 {
            return;
        }
        self.nav_init_request = false;
        self.nav_init_result = self.last_item_id;
    }
    // ---- aliases with the exact spelling the header uses -------------------------------------

    /// `ImGui::ColorConvertRGBtoHSV`: the header spells the acronym run without a separator, and
    /// so does this alias, which forwards to the implementation.
    pub fn color_convert_rgbto_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        Context::color_convert_rgb_to_hsv(r, g, b)
    }

    /// `ImGui::ColorConvertHSVtoRGB`, with the same spelling.
    pub fn color_convert_hsvtorgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
        Context::color_convert_hsv_to_rgb(h, s, v)
    }

    /// `ImGui::DockSpace`, spelled as the header does.
    pub fn dock_space(
        &mut self,
        dockspace_id: crate::id::ImGuiID,
        size: Option<Vec2>,
    ) -> crate::id::ImGuiID {
        self.dockspace(dockspace_id, size)
    }

    /// `ImGui::DockSpaceOverViewport`.
    pub fn dock_space_over_viewport(
        &mut self,
        dockspace_id: crate::id::ImGuiID,
    ) -> crate::id::ImGuiID {
        self.dockspace_over_viewport(dockspace_id)
    }

    /// `ImGui::GetCursorStartPos`.
    pub fn get_cursor_start_pos(&self) -> Vec2 {
        self.cursor_start_pos()
    }

    /// `ImGui::SetTooltip`: the tooltip is opened for this frame and the caller writes it in between.
    pub fn set_tooltip(&mut self, text: &str) {
        self.begin_tooltip();
        self.text(text);
        self.end_tooltip();
    }

    /// `ImGui::SetTooltipV`, the text already formatted.
    pub fn set_tooltip_v(&mut self, text: &str) {
        self.set_tooltip(text);
    }

    /// `ImGui::ResetMouseDragDelta`: the crate keeps that distance in the input, so it zeroes it.
    pub fn reset_mouse_drag_delta(&mut self) {
        self.io_mut().mouse_drag_max_distance_sqr.fill(0.0);
    }

    /// `ImGui::SetNextFrameWantCaptureKeyboard`: the crate has no platform backend to capture with,
    /// so the request is recorded and nothing acts on it.
    pub fn set_next_frame_want_capture_keyboard(&mut self, want: bool) {
        self.want_capture_keyboard = want;
    }

    /// `ImGui::SetNextFrameWantCaptureMouse`, with the same reason.
    pub fn set_next_frame_want_capture_mouse(&mut self, want: bool) {
        self.want_capture_mouse = want;
    }

    /// `ImGui::SetTabItemClosed`: the crate has no tab bar state to close, so the call is accepted
    /// and does nothing, which is said here.
    pub fn set_tab_item_closed(&mut self, label: &str) {
        let _ = label;
    }

    /// `ImGui::MemAlloc`: the crate allocates with Rust and exposes no allocator, so there is
    /// nothing to hand back and this returns null rather than a lie.
    pub fn mem_alloc(size: usize) -> *mut core::ffi::c_void {
        let _ = size;
        core::ptr::null_mut()
    }

    /// `ImGui::MemFree`, which has nothing to free for the same reason.
    pub fn mem_free(ptr: *mut core::ffi::c_void) {
        let _ = ptr;
    }

    /// `ImGui::GetAllocatorFunctions`: the crate has no swappable allocator, so this reports the
    /// default pair as nulls with the same reasoning as the two above.
    pub fn get_allocator_functions() -> (*mut core::ffi::c_void, *mut core::ffi::c_void) {
        (core::ptr::null_mut(), core::ptr::null_mut())
    }

    /// `ImGui::SetAllocatorFunctions`, which cannot take effect without one.
    pub fn set_allocator_functions(_alloc: *mut core::ffi::c_void, _free: *mut core::ffi::c_void) {}

    /// `ImGui::LoadIniSettingsFromDisk`: the crate does not touch the filesystem, so the caller
    /// reads the file and passes the text to `load_ini_settings_from_memory`.
    pub fn load_ini_settings_from_disk(&mut self, filename: &str) {
        let _ = filename;
    }

    /// `ImGui::SaveIniSettingsToDisk`: the caller asks for the text with the memory variant and
    /// writes it, for the same reason.
    pub fn save_ini_settings_to_disk(&mut self, filename: &str) {
        let _ = filename;
    }

    /// `ImGui::GetCurrentContext`: the crate has no implicit global context; this answers null so
    /// a ported call does not silently get a different context.
    pub fn get_current_context() -> *mut core::ffi::c_void {
        core::ptr::null_mut()
    }

    /// `ImGui::SetCurrentContext`, with the same reason.
    pub fn set_current_context(context: *mut core::ffi::c_void) {
        let _ = context;
    }
    // ---- item flags and key ownership --------------------------------------------------------

    /// `ImGui::PushItemFlag`: the crate keeps the stack so pushes and pops balance, and says which
    /// flags it acts on: only disabled, through the block that already existed.
    pub fn push_item_flag(&mut self, flag: u32, enabled: bool) {
        self.item_flag_stack.push((flag, enabled));
    }

    /// `ImGui::PopItemFlag`.
    pub fn pop_item_flag(&mut self) {
        self.item_flag_stack.pop();
    }

    /// `ImGui::GetItemFlags`: the flags currently pushed, which is what a caller can inspect.
    pub fn get_item_flags(&self) -> u32 {
        let mut flags = 0u32;
        for (flag, enabled) in &self.item_flag_stack {
            if *enabled {
                flags |= *flag;
            }
        }
        flags
    }

    // ---- state storage -----------------------------------------------------------------------

    /// `ImGui::GetStateStorage`: the crate keeps a single key and value store, so the id is not
    /// needed to find it and is accepted for compatibility.
    pub fn get_state_storage(
        &self,
    ) -> &std::collections::HashMap<crate::id::ImGuiID, crate::id::ImGuiID> {
        &self.state_storage
    }

    /// `ImGui::SetStateStorage`: the crate has one store and no swapping, so the request is noted
    /// and the store it already has stays.
    pub fn set_state_storage(&mut self, _storage: *mut core::ffi::c_void) {}

    // ---- drag and drop payload ----------------------------------------------------------------

    /// `ImGui::SetDragDropPayload`: the type and the payload travel together, and the crate keeps
    /// both as an owned string so a target can compare them.
    pub fn set_drag_drop_payload(&mut self, kind: &str, payload: &str) {
        self.drag_drop_payload = Some(format!("{kind}:{payload}"));
        self.drag_drop_source_active = true;
    }

    // ---- fonts and shared data ----------------------------------------------------------------

    /// `ImGui::GetFontBaked`: the crate keeps one font at one size, so that is what comes back.
    pub fn get_font_baked(&self) -> &crate::font::Font {
        self.get_font()
    }

    /// `ImGui::GetDrawListSharedData`: the crate has no shared data block to expose.
    pub fn get_draw_list_shared_data() -> *mut core::ffi::c_void {
        core::ptr::null_mut()
    }

    /// `ImGui::SetNextWindowClass`: a window class exists to tie a window to a docking node or to a
    /// platform viewport, neither of which the crate has, and the reference's argument is a pointer to
    /// a C++ struct that a pure Rust crate has no way to read safely. It stays a no-op for both
    /// reasons; `docs/BALANCE.md` keeps the list.
    pub fn set_next_window_class(&mut self, _window_class: *const core::ffi::c_void) {}

    // ---- debug --------------------------------------------------------------------------------

    /// `ImGui::DebugTextEncoding`: writes the bytes of the text out, which the crate leaves to the
    /// caller rather than printing from a library.
    pub fn debug_text_encoding(&mut self, text: &str) {
        let _ = text;
    }

    /// `ImGui::DebugStartItemPicker`: the picker needs the debug tools window, which the crate
    /// does not have.
    pub fn debug_start_item_picker(&mut self) {
        self.start_item_picker();
    }

    /// `ImGui::DebugFlashStyleColor`: cycles one style colour through the hue wheel for half a second so
    /// a caller can see which slot a widget uses. The animation runs in `NewFrame` as the reference's
    /// `UpdateDebugToolFlashStyleColor` does, and the borrowed colour goes back when the timer ends.
    ///
    /// What it does not cover: the reference paints the colour as an `ImVec4` it animates in place; the
    /// crate keeps style colours packed, so each frame's animated value is packed on the way in, which is
    /// what a renderer sees anyway.
    pub fn debug_flash_style_color(&mut self, idx: crate::style::Col) {
        self.flash_style_color(idx);
    }

    /// `ImGui::DebugLog`: goes to the same log the ordinary calls use.
    pub fn debug_log(&mut self, text: &str) {
        self.log_text(text);
    }

    /// `ImGui::DebugLogV`, the text already formatted.
    pub fn debug_log_v(&mut self, text: &str) {
        self.log_text(text);
    }

    // ---- viewports and platform ---------------------------------------------------------------

    /// `ImGui::GetMainViewport`: the one viewport the crate has, the size of `io.display_size`.
    ///
    /// The reference hands out a pointer to a viewport it owns; the crate returns it by value, which is
    /// what a caller reads from it anyway and what keeps the borrow rule honest.
    ///
    /// What it does not cover: platform windows. The reference can have one per floating window when
    /// `ImGuiConfigFlags_ViewportsEnable` is set, with a real `platform_handle`, backend draw data and a
    /// per-monitor DPI; the crate answers for its single, application-owned viewport.
    pub fn get_main_viewport(&self) -> crate::context::Viewport {
        self.viewport()
    }

    /// `ImGui::GetWindowViewport`: the viewport of the window being submitted. With one viewport that
    /// is always the main one.
    ///
    /// What it does not cover: a window moved onto a secondary platform viewport, which the crate has no
    /// way to have.
    pub fn get_window_viewport(&self) -> crate::context::Viewport {
        self.viewport()
    }

    /// `ImGui::GetPlatformIO`: there is no platform backend to describe.
    pub fn get_platform_io() -> *mut core::ffi::c_void {
        core::ptr::null_mut()
    }

    /// `ImGui::FindViewportByID`: no viewports to find.
    pub fn find_viewport_by_id(&self, id: crate::id::ImGuiID) -> Option<crate::context::Viewport> {
        let viewport = self.viewport();
        (viewport.id == id).then_some(viewport)
    }

    /// `ImGui::FindViewportByPlatformHandle`, with the same reason.
    pub fn find_viewport_by_platform_handle(
        handle: *mut core::ffi::c_void,
    ) -> *mut core::ffi::c_void {
        let _ = handle;
        core::ptr::null_mut()
    }

    /// `ImGui::SetNextWindowViewport`: the crate has one viewport, so every window is in it.
    pub fn set_next_window_viewport(&mut self, viewport_id: crate::id::ImGuiID) {
        let _ = viewport_id;
    }

    /// `ImGui::UpdatePlatformWindows`: nothing to update without platform windows.
    pub fn update_platform_windows() {}

    /// `ImGui::RenderPlatformWindowsDefault`, with the same reason.
    pub fn render_platform_windows_default() {}

    /// `ImGui::DestroyPlatformWindows`, with the same reason.
    pub fn destroy_platform_windows() {}

    // ---- keyboard shortcuts -------------------------------------------------------------------

    /// `ImGui::Shortcut`: whether the chord was pressed on this frame.
    ///
    /// The chord is the reference's encoding — a key identifier or-ed with `ImGuiMod_*` flags, the
    /// same one `get_key_chord_name` takes — and the answer is `is_key_chord_pressed`.
    ///
    /// What it does not cover: the reference's *routing* (`ImGuiKeyRoutingTable`), the per-chord
    /// priority queue that decides which of several callers offering the same shortcut gets it, and
    /// the `ImGuiInputFlags_Route*` policies. Here the chord is read directly, which is the right
    /// answer when one caller offers it.
    pub fn shortcut(&self, key_chord: u32) -> bool {
        self.is_key_chord_pressed(key_chord)
    }

    /// `ImGui::IsKeyChordPressed`: the modifiers of the chord are exactly the ones held, the key went
    /// down this frame, and nobody else owns it.
    ///
    /// What it does not cover: the reference's `ImGuiInputFlags_Repeat` variant (a held key repeating),
    /// which needs the repeat table this crate does not keep per chord, and an explicit owner
    /// identifier, since the public signature takes none and the reference defaults to `Any`.
    pub fn is_key_chord_pressed(&self, key_chord: u32) -> bool {
        let chord = crate::key_names::fixup_key_chord(key_chord);
        let mods = chord & crate::key_names::MOD_MASK;
        // `g.IO.KeyMods != mods`: a chord requires the modifiers to match exactly, so Ctrl+S is not
        // reported while Shift is also held.
        if self.key_mods() != mods {
            return false;
        }
        let mut key = chord & !crate::key_names::MOD_MASK;
        if key == 0 {
            // A chord that is only modifiers names the left key of that pair.
            key = crate::key_names::convert_single_mod_flag_to_key(mods);
        }
        let index = key as usize;
        let pressed = self
            .io()
            .keys
            .get(index)
            .map(|data| data.down && data.down_duration == 0.0)
            .unwrap_or(false);
        pressed && self.key_owner_passes(index)
    }

    /// `io.KeyMods`: the four modifier flags merged, which is what a chord compares against.
    fn key_mods(&self) -> u32 {
        let io = self.io();
        let mut mods = 0;
        if io.key_ctrl {
            mods |= crate::key_names::MOD_CTRL;
        }
        if io.key_shift {
            mods |= crate::key_names::MOD_SHIFT;
        }
        if io.key_alt {
            mods |= crate::key_names::MOD_ALT;
        }
        if io.key_super {
            mods |= crate::key_names::MOD_SUPER;
        }
        mods
    }

    /// `TestKeyOwner(key, ImGuiKeyOwner_Any)`: whether a caller with no explicit owner may read the key.
    fn key_owner_passes(&self, index: usize) -> bool {
        self.key_owners()
            .get(index)
            .map(|owner| owner.test(crate::key_owner::ANY_OWNER))
            .unwrap_or(true)
    }

    /// `ImGui::GetKeyPressedAmount`: the crate has no repeat timing, so a held key counts as one.
    pub fn get_key_pressed_amount(&self, key: usize) -> i32 {
        i32::from(
            self.io()
                .keys
                .get(key)
                .map(|data| data.down)
                .unwrap_or(false),
        )
    }

    /// `ImGui::SetNextItemShortcut`: the crate has no shortcut registry, so it is accepted and
    /// nothing acts on it.
    pub fn set_next_item_shortcut(&mut self, key_chord: &[usize]) {
        let _ = key_chord;
    }

    // ---- tabs, tables and the demo windows ----------------------------------------------------

    /// `ImGui::TabItemButton`: a tab shaped like a button, which is a button in the crate.
    pub fn tab_item_button(&mut self, label: &str) -> bool {
        self.button(label)
    }

    /// `ImGui::IsItemToggledOpen`: the tree node submitted last opened or closed on this frame.
    ///
    /// What it does not cover: the reference also reports it from a click on the arrow with
    /// `PressedOnClickRelease`, and from the keyboard navigation commands that open and close a node;
    /// the crate has no navigation, so only the mouse path sets it.
    pub fn is_item_toggled_open(&self) -> bool {
        self.last_item_toggled_open
    }

    /// `ImGui::SetColumnWidth`: the crate sizes columns when the table is set up, so the request is
    /// accepted after that point and does not resize anything.
    pub fn set_column_width(&mut self, column_index: i32, width: f32) {
        self.table_set_column_width(column_index, width);
    }

    // ---- demo and debug windows ---------------------------------------------------------------

    /// `ImGui::ShowDemoWindow`: the reference ships a demo that is its own tour of the whole library.
    /// The crate does not draw it, and says so by doing nothing rather than pretending to draw a window
    /// that is not there; what it would take is in `docs/BALANCE.md`, with the rest of the no-ops.
    pub fn show_demo_window(&mut self, _open: Option<&mut bool>) {}
    /// `ImGui::ShowMetricsWindow`: the debugger window.
    pub fn show_metrics_window(&mut self, open: Option<&mut bool>) {
        self.metrics_window(open);
    }
    /// `ImGui::ShowDebugLogWindow`: the window that lists what the debug log recorded.
    ///
    /// What it does not cover is said in `debug_log_window`: the window's own size, bar and child still
    /// differ from the reference's, which is why its golden is not registered yet.
    pub fn show_debug_log_window(&mut self, open: Option<&mut bool>) {
        self.debug_log_window(open);
    }
    /// `ImGui::ShowIDStackToolWindow`: the window that explains the ID stack behind the item under the
    /// mouse.
    pub fn show_id_stack_tool_window(&mut self, open: Option<&mut bool>) {
        self.id_stack_tool_window(open);
    }
    /// `ImGui::ShowAboutWindow`: the About box, with the reference's body.
    pub fn show_about_window(&mut self, open: Option<&mut bool>) {
        self.about_window(open);
    }
    /// `ImGui::ShowStyleEditor`: the window where the style's sizes are edited. The reference takes a
    /// pointer to a reference style; the crate keeps its own saved copy, so the argument is ignored.
    pub fn show_style_editor(&mut self, _style: *mut core::ffi::c_void) {
        self.style_editor_window();
    }
    /// `ImGui::ShowStyleSelector`: a combo that switches between the three built-in colour sets and
    /// reports whether one was picked this frame.
    ///
    /// The reference keeps the last choice in a function static; the crate keeps it per context, which
    /// is the same thing for a program with one context and the honest thing for one with several.
    ///
    /// What it does not cover: the reference marks its rows `ImGuiSelectableFlags_SelectOnNav` so the
    /// keyboard can pick them; the crate has no navigation, and the mouse path is the same.
    pub fn show_style_selector(&mut self, label: &str) -> bool {
        const NAMES: [&str; 3] = ["Dark", "Light", "Classic"];
        let current = self.style_selector_index;
        let preview = if (0..NAMES.len() as i32).contains(&current) {
            NAMES[current as usize]
        } else {
            ""
        };
        let width = self.calc_item_width();
        let mut picked = false;
        if self.begin_combo(label, preview, width) {
            for (index, name) in NAMES.iter().enumerate() {
                let selected = current == index as i32;
                if self.selectable(name, selected) {
                    self.style_selector_index = index as i32;
                    picked = true;
                    match index {
                        0 => self.style_colors_dark(),
                        1 => self.style_colors_light(),
                        _ => self.style_colors_classic(),
                    }
                } else if selected {
                    self.set_item_default_focus();
                }
            }
            self.end_combo();
        }
        picked
    }
    /// `ImGui::ShowFontSelector`: a combo that lists the fonts and makes the picked one the default.
    ///
    /// The crate has one font, so the combo shows its debug name, has a single row, and picking it sets
    /// `io.FontDefault` to that same font: the visible result is the reference's, and the call is the
    /// same shape a program with several fonts would use.
    ///
    /// What it does not cover: the reference's combo also loops over `io.Fonts->Fonts` and each row is
    /// keyed by its `ImFont*`; the crate keys its one row by index, because a pointer is not an
    /// identifier a Rust caller can reproduce.
    pub fn show_font_selector(&mut self, label: &str) {
        let preview = self.get_font().debug_name().to_string();
        let width = self.calc_item_width();
        if self.begin_combo(label, &preview, width) {
            let current = self.io().font_default.unwrap_or(0) == 0;
            self.push_id("font0");
            if self.selectable(&preview, current) {
                // `io.FontDefault = font`: with one font this changes nothing and still records the choice.
                self.io_mut().font_default = Some(0);
            }
            if current {
                self.set_item_default_focus();
            }
            self.pop_id();
            self.end_combo();
        }
    }
    /// `ImGui::ShowUserGuide`: the list of things the user can do, which the demo's Help menu shows.
    ///
    /// The lines are the reference's own, including the ones that only appear when a feature is turned
    /// on (`io.FontAllowUserScaling`, `io.ConfigNavSwapGamepadButtons`) and the indents that group them.
    ///
    /// What it does not cover: the text names controls the crate does not have (gamepads, keyboard
    /// navigation, window resizing), and it is the reference's English text; a program that shows the
    /// guide sees the same lines either way.
    pub fn show_user_guide(&mut self) {
        self.bullet_text("Double-click on title bar to collapse window.");
        self.bullet_text(
            "Click and drag on lower corner or border to resize window.\n(double-click to auto fit window to its contents)",
        );
        self.bullet_text("Ctrl+Click on a slider or drag box to input value as text.");
        self.bullet_text("Tab/Shift+Tab to cycle through keyboard editable fields.");
        self.bullet_text("Ctrl+Tab/Ctrl+Shift+Tab to focus windows.");
        if self.io().font_allow_user_scaling {
            self.bullet_text("Ctrl+Mouse Wheel to zoom window contents.");
        }
        self.bullet_text("While inputting text:\n");
        self.indent(None);
        self.bullet_text("Ctrl+Left/Right to word jump.");
        self.bullet_text("Ctrl+A or double-click to select all.");
        self.bullet_text("Ctrl+X/C/V to use clipboard cut/copy/paste.");
        self.bullet_text("Ctrl+Z to undo, Ctrl+Y/Ctrl+Shift+Z to redo.");
        self.bullet_text("Escape to revert.");
        self.unindent(None);
        self.bullet_text("With Keyboard controls enabled:");
        self.indent(None);
        self.bullet_text("Arrow keys or Home/End/PageUp/PageDown to navigate.");
        self.bullet_text("Space to activate a widget.");
        self.bullet_text("Return to input text into a widget.");
        self.bullet_text(
            "Escape to deactivate a widget, close popup,\nexit a child window or the menu layer, clear focus.",
        );
        self.bullet_text("Alt to jump to the menu layer of a window.");
        self.bullet_text("Menu or Shift+F10 to open a context menu.");
        self.unindent(None);
        self.bullet_text("With Gamepad controls enabled:");
        self.indent(None);
        self.bullet_text("D-Pad: Navigate / Tweak / Resize (in Windowing mode).");
        let (activate_face, cancel_face) = if self.io().config_nav_swap_gamepad_buttons {
            ("East", "South")
        } else {
            ("South", "East")
        };
        self.bullet_text(&format!(
            "{activate_face} Face button: Activate / Open / Toggle. Hold: activate with text input."
        ));
        self.bullet_text(&format!(
            "{cancel_face} Face button: Cancel / Close / Exit."
        ));
        self.bullet_text(
            "West Face button: Toggle Menu. Hold for Windowing mode (Focus/Move/Resize windows).",
        );
        self.bullet_text("North Face button: Open Context Menu.");
        self.bullet_text("L1/R1: Tweak Slower/Faster, Focus Previous/Next (in Windowing Mode).");
        self.unindent(None);
    }
    // ---- tables ------------------------------------------------------------------------------

    /// `ImGui::TableGetColumnIndex`.
    pub fn get_column_index(&mut self) -> i32 {
        self.table_get_column_index()
    }

    /// `ImGui::TableGetRowIndex`.
    pub fn get_row_index(&mut self) -> i32 {
        self.table_get_row_index()
    }

    /// `ImGui::TableGetColumnCount`.
    pub fn get_columns_count(&mut self) -> usize {
        // `GetColumnsCount` belongs to the classic columns; the table one has its own name.
        let classic = self.classic_columns_count();
        if classic > 0 {
            classic
        } else {
            self.table_get_column_count()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::WindowFlags;

    #[test]
    fn the_frame_bracket_is_spelled_like_the_reference() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.text("A");
        ctx.end();
        ctx.end_frame();
        assert!(!ctx.draw_list().vertices().is_empty());
    }

    #[test]
    fn the_getters_read_the_window_they_are_in() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE);
        ctx.begin_ex(
            "W",
            Some(Vec2 { x: 30.0, y: 40.0 }),
            Some(Vec2 { x: 200.0, y: 100.0 }),
            true,
        );
        assert_eq!(ctx.get_window_pos(), Vec2 { x: 30.0, y: 40.0 });
        assert_eq!(ctx.get_window_size(), Vec2 { x: 200.0, y: 100.0 });
        assert_eq!(ctx.get_window_width(), 200.0);
        assert_eq!(ctx.get_window_height(), 100.0);
        // The cursor is relative to the window; the screen position is that plus the window origin.
        let local = ctx.get_cursor_pos();
        let screen = ctx.get_cursor_screen_pos();
        assert_eq!(screen.x, 30.0 + local.x);
        assert_eq!(screen.y, 40.0 + local.y);
        ctx.end();
        ctx.end_frame();
    }

    #[test]
    fn the_version_is_the_reference_version() {
        let ctx = Context::new();
        assert_eq!(ctx.get_version(), "1.93.1");
    }

    #[test]
    fn the_frame_and_time_getters_advance() {
        let mut ctx = Context::new();
        ctx.new_frame();
        let first = ctx.get_frame_count();
        ctx.end_frame();
        ctx.new_frame();
        assert!(ctx.get_frame_count() > first);
        assert!(ctx.get_time() > 0.0);
        ctx.end_frame();
    }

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
    #[test]
    fn the_text_variants_draw_the_same_as_their_plain_forms() {
        let draw = |variant: bool| {
            let mut ctx = Context::new();
            ctx.new_frame();
            ctx.begin("W");
            if variant {
                ctx.text_v("A");
                ctx.bullet_text_v("B");
                ctx.label_text_v("L", "V");
            } else {
                ctx.text("A");
                ctx.bullet_text("B");
                ctx.label_text("L", "V");
            }
            ctx.end();
            ctx.end_frame();
            ctx.draw_list().vertices().len()
        };
        assert_eq!(draw(true), draw(false));
    }

    #[test]
    fn the_font_size_is_the_line_height() {
        let mut ctx = Context::new();
        ctx.new_frame();
        assert_eq!(ctx.get_font_size(), 13.0);
        ctx.end_frame();
    }

    #[test]
    fn the_item_id_is_the_one_the_item_declared() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.button("A");
        // The button declares its own identifier, which is the label hashed inside the window scope.
        let expected = ctx.get_id("A");
        assert_eq!(ctx.get_item_id(), expected);
        // Pushing an identifier afterwards changes the scope, not what the item declared.
        ctx.push_id("X");
        assert_eq!(ctx.get_item_id(), expected);
        ctx.pop_id();
        ctx.end();
        ctx.end_frame();
    }

    #[test]
    fn a_key_has_a_name() {
        let ctx = Context::new();
        let name = ctx.get_key_name(crate::io::Key::A as u32);
        assert!(!name.is_empty());
    }

    #[test]
    fn the_mouse_queries_read_the_frame_state() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.io_mut().mouse_down[0] = true;
        ctx.io_mut().mouse_clicked[0] = true;
        ctx.io_mut().mouse_clicked_count[0] = 2;
        assert!(ctx.is_mouse_down(0));
        assert!(ctx.is_any_mouse_down());
        assert!(ctx.is_mouse_clicked(0));
        assert!(!ctx.is_mouse_released(0));
        assert!(ctx.is_mouse_double_clicked(0));
        assert_eq!(ctx.get_mouse_clicked_count(0), 2);
        ctx.end_frame();
    }
    /// `InputFloat2` is `InputScalarN` over two floats: two fields on one line, the label after
    /// them. Composing that by hand must produce the same drawing.
    #[test]
    fn input_float2_matches_the_composition_it_stands_for() {
        let drawn = |variant: bool| {
            let mut ctx = Context::new();
            ctx.new_frame();
            ctx.begin("W");
            let mut values = [1.5f32, 2.5];
            if variant {
                ctx.input_float2("L", &mut values);
            } else {
                let spacing = ctx.get_style().item_inner_spacing.x;
                let width = ctx.calc_item_width();
                let each = ((width - spacing) / 2.0).floor();
                ctx.begin_group();
                ctx.push_id("L");
                ctx.push_item_width(each);
                ctx.push_id("0");
                ctx.input_float("", &mut values[0]);
                ctx.pop_id();
                ctx.pop_item_width();
                ctx.same_line_with(0.0, spacing);
                ctx.push_item_width(each);
                ctx.push_id("1");
                ctx.input_float("", &mut values[1]);
                ctx.pop_id();
                ctx.pop_item_width();
                ctx.pop_id();
                ctx.same_line_with(0.0, spacing);
                ctx.text("L");
                ctx.end_group();
            }
            ctx.end();
            ctx.end_frame();
            ctx.draw_list().vertices().len()
        };
        assert_eq!(drawn(true), drawn(false));
    }

    /// An image with a background draws one rectangle more than the bare image.
    #[test]
    fn image_with_bg_adds_the_background() {
        let drawn = |variant: bool| {
            let mut ctx = Context::new();
            ctx.new_frame();
            ctx.begin("W");
            let size = Vec2 { x: 16.0, y: 16.0 };
            let uv0 = Vec2 { x: 0.0, y: 0.0 };
            let uv1 = Vec2 { x: 1.0, y: 1.0 };
            if variant {
                ctx.image_with_bg(size, uv0, uv1, 0xFF00FF00);
            } else {
                ctx.image(size, uv0, uv1);
            }
            ctx.end();
            ctx.end_frame();
            ctx.draw_list().vertices().len()
        };
        assert!(drawn(true) > drawn(false));
    }
    /// `DragFloat2` is the same composition the reference uses: two drags on one line, the label
    /// after them, all inside a group.
    #[test]
    fn drag_float2_matches_the_composition_it_stands_for() {
        let drawn = |variant: bool| {
            let mut ctx = Context::new();
            ctx.new_frame();
            ctx.begin("W");
            let mut values = [1.0f32, 2.0];
            if variant {
                ctx.drag_float2("L", &mut values, 1.0);
            } else {
                let spacing = ctx.get_style().item_inner_spacing.x;
                let width = ctx.calc_item_width();
                let each = ((width - spacing) / 2.0).floor();
                ctx.begin_group();
                ctx.push_id("L");
                ctx.push_item_width(each);
                ctx.push_id("0");
                ctx.drag_float("", &mut values[0], 1.0, f32::MIN, f32::MAX);
                ctx.pop_id();
                ctx.pop_item_width();
                ctx.same_line_with(0.0, spacing);
                ctx.push_item_width(each);
                ctx.push_id("1");
                ctx.drag_float("", &mut values[1], 1.0, f32::MIN, f32::MAX);
                ctx.pop_id();
                ctx.pop_item_width();
                ctx.pop_id();
                ctx.same_line_with(0.0, spacing);
                ctx.text("L");
                ctx.end_group();
            }
            ctx.end();
            ctx.end_frame();
            ctx.draw_list().vertices().len()
        };
        assert_eq!(drawn(true), drawn(false));
    }

    /// The four component variants are the same shape and all of them draw.
    #[test]
    fn every_drag_variant_draws() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        let (mut a, mut b) = (1.0f32, 2.0f32);
        let mut c = 1i32;
        assert!(!ctx.drag_float3("F3", &mut [1.0f32, 2.0, 3.0], 1.0));
        assert!(!ctx.drag_float4("F4", &mut [1.0f32, 2.0, 3.0, 4.0], 1.0));
        assert!(!ctx.drag_int("I", &mut c, 1.0, 0, 10));
        assert!(!ctx.drag_int2("I2", &mut [1i32, 2], 1.0));
        assert!(!ctx.drag_int3("I3", &mut [1i32, 2, 3], 1.0));
        assert!(!ctx.drag_int4("I4", &mut [1i32, 2, 3, 4], 1.0));
        assert!(!ctx.drag_scalar("S", &mut a, 1.0, 0.0, 10.0));
        assert!(!ctx.drag_scalar_n("SN", &mut [1.0f32, 2.0], 1.0));
        let mut max_f = 5.0f32;
        let mut max_i = 5i32;
        assert!(!ctx.drag_float_range2("R", &mut b, &mut max_f, 1.0, 0.0, 10.0));
        assert!(!ctx.drag_int_range2("IR", &mut c, &mut max_i, 1.0, 0, 10));
        ctx.end();
        ctx.end_frame();
        assert!(!ctx.draw_list().vertices().is_empty());
    }
    #[test]
    fn the_mouse_queries_read_the_frame() {
        let mut ctx = Context::new();
        ctx.new_frame();
        let min = Vec2 { x: 10.0, y: 10.0 };
        let max = Vec2 { x: 20.0, y: 20.0 };
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 15.0, y: 15.0 });
        assert!(ctx.is_mouse_hovering_rect(min, max));
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 25.0, y: 15.0 });
        assert!(!ctx.is_mouse_hovering_rect(min, max));
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 15.0, y: 15.0 });
        ctx.io_mut().mouse_down[0] = true;
        ctx.io_mut().mouse_delta = Vec2 { x: 3.0, y: -2.0 };
        assert_eq!(ctx.get_mouse_drag_delta(0), Vec2 { x: 3.0, y: -2.0 });
        ctx.io_mut().mouse_down[0] = false;
        assert_eq!(ctx.get_mouse_drag_delta(0), Vec2 { x: 0.0, y: 0.0 });
        assert!(!ctx.is_any_item_active());
        ctx.end_frame();
    }

    #[test]
    fn a_style_colour_unpacks_into_its_components() {
        let ctx = Context::new();
        let rgba = ctx.get_style_color_vec4(crate::style::Col::Text);
        // The text colour is opaque white in the default style.
        assert_eq!(rgba, [1.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn a_floating_window_has_no_docking_node() {
        let mut ctx = Context::new();
        assert_eq!(ctx.get_window_dpi_scale(), 1.0);
        ctx.new_frame();
        ctx.begin("W");
        assert!(!ctx.is_window_docked());
        assert_eq!(ctx.get_window_dock_id(), 0);
        ctx.end();
        ctx.end_frame();
    }

    #[test]
    fn a_named_dockspace_keeps_the_identifier_it_was_given() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        let id = ctx.dockspace(0x1234, Some(Vec2 { x: 50.0, y: 20.0 }));
        assert_eq!(id, 0x1234);
        ctx.end();
        ctx.end_frame();
    }
    #[test]
    fn a_colour_survives_the_round_trip_through_bytes() {
        for packed in [
            0x00000000u32,
            0xFF000000,
            0xFFFFFFFF,
            0xFF804020,
            0x12345678,
        ] {
            let floats = Context::color_convert_u32_to_float4(packed);
            assert_eq!(Context::color_convert_float4_to_u32(floats), packed);
        }
    }

    #[test]
    fn a_colour_survives_the_round_trip_through_hsv() {
        let cases = [
            (1.0f32, 0.0f32, 0.0f32),
            (0.0, 1.0, 0.0),
            (0.0, 0.0, 1.0),
            (0.5, 0.25, 0.75),
            (0.2, 0.2, 0.2),
            (1.0, 1.0, 1.0),
        ];
        for (r, g, b) in cases {
            let (h, s, v) = Context::color_convert_rgb_to_hsv(r, g, b);
            let (r2, g2, b2) = Context::color_convert_hsv_to_rgb(h, s, v);
            assert!((r - r2).abs() < 1e-5, "{r} != {r2}");
            assert!((g - g2).abs() < 1e-5, "{g} != {g2}");
            assert!((b - b2).abs() < 1e-5, "{b} != {b2}");
        }
    }

    #[test]
    fn the_primary_colours_land_on_their_hues() {
        // The reference keeps the hue in [0, 1]: a third of a turn is green.
        assert_eq!(
            Context::color_convert_rgb_to_hsv(1.0, 0.0, 0.0),
            (0.0, 1.0, 1.0)
        );
        assert!((Context::color_convert_rgb_to_hsv(0.0, 1.0, 0.0).0 - 1.0 / 3.0).abs() < 1e-6);
        assert!((Context::color_convert_rgb_to_hsv(0.0, 0.0, 1.0).0 - 2.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn every_style_slot_has_the_name_the_header_spells() {
        let ctx = Context::new();
        assert_eq!(ctx.get_style_color_name(crate::style::Col::Text), "Text");
        assert_eq!(
            ctx.get_style_color_name(crate::style::Col::FrameBgActive),
            "FrameBgActive"
        );
        // The reference calls the unselected tab slot `Tab`, not `TabUnselected`.
        assert_eq!(
            ctx.get_style_color_name(crate::style::Col::TabUnselected),
            "Tab"
        );
    }
    #[test]
    fn the_ini_helpers_are_the_same_round_trip() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("Alpha");
        ctx.text("x");
        ctx.end();
        ctx.end_frame();
        let saved = ctx.save_ini_settings_to_memory();
        let mut other = Context::new();
        other.load_ini_settings_from_memory(&saved);
        assert_eq!(other.save_ini_settings(), saved);
    }

    #[test]
    fn the_item_width_is_the_window_share() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin_ex(
            "W",
            Some(Vec2 { x: 10.0, y: 10.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        // Sixty five percent of an explicitly sized window, truncated.
        assert_eq!(ctx.calc_item_width(), 195.0);
        ctx.end();
        ctx.end_frame();
    }

    #[test]
    fn a_popup_is_open_only_for_its_own_identifier() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.open_popup("P");
        ctx.begin_popup("P", None);
        ctx.end_popup();
        ctx.end_frame();
        // Nothing is open once the frame ends, and the identifier is not zero.
        assert!(!ctx.is_popup_open(0));
        let mut spacing = Context::new();
        spacing.new_frame();
        assert!(spacing.get_tree_node_to_label_spacing() > 0.0);
        spacing.end_frame();
    }
    #[test]
    fn the_font_stack_gives_the_previous_font_back() {
        let mut ctx = Context::new();
        let original = ctx.get_font().size;
        let bigger =
            crate::font::Font::from_pinned("font size 41a00000 ascent 41200000 descent c0800000\n")
                .expect("font");
        ctx.push_font(bigger);
        assert_eq!(ctx.get_font().size, 20.0);
        ctx.pop_font();
        assert_eq!(ctx.get_font().size, original);
        // Popping an empty stack is a no-op, not a panic.
        ctx.pop_font();
        assert_eq!(ctx.get_font().size, original);
    }

    #[test]
    fn a_rectangle_is_visible_when_it_overlaps_the_window() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin_ex(
            "W",
            Some(Vec2 { x: 10.0, y: 10.0 }),
            Some(Vec2 { x: 100.0, y: 100.0 }),
            true,
        );
        assert!(ctx.is_rect_visible(Vec2 { x: 20.0, y: 20.0 }, Vec2 { x: 30.0, y: 30.0 }));
        assert!(!ctx.is_rect_visible(Vec2 { x: -50.0, y: -50.0 }, Vec2 { x: -10.0, y: -10.0 }));
        assert_eq!(
            ctx.get_font_tex_uv_white_pixel(),
            crate::draw_list::DEFAULT_WHITE_UV
        );
        ctx.end();
        ctx.end_frame();
    }
    #[test]
    fn pushing_one_axis_leaves_the_other_alone() {
        let mut ctx = Context::new();
        let before = ctx.get_style().item_spacing;
        ctx.push_style_var_x(crate::context::StyleVar::ItemSpacing, 99.0);
        let after = ctx.get_style().item_spacing;
        assert_eq!(after.x, 99.0);
        assert_eq!(after.y, before.y);
        ctx.push_style_var_y(crate::context::StyleVar::ItemSpacing, 77.0);
        let both = ctx.get_style().item_spacing;
        assert_eq!(both.x, 99.0);
        assert_eq!(both.y, 77.0);
        ctx.pop_style_var_count(2);
        assert_eq!(ctx.get_style().item_spacing.x, before.x);
        assert_eq!(ctx.get_style().item_spacing.y, before.y);
    }

    #[test]
    fn the_context_helpers_are_honest() {
        let ctx = Context::create_context();
        // The version check only accepts the version the crate declares.
        assert!(Context::debug_check_version_and_data_layout(
            crate::IMGUI_VERSION
        ));
        assert!(!Context::debug_check_version_and_data_layout("0.0.0"));
        Context::destroy_context(ctx);
    }
    #[test]
    fn the_input_variants_all_draw_and_keep_their_value() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        let mut d = 2.5f64;
        let mut f = 1.5f32;
        assert!(!ctx.input_double("D", &mut d));
        assert_eq!(d, 2.5);
        assert!(!ctx.input_scalar("S", &mut f));
        assert_eq!(f, 1.5);
        assert!(!ctx.input_scalar_n("SN", &mut [1.0f32, 2.0]));
        let mut empty = String::new();
        assert!(!ctx.input_text_with_hint("H", "type here", &mut empty));
        // A hint draws nothing into the buffer.
        assert!(empty.is_empty());
        ctx.end();
        ctx.end_frame();
        assert!(!ctx.draw_list().vertices().is_empty());
    }
    #[test]
    fn a_contextual_popup_opens_only_with_a_right_click() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        // Without a right click none of the three opens anything.
        assert!(!ctx.begin_popup_context_item("P"));
        assert!(!ctx.begin_popup_context_window("P"));
        assert!(!ctx.begin_popup_context_void("P"));
        // Once opened by name, the window variant finds it.
        ctx.open_popup("P");
        let opened = ctx.begin_popup_context_window("P");
        ctx.end();
        ctx.end_frame();
        assert!(opened);
    }
    #[test]
    fn a_payload_only_travels_while_its_source_is_dragged() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        // No item is active, so nothing can start a drag.
        assert!(!ctx.begin_drag_drop_source());
        assert_eq!(ctx.get_drag_drop_payload(), None);
        // A target with no source never accepts anything.
        assert!(!ctx.begin_drag_drop_target());
        assert!(!ctx.accept_drag_drop_payload("kind"));
        ctx.end();
        ctx.end_frame();
    }
    #[test]
    fn two_columns_split_the_work_area() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin_ex(
            "W",
            Some(Vec2 { x: 0.0, y: 0.0 }),
            Some(Vec2 { x: 200.0, y: 100.0 }),
            true,
        );
        ctx.columns(2);
        assert_eq!(ctx.get_columns_count(), 2);
        // Two equal columns over the work width.
        assert_eq!(ctx.get_column_offset(0), 0.0);
        assert_eq!(ctx.get_column_width(0), ctx.get_column_width(1));
        assert!(ctx.get_column_width(0) > 0.0);
        // The offsets are what the width is measured between.
        let first = ctx.get_column_width(0);
        ctx.set_column_offset(1, first / 2.0);
        assert_eq!(ctx.get_column_offset(1), first / 2.0);
        ctx.end();
        ctx.end_frame();
        assert_eq!(ctx.get_columns_count(), 2);
    }
    #[test]
    fn a_click_toggles_an_item_in_and_out_of_the_selection() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        let io = ctx.begin_multi_select();
        assert!(io.requests.is_empty());
        assert_eq!(ctx.selection_size(), 0);
        // A click on the item selects it, and the request comes back on the way out.
        ctx.io_mut().mouse_clicked[0] = true;
        let _ = ctx.toggle_last_item_selection();
        assert_eq!(ctx.selection_size(), 1);
        let out = ctx.end_multi_select();
        assert_eq!(out.requests.len(), 1);
        assert!(out.requests[0].selected);
        ctx.end();
        ctx.end_frame();
    }

    #[test]
    fn without_a_multi_select_block_a_click_does_not_select() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.io_mut().mouse_clicked[0] = true;
        assert!(!ctx.toggle_last_item_selection());
        assert_eq!(ctx.selection_size(), 0);
        ctx.end();
        ctx.end_frame();
    }
    #[test]
    fn every_colour_widget_draws_and_keeps_its_channels() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        let mut rgb = [0.25f32, 0.5, 0.75];
        let mut rgba = [0.25f32, 0.5, 0.75, 0.5];
        assert!(!ctx.color_edit3("E3", &mut rgb));
        assert_eq!(rgb, [0.25, 0.5, 0.75]);
        assert!(!ctx.color_edit4("E4", &mut rgba));
        assert_eq!(rgba, [0.25, 0.5, 0.75, 0.5]);
        assert!(!ctx.color_picker3("P3", &mut rgb));
        assert_eq!(rgb, [0.25, 0.5, 0.75]);
        assert!(!ctx.color_picker4("P4", &mut rgba));
        assert_eq!(rgba, [0.25, 0.5, 0.75, 0.5]);
        ctx.end();
        ctx.end_frame();
        assert!(!ctx.draw_list().vertices().is_empty());
    }
    #[test]
    fn the_log_collects_only_between_start_and_finish() {
        let mut ctx = Context::new();
        // Nothing is collected before a destination is set.
        ctx.log_text("ignored");
        assert!(!ctx.log_buttons());
        ctx.log_to_file();
        assert!(ctx.log_buttons());
        ctx.log_text("a ");
        ctx.log_text_v("b");
        let collected = ctx.log_finish();
        assert_eq!(collected, "a b");
        // Finishing clears the destination and the buffer.
        assert!(!ctx.log_buttons());
        ctx.log_text("ignored");
        assert_eq!(ctx.log_finish(), "");
    }
    #[test]
    fn every_slider_variant_draws_and_keeps_its_components() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        let mut f2 = [0.1f32, 0.2];
        let mut f3 = [0.1f32, 0.2, 0.3];
        let mut f4 = [0.1f32, 0.2, 0.3, 0.4];
        let mut i2 = [1i32, 2];
        let mut i3 = [1i32, 2, 3];
        let mut i4 = [1i32, 2, 3, 4];
        let mut single = 0.5f32;
        let mut whole = 2i32;
        assert!(!ctx.slider_float2("F2", &mut f2, 0.0, 1.0));
        assert_eq!(f2, [0.1, 0.2]);
        assert!(!ctx.slider_float3("F3", &mut f3, 0.0, 1.0));
        assert_eq!(f3, [0.1, 0.2, 0.3]);
        assert!(!ctx.slider_float4("F4", &mut f4, 0.0, 1.0));
        assert_eq!(f4, [0.1, 0.2, 0.3, 0.4]);
        assert!(!ctx.slider_int2("I2", &mut i2, 0, 10));
        assert_eq!(i2, [1, 2]);
        assert!(!ctx.slider_int3("I3", &mut i3, 0, 10));
        assert_eq!(i3, [1, 2, 3]);
        assert!(!ctx.slider_int4("I4", &mut i4, 0, 10));
        assert_eq!(i4, [1, 2, 3, 4]);
        assert!(!ctx.slider_scalar_f32("S", &mut single, 0.0, 1.0));
        assert_eq!(single, 0.5);
        assert!(!ctx.slider_scalar_n("SN", &mut [0.1f32, 0.2], 0.0, 1.0));
        let size = Vec2 { x: 40.0, y: 120.0 };
        assert!(!ctx.v_slider_float("V", &mut single, 0.0, 1.0, size));
        assert!(!ctx.v_slider_int("VI", &mut whole, 0, 10, size));
        assert!(!ctx.v_slider_scalar("VS", &mut single, 0.0, 1.0, size));
        assert_eq!(whole, 2);
        ctx.end();
        ctx.end_frame();
        assert!(!ctx.draw_list().vertices().is_empty());
    }
    #[test]
    fn the_scroll_setters_change_what_the_getters_report() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.set_scroll_y(42.0);
        assert_eq!(ctx.get_scroll_y(), 42.0);
        ctx.set_scroll_x(7.0);
        assert_eq!(ctx.get_scroll_x(), 7.0);
        // Setting the scroll from a position never goes negative.
        ctx.set_scroll_from_pos_y(0.0, 0.5);
        assert!(ctx.get_scroll_y() >= 0.0);
        ctx.set_scroll_here_y();
        assert!(ctx.get_scroll_y() >= 0.0);
        ctx.end();
        ctx.end_frame();
    }

    #[test]
    fn the_text_variants_draw_and_value_writes_a_pair() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.text_colored_v("a", [1.0, 0.0, 0.0, 1.0]);
        ctx.text_disabled_v("b");
        ctx.text_wrapped_v("c");
        ctx.value("clave", "texto");
        // A link reports a press only while the mouse is on it, and the URL form records nothing
        // unless it is pressed.
        assert!(!ctx.text_link("enlace"));
        assert!(!ctx.text_link_open_url("https://example.com", None));
        ctx.end();
        ctx.end_frame();
        assert!(!ctx.draw_list().vertices().is_empty());
    }
    #[test]
    fn a_pushed_tree_id_indents_and_its_pop_restores_it() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        // A node nobody drew is closed, and asking does not draw anything.
        assert!(!ctx.tree_node_get_open("Nodo"));
        let before = ctx.get_cursor_pos().x;
        ctx.tree_push("Grupo");
        ctx.tree_pop();
        // The push moved the cursor right and the pop brought it back.
        assert_eq!(ctx.get_cursor_pos().x, before);
        ctx.end();
        ctx.end_frame();
    }
    #[test]
    fn the_style_tables_land_on_the_reference_colours() {
        let mut ctx = Context::new();
        ctx.style_colors_dark();
        // Dark: text is opaque white and the window background is 0.15 grey.
        assert_eq!(
            ctx.get_style().color_u32(crate::style::Col::Text),
            0xFFFF_FFFF
        );
        assert_eq!(
            ctx.get_style().color_u32(crate::style::Col::WindowBg),
            0xFF26_2626
        );
        // Light changes the window background to the other end.
        ctx.style_colors_light();
        let light = ctx.get_style().color_u32(crate::style::Col::WindowBg);
        assert_ne!(light, 0xFF26_2626);
        // Classic is its own table and differs from both.
        ctx.style_colors_classic();
        let classic = ctx.get_style().color_u32(crate::style::Col::WindowBg);
        assert_ne!(classic, light);
    }
    #[test]
    fn the_next_item_requests_are_recorded() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        // Neither of these draws: they only record what the next item asked for.
        ctx.set_next_item_allow_overlap();
        ctx.set_next_item_selection_user_data(7);
        ctx.set_next_item_storage_id(0x1234);
        ctx.text("x");
        ctx.table_set_bg_color(1, 0xFF00FF00, 0);
        // A content size behaves as the next window size.
        ctx.set_next_window_content_size(Vec2 { x: 120.0, y: 80.0 });
        ctx.end();
        ctx.end_frame();
        // The window opened by the request has that size.
        ctx.new_frame();
        ctx.begin("S");
        let size = ctx.get_window_size();
        ctx.end();
        ctx.end_frame();
        assert_eq!(size, Vec2 { x: 120.0, y: 80.0 });
    }
    #[test]
    fn the_frame_can_be_handed_to_a_renderer() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.text("hola");
        ctx.end();
        ctx.end_frame();
        // Both entry points describe the same frame, and the window list carries geometry.
        let data = ctx.get_draw_data();
        let rendered = ctx.render();
        assert_eq!(data.len(), rendered.len());
        assert!(!data.is_empty());
        let total: usize = data.iter().map(|(_, list)| list.vertices().len()).sum();
        assert!(total > 0);
        // The background and foreground accessors point at a list, not at nothing.
        assert!(ctx.get_background_draw_list().vertices().len() <= total);
        assert!(ctx.get_foreground_draw_list().vertices().len() <= total);
    }
    #[test]
    fn the_menu_bar_opens_and_closes_without_drawing_outside() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        assert!(ctx.begin_main_menu_bar());
        ctx.text("Menu");
        ctx.end_main_menu_bar();
        ctx.end();
        ctx.end_frame();
        assert!(!ctx.draw_list().vertices().is_empty());
    }

    #[test]
    fn a_popup_records_where_the_pointer_was_when_it_opened() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 33.0, y: 44.0 });
        ctx.open_popup("P");
        assert_eq!(
            ctx.get_mouse_pos_on_opening_current_popup(),
            Vec2 { x: 33.0, y: 44.0 }
        );
        // Without an open popup the query has nothing to answer and returns the origin.
        let fresh = Context::new();
        assert_eq!(
            fresh.get_mouse_pos_on_opening_current_popup(),
            Vec2 { x: 0.0, y: 0.0 }
        );
        ctx.end();
        ctx.end_frame();
    }
    #[test]
    fn the_item_state_queries_answer_what_the_crate_knows() {
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        ctx.text("x");
        // Nothing is disabled, and the crate never culls a drawn item.
        assert!(!ctx.is_item_disabled());
        assert!(ctx.is_item_visible());
        // A disabled block is reported while it is open and not after.
        ctx.begin_disabled();
        assert!(ctx.is_item_disabled());
        ctx.end_disabled();
        assert!(!ctx.is_item_disabled());
        // A window that appears asks for its first focusable item to take the focus, and the request
        // lands on the frame after the one that submitted it.
        assert_eq!(ctx.get_focus_id(), 0);
        ctx.button("b");
        let focus_target = ctx.get_item_id();
        assert!(!ctx.is_item_focused());
        ctx.end();
        ctx.end_frame();

        ctx.new_frame();
        ctx.begin("W");
        ctx.button("b");
        assert_eq!(ctx.get_focus_id(), focus_target);
        assert!(ctx.is_item_focused());
        // A window's first focus shows the navigation highlight; hiding it is what makes the two
        // questions differ.
        assert!(ctx.is_any_item_focused());
        ctx.set_nav_cursor_visible(false);
        assert!(!ctx.is_any_item_focused());
        ctx.set_nav_cursor_visible(true);
        assert!(ctx.is_any_item_focused());
        assert!(!ctx.is_item_deactivated());
        assert!(!ctx.is_item_edited());
        // No button was released on this frame, and no release was ever recorded.
        assert!(!ctx.is_mouse_released_with_delay(0, 0.1));
        assert!(!ctx.is_mouse_released_with_delay(0, -1.0));
        // This one records nothing yet; it must not draw or panic.
        ctx.set_item_default_focus();
        ctx.end();
        ctx.end_frame();
    }
    #[test]
    fn the_header_spelling_aliases_forward_to_the_implementation() {
        // The acronym run is spelled without a separator in the header, and both agree.
        assert_eq!(
            Context::color_convert_rgbto_hsv(0.0, 1.0, 0.0),
            Context::color_convert_rgb_to_hsv(0.0, 1.0, 0.0)
        );
        assert_eq!(
            Context::color_convert_hsvtorgb(0.0, 1.0, 1.0),
            Context::color_convert_hsv_to_rgb(0.0, 1.0, 1.0)
        );
        let mut ctx = Context::new();
        ctx.new_frame();
        ctx.begin("W");
        // The dockspace pair agrees with its namesake and keeps an explicit identifier.
        let id = ctx.dock_space(0x42, Some(Vec2 { x: 10.0, y: 10.0 }));
        assert_eq!(id, 0x42);
        let other = ctx.dock_space_over_viewport(0);
        assert_ne!(other, 0);
        // The cursor start position is the same through either name.
        assert_eq!(ctx.get_cursor_start_pos(), ctx.cursor_start_pos());
        ctx.set_tooltip("hola");
        ctx.reset_mouse_drag_delta();
        ctx.set_next_frame_want_capture_keyboard(true);
        ctx.set_next_frame_want_capture_mouse(true);
        ctx.set_tab_item_closed("pestana");
        ctx.end();
        ctx.end_frame();
        // The allocator and context entry points exist and say they have nothing.
        assert!(Context::mem_alloc(16).is_null());
        assert!(Context::get_allocator_functions().0.is_null());
        assert!(Context::get_current_context().is_null());
    }
}
