//! Conformance scenarios and the text dump both implementations must produce.
//!
//! The dump is the contract: `tools/conformance/driver.cpp` prints it from the C++ reference and
//! `tests/golden/` stores that output. The Rust side must reproduce it byte for byte.
//!
//! Floats are printed as the hexadecimal bit pattern, never as decimal text: it makes the diff
//! exact and immune to formatting differences between `printf` and `format!`.

pub mod sha256;

use oxidized_imgui::WindowFlags;
use oxidized_imgui::{DrawList, IMGUI_VERSION, IMGUI_VERSION_NUM, Vec2};

/// `ImDrawListSharedData::TexUvWhitePixel` of the reference's default atlas at pixel density 1.
///
/// This is an input, not something this crate computes: the reference reads it from the font
/// atlas. It is pinned here with the value the driver prints, so the geometry comparison is fair.
/// When the font atlas lands (roadmap F4) it will be derived instead.
pub const WHITE_UV: Vec2 = Vec2 {
    x: 0.000_976_562_5,
    y: 0.003_906_25,
};

/// Every scenario this harness knows, by the name the driver prints.
pub const SCENARIOS: &[&str] = &[
    "prim_rect_uv",
    "prim_rect",
    "rect_filled",
    "line_h",
    "rect_stroke",
    "window_layout",
    "io_mouse_events",
    "io_keyboard_events",
    "io_text_events",
    "text_clip",
    "input_text",
    "input_text_edit",
    "input_text_clipboard",
    "input_text_mouse_undo",
    "font_metrics",
    "clip_stack",
    "cmd_split",
    "aa_circles",
    "tables_basic",
    "tables_headers",
    "tables_rowbg",
    "tables_cellbg",
    "tables_borders",
    "tables_row_height",
    "tables_borders_outer",
    "tables_stretch",
    "tables_stretch_weights",
    "tables_set_column",
    "tables_names",
    "tables_header_id",
    "tables_clip",
    "tables_auto_width",
    "tables_header_inrow",
    "tables_column_flags",
    "tables_rowbg_headers",
    "tables_next_column",
    "tables_header_hover",
    "checkbox",
    "radio_button",
    "table_widths",
    "table_auto_widths",
    "table_row_flags",
    "slider_draw",
    "slider_label",
    "slider_int",
    "color_button",
    "slider_angle",
    "input_int",
    "input_float",
    "checkbox_flags",
    "plot_histogram",
    "image",
    "image_button",
    "list_box",
    "input_text_multiline",
    "tab_bar_empty",
    "tab_bar_empty_small",
    "tab_bar_cursor",
    "tab_bar_offset",
    "tab_item",
    "tab_item_two",
    "tab_item_hover",
    "value_helpers",
    "plot_lines",
    "io_events",
    "tables_freeze",
    "tables_header_menu",
    "tables_header_active",
    "tables_hovered",
    "tables_stretch_prop",
    "tables_row_bg_color",
    "tables_column_bounds",
    "tables_cell_bg_twice",
    "tables_column_hovered_flag",
    "tables_sort_specs",
    "tables_sort_tristate",
    "tables_reorder",
    "tables_scroll_child",
    "tables_scroll_bar",
    "tables_scroll_wheel",
    "tables_scroll_drag",
    "tables_rowbg_two_columns",
    "tables_column_enabled",
    "text_wrapped",
    "menu_item_check",
    "ini_save",
    "group",
    "align_text_frame_padding",
    "layout_indent",
    "windows_queries",
    "frame_capture",
    "table_ini_save",
    "text_newlines",
    "ime_input_queue",
    "input_text_label",
    "window_size_constraints",
    "window_pos_cond",
    "tables_borders_scroll",
    "tables_sort_multi",
    "tables_sort_arrow",
    "tables_sort_click",
    "tables_column_sorted_flag",
    "tables_after_end",
    "text_draw",
    "button",
    "widgets_basic",
    "slider_basic",
    "style_defaults",
    "aa_rect",
    "aa_round_rect",
    "aa_line",
    "aa_strokes",
    "aa_bevel",
    "arc_steps",
    "bezier_points",
    "aa_polyline",
    "aa_border",
    "button_draw",
    "window_bg",
    "window_border",
    "window_title",
    "window_icons",
    "window_icons_states",
    "window_icons_drag",
    "windows_order",
    "windows_move",
    "windows_focus",
    "windows_collapse_api",
    "windows_set_pos",
    "windows_set_size",
    "separator",
    "separator_text",
    "menu_bar_separator",
    "disabled",
    "bullet",
    "progress_bar",
    "text_colors",
    "label_text",
    "bullet_text",
    "separator_text_empty",
    "spacing",
    "new_line",
    "indent",
    "invisible_button",
    "windows_set_collapsed",
    "windows_set_focus",
    "cursor_pos",
    "window_bg_alpha",
    "item_heights",
    "cursor_pos_xy",
    "drag_float",
    "item_width",
    "content_avail",
    "style_color",
    "style_var",
    "style_var_alpha",
    "calc_text_size",
    "set_next_item_open",
    "close_current_popup",
    "small_button",
    "child_scroll_flags",
    "about_window",
    "text_link",
    "tables_column_width",
    "user_guide",
    "same_line_offset",
    "arrow_button",
    "rect_filled_aa",
    "progress_bar_indeterminate",
    "window_scroll",
    "window_scrollbar",
    "window_scrollbar_drag",
    "window_wheel",
    "window_autosize",
    "window_autosize_change",
    "window_wheel_lock",
    "window_hscrollbar",
    "window_scrollbar_page",
    "window_min_size",
    "window_resize_grips",
    "window_resize_drag",
    "window_resize_edges",
    "window_resize_cursor",
    "window_resize_autofit",
    "collapsing_header",
    "tree_node",
    "child_region",
    "selectable",
    "popup",
    "popup_click",
    "combo",
    "tooltip",
    "menu_bar",
    "submenu",
    "cmd_offsets",
    "scene_window_button",
    "button_states",
    "button_border",
];

const COL: u32 = 0xFFFF_0000; // IM_COL32(0, 0, 255, 255)

/// Builds the draw list for a scenario. `None` when the name is unknown.
pub fn scene(name: &str) -> Option<DrawList> {
    let mut list = DrawList::new();
    list.white_uv = WHITE_UV;
    match name {
        // Explicit UVs: no atlas involved at all.
        "prim_rect_uv" => list.prim_rect_uv(
            Vec2 { x: 10.0, y: 20.0 },
            Vec2 { x: 30.0, y: 50.0 },
            Vec2 { x: 0.25, y: 0.5 },
            Vec2 { x: 0.75, y: 1.0 },
            COL,
        ),
        // White-pixel UV, from the pinned atlas value.
        "prim_rect" => list.prim_rect(Vec2 { x: 10.0, y: 20.0 }, Vec2 { x: 30.0, y: 50.0 }, COL),
        // Public API: pixel-aligned, no rounding, no anti-aliasing.
        "rect_filled" => {
            list.add_rect_filled(Vec2 { x: 10.0, y: 20.0 }, Vec2 { x: 30.0, y: 50.0 }, COL)
        }
        // Public API: horizontal line, default inside stroke, one pixel thick.
        "line_h" => list.add_line_h(10.0, 30.0, 20.0, COL, 1.0),
        // Closed path with the inside stroke: a one-pixel border around a rectangle.
        "rect_stroke" => {
            list.white_uv = WHITE_UV;
            list.fringe_scale = 1.0;
            list.add_rect_stroke(
                Vec2 { x: 10.0, y: 10.0 },
                Vec2 { x: 60.0, y: 50.0 },
                COL,
                1.0,
            );
            list.add_rect_stroke(
                Vec2 { x: 80.0, y: 10.0 },
                Vec2 { x: 140.0, y: 50.0 },
                COL,
                3.0,
            );
            // Fractional coordinates take the closed inside-stroked polyline instead.
            list.add_rect_stroke(
                Vec2 { x: 150.5, y: 10.25 },
                Vec2 { x: 200.5, y: 50.75 },
                COL,
                1.0,
            );
        }
        "aa_border" => {
            list.white_uv = WHITE_UV;
            list.fringe_scale = 1.0;
            list.add_rect_border_inside_aa(
                Vec2 { x: 10.5, y: 10.25 },
                Vec2 { x: 60.5, y: 45.75 },
                COL,
                1.0,
            );
        }
        "aa_polyline" => {
            list.white_uv = WHITE_UV;
            list.fringe_scale = 1.0;
            let points = [
                Vec2 { x: 10.5, y: 10.25 },
                Vec2 { x: 60.5, y: 45.75 },
                Vec2 { x: 120.25, y: 20.5 },
            ];
            list.add_polyline_aa_miter(&points, COL, 3.0);
        }
        "aa_bevel" => {
            list.white_uv = WHITE_UV;
            list.fringe_scale = 1.0;
            let points = [
                Vec2 { x: 10.5, y: 50.25 },
                Vec2 { x: 200.5, y: 20.5 },
                Vec2 { x: 200.5, y: 80.5 },
            ];
            list.add_convex_poly_filled_aa(&points, COL);
        }
        "aa_line" => {
            list.white_uv = WHITE_UV;
            list.fringe_scale = 1.0;
            list.add_line_aa(
                Vec2 { x: 10.0, y: 10.0 },
                Vec2 { x: 50.0, y: 30.0 },
                COL,
                1.0,
            );
            list.add_line_aa(
                Vec2 { x: 10.0, y: 10.0 },
                Vec2 { x: 50.0, y: 30.0 },
                COL,
                2.0,
            );
        }
        "aa_rect" => {
            list.white_uv = WHITE_UV;
            list.fringe_scale = 1.0;
            list.add_rect_filled_aa(Vec2 { x: 10.5, y: 20.25 }, Vec2 { x: 60.5, y: 50.75 }, COL);
        }
        _ => return None,
    }
    Some(list)
}

/// The text form compared against the reference.
pub fn dump(scenario: &str, list: &DrawList) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str(&format!("scenario {scenario}\n"));
    out.push_str(&format!(
        "white_uv {:08x} {:08x}\n",
        bits(list.white_uv.x),
        bits(list.white_uv.y)
    ));

    out.push_str(&format!("cmd_count {}\n", list.cmd_buffer.len()));
    for (i, cmd) in list.cmd_buffer.iter().enumerate() {
        out.push_str(&format!(
            "cmd {i} clip {:08x} {:08x} {:08x} {:08x} elems {} vtxoff {} idxoff {}\n",
            bits(cmd.clip_rect[0]),
            bits(cmd.clip_rect[1]),
            bits(cmd.clip_rect[2]),
            bits(cmd.clip_rect[3]),
            cmd.elem_count,
            cmd.vtx_offset,
            cmd.idx_offset,
        ));
    }

    out.push_str(&format!("vtx_count {}\n", list.vtx_buffer.len()));
    for (i, v) in list.vtx_buffer.iter().enumerate() {
        out.push_str(&format!(
            "vtx {i} pos {:08x} {:08x} uv {:08x} {:08x} col {:08x}\n",
            bits(v.pos.x),
            bits(v.pos.y),
            bits(v.uv.x),
            bits(v.uv.y),
            v.col,
        ));
    }

    out.push_str(&format!("idx_count {}\n", list.idx_buffer.len()));
    for idx in &list.idx_buffer {
        out.push_str(&format!("idx {idx}\n"));
    }
    out
}

/// The `window_layout` scenario: style values, a fixed-size window, two items and a same-line
/// item, then the window's remembered position on the next frame.
pub fn window_layout_dump() -> String {
    use oxidized_imgui::Context;

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_layout\n");

    let style = ctx.style();
    out.push_str(&format!(
        "style wp {:08x} {:08x} is {:08x} {:08x} fp {:08x} {:08x}\n",
        bits(style.window_padding.x),
        bits(style.window_padding.y),
        bits(style.item_spacing.x),
        bits(style.item_spacing.y),
        bits(style.frame_padding.x),
        bits(style.frame_padding.y),
    ));

    let pos = Vec2 { x: 60.0, y: 60.0 };
    let size = Vec2 { x: 300.0, y: 200.0 };
    ctx.begin_frame();
    ctx.begin_window("W", Some(pos), Some(size));

    let w = ctx.window();
    out.push_str(&format!(
        "w0 pos {:08x} {:08x}\n",
        bits(w.pos.x),
        bits(w.pos.y)
    ));
    out.push_str(&format!(
        "w0 size {:08x} {:08x}\n",
        bits(w.size.x),
        bits(w.size.y)
    ));
    let content = ctx.content_avail();
    out.push_str(&format!(
        "w0 content {:08x} {:08x}\n",
        bits(content.x),
        bits(content.y)
    ));
    let cursor = ctx.cursor_screen_pos();
    out.push_str(&format!(
        "w0 cursor {:08x} {:08x}\n",
        bits(cursor.x),
        bits(cursor.y)
    ));

    ctx.dummy(Vec2 { x: 100.0, y: 20.0 });
    let min = ctx.item_rect_min();
    let max = ctx.item_rect_max();
    out.push_str(&format!(
        "w0 item0 min {:08x} {:08x}\n",
        bits(min.x),
        bits(min.y)
    ));
    out.push_str(&format!(
        "w0 item0 max {:08x} {:08x}\n",
        bits(max.x),
        bits(max.y)
    ));
    let cursor = ctx.cursor_screen_pos();
    out.push_str(&format!(
        "w0 cursor_after0 {:08x} {:08x}\n",
        bits(cursor.x),
        bits(cursor.y)
    ));

    ctx.same_line();
    let cursor = ctx.cursor_screen_pos();
    out.push_str(&format!(
        "w0 sameline {:08x} {:08x}\n",
        bits(cursor.x),
        bits(cursor.y)
    ));

    ctx.dummy(Vec2 { x: 50.0, y: 10.0 });
    let min = ctx.item_rect_min();
    let max = ctx.item_rect_max();
    out.push_str(&format!(
        "w0 item1 min {:08x} {:08x}\n",
        bits(min.x),
        bits(min.y)
    ));
    out.push_str(&format!(
        "w0 item1 max {:08x} {:08x}\n",
        bits(max.x),
        bits(max.y)
    ));
    let cursor = ctx.cursor_screen_pos();
    out.push_str(&format!(
        "w0 cursor_after1 {:08x} {:08x}\n",
        bits(cursor.x),
        bits(cursor.y)
    ));
    ctx.end_window();

    // Second frame: no explicit size, the window keeps what it had.
    ctx.begin_window("W", None, None);
    let w = ctx.window();
    out.push_str(&format!(
        "w1 pos {:08x} {:08x}\n",
        bits(w.pos.x),
        bits(w.pos.y)
    ));
    out.push_str(&format!(
        "w1 size {:08x} {:08x}\n",
        bits(w.size.x),
        bits(w.size.y)
    ));
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `io_mouse_events` scenario: five frames of raw mouse input, printing what `begin_frame`
/// derives from it (rounded position, delta, click, release, down duration, click count).
pub fn io_mouse_dump() -> String {
    use oxidized_imgui::Context;

    let frames: [(f32, f32, bool); 5] = [
        (10.5, 20.5, false),
        (12.7, 22.2, true),
        (14.0, 24.0, true),
        (14.0, 24.0, false),
        (14.0, 24.0, true),
    ];

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario io_mouse_events\n");

    for (i, (x, y, down)) in frames.iter().enumerate() {
        {
            let io = ctx.io_mut();
            io.delta_time = 0.1;
            io.mouse_pos = Some(Vec2 { x: *x, y: *y });
            io.mouse_down[0] = *down;
        }
        ctx.begin_frame();

        let io = ctx.io();
        let pos = io.mouse_pos.unwrap_or_default();
        out.push_str(&format!(
            "f{i} pos {:08x} {:08x} delta {:08x} {:08x} clk {} rel {} count {} dur {:08x}\n",
            bits(pos.x),
            bits(pos.y),
            bits(io.mouse_delta.x),
            bits(io.mouse_delta.y),
            io.mouse_clicked[0] as u8,
            io.mouse_released[0] as u8,
            io.mouse_clicked_count[0],
            bits(io.mouse_down_duration[0]),
        ));
        ctx.end_frame();
    }
    out
}

/// The `io_keyboard_events` scenario: queued key events, a duplicate, two different keys in one
/// frame, the derived down durations and the modifier flags.
pub fn io_keyboard_dump() -> String {
    use oxidized_imgui::{Context, Key};

    let frames: [&[(Key, bool)]; 9] = [
        &[],
        &[(Key::A, true)],
        &[],
        &[(Key::A, false), (Key::A, false)],
        &[(Key::LeftCtrl, true), (Key::A, true)],
        &[(Key::LeftCtrl, false), (Key::A, false)],
        &[],
        &[(Key::ModCtrl, true)],
        &[(Key::ModCtrl, false)],
    ];

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario io_keyboard_events\n");

    for (i, events) in frames.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        for (key, down) in events.iter() {
            ctx.io_mut().add_key_event(*key, *down);
        }
        ctx.begin_frame();

        let io = ctx.io();
        let a = io.key_data(Key::A);
        let ctrl = io.key_data(Key::LeftCtrl);
        out.push_str(&format!(
            "f{i} t {:08x} a_down {} a_dur {:08x} a_press {} ctrl_down {} ctrl_dur {:08x} ctrl_press {} mods {}{}{}{}\n",
            bits(ctx.time() as f32),
            a.down as u8,
            bits(a.down_duration),
            io.is_key_pressed(Key::A) as u8,
            ctrl.down as u8,
            bits(ctrl.down_duration),
            io.is_key_pressed(Key::LeftCtrl) as u8,
            io.key_ctrl as u8,
            io.key_shift as u8,
            io.key_alt as u8,
            io.key_super as u8,
        ));
        ctx.end_frame();
    }
    out
}

/// The `io_text_events` scenario: the character queue, and the press/release/repeat timeline of a
/// key held across the repeat delay.
pub fn io_text_dump() -> String {
    use oxidized_imgui::{Context, Key};

    const LA_DOWN: &[(Key, bool)] = &[(Key::LeftArrow, true)];
    const LA_UP: &[(Key, bool)] = &[(Key::LeftArrow, false)];
    const MOD_TAB_DOWN: &[(Key, bool)] = &[(Key::ModCtrl, true), (Key::Tab, true)];
    const MOD_TAB_UP: &[(Key, bool)] = &[(Key::ModCtrl, false), (Key::Tab, false)];
    const LEFT_CTRL_DOWN: &[(Key, bool)] = &[(Key::LeftCtrl, true)];
    const LEFT_CTRL_UP: &[(Key, bool)] = &[(Key::LeftCtrl, false)];
    const F1_DOWN: &[(Key, bool)] = &[(Key::F1, true)];
    const KEYPAD_ENTER_DOWN: &[(Key, bool)] = &[(Key::KeypadEnter, true)];
    const ENTER_DOWN: &[(Key, bool)] = &[(Key::Enter, true)];
    const ESCAPE_DOWN: &[(Key, bool)] = &[(Key::Escape, true)];

    // The same frames as the driver: characters first, then a key held for eleven frames at 0.05 s
    // (which crosses io.KeyRepeatDelay, 0.275) and released, then the modifiers and a key sample.
    let frames: [(&[(Key, bool)], &str); 23] = [
        (&[], ""),
        (&[], "ab"),
        (&[], ""),
        (&[], "é😀"),
        (LA_DOWN, ""),
        (&[], ""),
        (&[], ""),
        (&[], ""),
        (&[], ""),
        (&[], ""),
        (&[], ""),
        (&[], ""),
        (&[], ""),
        (LA_UP, ""),
        (&[], ""),
        (MOD_TAB_DOWN, ""),
        (MOD_TAB_UP, ""),
        (LEFT_CTRL_DOWN, ""),
        (LEFT_CTRL_UP, ""),
        (F1_DOWN, ""),
        (KEYPAD_ENTER_DOWN, ""),
        (ENTER_DOWN, ""),
        (ESCAPE_DOWN, ""),
    ];

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario io_text_events\n");

    for (i, (events, chars)) in frames.iter().enumerate() {
        ctx.io_mut().delta_time = 0.05;
        for (key, down) in events.iter() {
            ctx.io_mut().add_key_event(*key, *down);
        }
        if !chars.is_empty() {
            ctx.io_mut().add_input_characters_utf8(chars);
        }
        ctx.begin_frame();

        let time = bits(ctx.time() as f32);
        let io = ctx.io();
        let la = io.key_data(Key::LeftArrow);
        out.push_str(&format!(
            "f{i} t {time:08x} chars {} la_down {} la_press {} la_rep {} la_rel {} la_dur {:08x} \
             la_prev {:08x} mods {}{}{}{} down {}{}{}{}{}{}\n",
            io.input_queue_characters.len(),
            la.down as u8,
            io.is_key_pressed(Key::LeftArrow) as u8,
            io.is_key_pressed_repeat(Key::LeftArrow) as u8,
            io.is_key_released(Key::LeftArrow) as u8,
            bits(la.down_duration),
            bits(la.down_duration_prev),
            io.key_ctrl as u8,
            io.key_shift as u8,
            io.key_alt as u8,
            io.key_super as u8,
            io.is_key_down(Key::Tab) as u8,
            io.is_key_down(Key::F1) as u8,
            io.is_key_down(Key::KeypadEnter) as u8,
            io.is_key_down(Key::Enter) as u8,
            io.is_key_down(Key::Escape) as u8,
            io.is_key_down(Key::LeftCtrl) as u8,
        ));
        for c in &io.input_queue_characters {
            out.push_str(&format!("c {:04x}\n", *c as u32));
        }
        ctx.end_frame();
    }
    out
}

/// The `text_clip` scenario: `ImDrawList::AddText` under different `cpu_fine_clip_rect` values,
/// which trim the quads and their texture coordinates in software.
pub fn text_clip_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    // The atlas is only stable inside the process that baked it, so the table travels with the
    // scenario as a fixture written by the same reference run that produced the golden.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/text_clip.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("text_clip fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let size = font.size;

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font.clone());
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    const COL: u32 = 0xFFFF_FFFF;
    let clip_rect = |min: Vec2, max: Vec2| (min, max);
    {
        let list = ctx.draw_list_mut();
        // No fine clip: the control, every glyph whole.
        list.add_text(&font, size, Vec2 { x: 68.0, y: 70.0 }, COL, "Hello");
        // Cut on both sides, through the middle of the first and last glyphs.
        list.add_text_clipped(
            &font,
            size,
            Vec2 { x: 68.0, y: 90.0 },
            COL,
            "Hello",
            clip_rect(Vec2 { x: 70.0, y: 0.0 }, Vec2 { x: 96.0, y: 720.0 }),
        );
        // Cut on both sides vertically.
        list.add_text_clipped(
            &font,
            size,
            Vec2 { x: 68.0, y: 110.0 },
            COL,
            "Hello",
            clip_rect(
                Vec2 { x: 0.0, y: 112.0 },
                Vec2 {
                    x: 1280.0,
                    y: 116.0,
                },
            ),
        );
        // Entirely below the text: the fast-forward consumes the line.
        list.add_text_clipped(
            &font,
            size,
            Vec2 { x: 68.0, y: 130.0 },
            COL,
            "Hello",
            clip_rect(
                Vec2 { x: 0.0, y: 200.0 },
                Vec2 {
                    x: 1280.0,
                    y: 300.0,
                },
            ),
        );
        // Entirely to the left of the text.
        list.add_text_clipped(
            &font,
            size,
            Vec2 { x: 100.0, y: 150.0 },
            COL,
            "Hello",
            clip_rect(Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 50.0, y: 720.0 }),
        );
    }
    let out = dump("text_clip", ctx.draw_list());
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `input_text` scenario: a single-line field across a click, a second click that moves the
/// caret, and a click elsewhere that releases it.
pub fn input_text_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_text.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input_text fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_text\n");

    // The field runs from (68,68) to (218,87). A click at x=100 lands on the caret after "Hell"
    // (28 pixels in, seven per character); a click at x=150 goes past the end of the line; the last
    // click lands on the window body, which releases the focus.
    let steps = [
        (0.0f32, 0.0f32, false),
        (100.0, 75.0, false),
        (100.0, 75.0, true),
        (100.0, 75.0, false),
        (150.0, 75.0, true),
        (150.0, 75.0, false),
        (75.0, 75.0, true),
        (75.0, 75.0, false),
        (300.0, 200.0, true),
        (300.0, 200.0, false),
    ];
    let mut buffer = String::from("Hello world");
    for (frame, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let id = ctx.get_id("##field");
        ctx.set_next_item_width(150.0);
        ctx.input_text("##field", &mut buffer);
        out.push_str(&format!(
            "frame {frame} active {} clicked {}",
            (ctx.active_id() == Some(id)) as u8,
            ctx.io().mouse_clicked[0] as u8
        ));
        // `GetInputTextState(id)`: the state outlives the focus, so it answers after the release.
        if let Some(state) = ctx.input_text_state().filter(|state| state.id == id) {
            out.push_str(&format!(
                " len {} sel {} scroll {:08x} anim {:08x}",
                state.text.len(),
                state.has_selection() as u8,
                bits(state.scroll_x),
                bits(state.cursor_anim)
            ));
        }
        out.push('\n');
        let body = dump("input_text", ctx.draw_list());
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `input_text_edit` scenario: the keyboard half of the field — typing, the caret movements,
/// a selection dragged with Shift, and the two deletions.
pub fn input_text_edit_dump() -> String {
    use oxidized_imgui::{Context, Font, Key, Vec2, WindowFlags};

    pub const LEFT_DOWN: &[(Key, bool)] = &[(Key::LeftArrow, true)];
    pub const LEFT_UP: &[(Key, bool)] = &[(Key::LeftArrow, false)];
    pub const HOME_DOWN: &[(Key, bool)] = &[(Key::Home, true)];
    pub const HOME_UP: &[(Key, bool)] = &[(Key::Home, false)];
    pub const RIGHT_DOWN: &[(Key, bool)] = &[(Key::RightArrow, true)];
    pub const RIGHT_UP: &[(Key, bool)] = &[(Key::RightArrow, false)];
    pub const SHIFT_RIGHT_DOWN: &[(Key, bool)] = &[(Key::ModShift, true), (Key::RightArrow, true)];
    pub const SHIFT_RIGHT_UP: &[(Key, bool)] = &[(Key::ModShift, false), (Key::RightArrow, false)];
    pub const END_DOWN: &[(Key, bool)] = &[(Key::End, true)];
    pub const END_UP: &[(Key, bool)] = &[(Key::End, false)];
    pub const DELETE_DOWN: &[(Key, bool)] = &[(Key::Delete, true)];

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_text_edit.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input_text_edit fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_text_edit\n");

    // The same frames as the driver: activate, type, walk the caret, drag a selection, replace it,
    // scroll to the end and back with End/Home, delete, and release.
    /// One frame of the edit: the mouse, the keys and the characters sent before it starts.
    type EditFrame<'a> = (f32, f32, bool, &'a [(Key, bool)], &'a str);
    let steps: [EditFrame; 21] = [
        (0.0, 0.0, false, &[], ""),
        (100.0, 75.0, true, &[], ""),
        (100.0, 75.0, false, &[], ""),
        (100.0, 75.0, false, &[], "XY"),
        (100.0, 75.0, false, LEFT_DOWN, ""),
        (100.0, 75.0, false, LEFT_UP, ""),
        (100.0, 75.0, false, LEFT_DOWN, ""),
        (100.0, 75.0, false, LEFT_UP, ""),
        (100.0, 75.0, false, HOME_DOWN, ""),
        (100.0, 75.0, false, HOME_UP, ""),
        (100.0, 75.0, false, RIGHT_DOWN, ""),
        (100.0, 75.0, false, RIGHT_UP, ""),
        (100.0, 75.0, false, SHIFT_RIGHT_DOWN, ""),
        (100.0, 75.0, false, SHIFT_RIGHT_UP, ""),
        (100.0, 75.0, false, &[], "Z"),
        (100.0, 75.0, false, END_DOWN, ""),
        (100.0, 75.0, false, END_UP, ""),
        (100.0, 75.0, false, HOME_DOWN, ""),
        (100.0, 75.0, false, HOME_UP, ""),
        (100.0, 75.0, false, DELETE_DOWN, ""),
        (300.0, 200.0, true, &[], ""),
    ];
    let mut buffer = String::from("Hello world, this is a long line.");
    for (frame, (mx, my, down, keys, chars)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        for (key, down) in keys.iter() {
            ctx.io_mut().add_key_event(*key, *down);
        }
        if !chars.is_empty() {
            ctx.io_mut().add_input_characters_utf8(chars);
        }
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let id = ctx.get_id("##field");
        ctx.set_next_item_width(150.0);
        ctx.input_text("##field", &mut buffer);
        out.push_str(&format!(
            "frame {frame} active {}",
            (ctx.active_id() == Some(id)) as u8
        ));
        if let Some(state) = ctx.input_text_state().filter(|state| state.id == id) {
            out.push_str(&format!(
                " len {} sel {} scroll {:08x} anim {:08x}",
                state.text.len(),
                state.has_selection() as u8,
                bits(state.scroll_x),
                bits(state.cursor_anim)
            ));
        }
        out.push('\n');
        let body = dump("input_text_edit", ctx.draw_list());
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `input_text_clipboard` scenario: Ctrl+A/C/X/V, Escape and Enter, printing the caller's
/// buffer so the write-back on validate is visible.
pub fn input_text_clipboard_dump() -> String {
    use oxidized_imgui::{Context, Font, Key, Vec2, WindowFlags};

    pub const CTRL_A_DOWN: &[(Key, bool)] = &[(Key::ModCtrl, true), (Key::A, true)];
    pub const CTRL_A_UP: &[(Key, bool)] = &[(Key::ModCtrl, false), (Key::A, false)];
    pub const CTRL_C_DOWN: &[(Key, bool)] = &[(Key::ModCtrl, true), (Key::C, true)];
    pub const CTRL_C_UP: &[(Key, bool)] = &[(Key::ModCtrl, false), (Key::C, false)];
    pub const CTRL_V_DOWN: &[(Key, bool)] = &[(Key::ModCtrl, true), (Key::V, true)];
    pub const CTRL_V_UP: &[(Key, bool)] = &[(Key::ModCtrl, false), (Key::V, false)];
    pub const CTRL_X_DOWN: &[(Key, bool)] = &[(Key::ModCtrl, true), (Key::X, true)];
    pub const CTRL_X_UP: &[(Key, bool)] = &[(Key::ModCtrl, false), (Key::X, false)];
    pub const END_DOWN: &[(Key, bool)] = &[(Key::End, true)];
    pub const END_UP: &[(Key, bool)] = &[(Key::End, false)];
    pub const ESC_DOWN: &[(Key, bool)] = &[(Key::Escape, true)];
    pub const ESC_UP: &[(Key, bool)] = &[(Key::Escape, false)];
    pub const ENTER_DOWN: &[(Key, bool)] = &[(Key::Enter, true)];
    pub const ENTER_UP: &[(Key, bool)] = &[(Key::Enter, false)];

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_text_clipboard.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input_text_clipboard fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_text_clipboard\n");

    /// One frame of the field: the mouse, the keys and the characters sent before it starts.
    type FieldFrame<'a> = (f32, f32, bool, &'a [(Key, bool)], &'a str);
    let steps: [FieldFrame; 25] = [
        (0.0, 0.0, false, &[], ""),
        (100.0, 75.0, true, &[], ""),
        (100.0, 75.0, false, &[], ""),
        (100.0, 75.0, false, CTRL_A_DOWN, ""),
        (100.0, 75.0, false, CTRL_A_UP, ""),
        (100.0, 75.0, false, CTRL_C_DOWN, ""),
        (100.0, 75.0, false, CTRL_C_UP, ""),
        (100.0, 75.0, false, END_DOWN, ""),
        (100.0, 75.0, false, END_UP, ""),
        (100.0, 75.0, false, CTRL_V_DOWN, ""),
        (100.0, 75.0, false, CTRL_V_UP, ""),
        (100.0, 75.0, false, CTRL_A_DOWN, ""),
        (100.0, 75.0, false, CTRL_A_UP, ""),
        (100.0, 75.0, false, CTRL_X_DOWN, ""),
        (100.0, 75.0, false, CTRL_X_UP, ""),
        (100.0, 75.0, false, CTRL_V_DOWN, ""),
        (100.0, 75.0, false, CTRL_V_UP, ""),
        (100.0, 75.0, false, &[], "Z"),
        (100.0, 75.0, false, ESC_DOWN, ""),
        (100.0, 75.0, false, ESC_UP, ""),
        (100.0, 75.0, true, &[], ""),
        (100.0, 75.0, false, &[], ""),
        (100.0, 75.0, false, &[], "W"),
        (100.0, 75.0, false, ENTER_DOWN, ""),
        (100.0, 75.0, false, ENTER_UP, ""),
    ];
    let mut buffer = String::from("Hello world");
    for (frame, (mx, my, down, keys, chars)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        for (key, down) in keys.iter() {
            ctx.io_mut().add_key_event(*key, *down);
        }
        if !chars.is_empty() {
            ctx.io_mut().add_input_characters_utf8(chars);
        }
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let id = ctx.get_id("##field");
        ctx.set_next_item_width(150.0);
        ctx.input_text("##field", &mut buffer);
        out.push_str(&format!(
            "frame {frame} active {}",
            (ctx.active_id() == Some(id)) as u8
        ));
        if let Some(state) = ctx.input_text_state().filter(|state| state.id == id) {
            out.push_str(&format!(
                " len {} sel {} scroll {:08x} anim {:08x}",
                state.text.len(),
                state.has_selection() as u8,
                bits(state.scroll_x),
                bits(state.cursor_anim)
            ));
        }
        out.push_str(&format!(" buf \"{buffer}\"\n"));
        let body = dump("input_text_clipboard", ctx.draw_list());
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `input_text_mouse_undo` scenario: the drag selection, the double-click word selection and
/// Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z.
pub fn input_text_mouse_undo_dump() -> String {
    use oxidized_imgui::{Context, Font, Key, Vec2, WindowFlags};

    pub const CTRL_Z_DOWN: &[(Key, bool)] = &[(Key::ModCtrl, true), (Key::Z, true)];
    pub const CTRL_Z_UP: &[(Key, bool)] = &[(Key::ModCtrl, false), (Key::Z, false)];
    pub const CTRL_Y_DOWN: &[(Key, bool)] = &[(Key::ModCtrl, true), (Key::Y, true)];
    pub const CTRL_Y_UP: &[(Key, bool)] = &[(Key::ModCtrl, false), (Key::Y, false)];
    pub const CTRL_SHIFT_Z_DOWN: &[(Key, bool)] =
        &[(Key::ModCtrl, true), (Key::ModShift, true), (Key::Z, true)];
    pub const CTRL_SHIFT_Z_UP: &[(Key, bool)] = &[
        (Key::ModCtrl, false),
        (Key::ModShift, false),
        (Key::Z, false),
    ];

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_text_mouse_undo.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input_text_mouse_undo fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_text_mouse_undo\n");

    // The same frames as the driver: activate, type two characters, click, drag, double-click a
    // word, then undo twice and redo twice.
    type MouseFrame<'a> = (f32, f32, bool, &'a [(Key, bool)], &'a str);
    let steps: [MouseFrame; 22] = [
        (0.0, 0.0, false, &[], ""),
        (100.0, 75.0, true, &[], ""),
        (100.0, 75.0, false, &[], ""),
        (100.0, 75.0, false, &[], "AB"),
        (85.0, 75.0, true, &[], ""),
        (130.0, 75.0, true, &[], ""),
        (160.0, 75.0, true, &[], ""),
        (160.0, 75.0, false, &[], ""),
        (110.0, 75.0, true, &[], ""),
        (110.0, 75.0, false, &[], ""),
        (110.0, 75.0, true, &[], ""),
        (110.0, 75.0, false, &[], ""),
        (110.0, 75.0, false, CTRL_Z_DOWN, ""),
        (110.0, 75.0, false, CTRL_Z_UP, ""),
        (110.0, 75.0, false, CTRL_Z_DOWN, ""),
        (110.0, 75.0, false, CTRL_Z_UP, ""),
        (110.0, 75.0, false, CTRL_Y_DOWN, ""),
        (110.0, 75.0, false, CTRL_Y_UP, ""),
        (110.0, 75.0, false, CTRL_SHIFT_Z_DOWN, ""),
        (110.0, 75.0, false, CTRL_SHIFT_Z_UP, ""),
        (300.0, 200.0, true, &[], ""),
        (300.0, 200.0, false, &[], ""),
    ];
    let mut buffer = String::from("Hello world");
    for (frame, (mx, my, down, keys, chars)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        for (key, down) in keys.iter() {
            ctx.io_mut().add_key_event(*key, *down);
        }
        if !chars.is_empty() {
            ctx.io_mut().add_input_characters_utf8(chars);
        }
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let id = ctx.get_id("##field");
        ctx.set_next_item_width(150.0);
        ctx.input_text("##field", &mut buffer);
        out.push_str(&format!(
            "frame {frame} active {}",
            (ctx.active_id() == Some(id)) as u8
        ));
        if let Some(state) = ctx.input_text_state().filter(|state| state.id == id) {
            out.push_str(&format!(
                " len {} sel {} cursor {} scroll {:08x} anim {:08x}",
                state.text.len(),
                state.has_selection() as u8,
                state.cursor,
                bits(state.scroll_x),
                bits(state.cursor_anim)
            ));
        }
        out.push_str(&format!(" buf \"{buffer}\"\n"));
        let body = dump("input_text_mouse_undo", ctx.draw_list());
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `font_metrics` scenario: the default font's baked metrics, its glyph advances and
/// `CalcTextSize` at two sizes. The advances are pinned inputs (see `Font::reference_default`).
pub fn font_metrics_dump() -> String {
    use oxidized_imgui::Font;

    let font = Font::reference_default();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario font_metrics\n");
    out.push_str(&format!(
        "font size {:08x} ascent {:08x} descent {:08x}\n",
        bits(font.size),
        bits(font.ascent),
        bits(font.descent)
    ));

    for c in ['H', 'i', 'e', 'l', 'o'] {
        let advance = font.glyph(c).map(|g| g.advance_x).unwrap_or(0.0);
        out.push_str(&format!("glyph '{c}' advance {:08x}\n", bits(advance)));
    }

    let texts: [(&str, f32); 4] = [("", 13.0), ("Hello", 13.0), ("Hello", 26.0), ("Hi", 13.0)];
    for (text, size) in texts {
        let measured = font.calc_text_size(text, size);
        out.push_str(&format!(
            "text \"{text}\" at {:08x} size {:08x} {:08x}\n",
            bits(size),
            bits(measured.x),
            bits(measured.y)
        ));
    }
    out
}

/// The `clip_stack` scenario: the clip stack of a draw list and the command splits it causes.
pub fn clip_stack_dump() -> String {
    use oxidized_imgui::{DrawList, Vec2};

    fn dump_list(out: &mut String, name: &str, list: &DrawList) {
        out.push_str(&format!(
            "{name} cmds {} vtx {} idx {}\n",
            list.cmd_buffer.len(),
            list.vtx_buffer.len(),
            list.idx_buffer.len()
        ));
        for (i, cmd) in list.cmd_buffer.iter().enumerate() {
            out.push_str(&format!(
                "  cmd {i} clip {:08x} {:08x} {:08x} {:08x} elems {}\n",
                bits(cmd.clip_rect[0]),
                bits(cmd.clip_rect[1]),
                bits(cmd.clip_rect[2]),
                bits(cmd.clip_rect[3]),
                cmd.elem_count
            ));
        }
    }

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario clip_stack\n");

    let mut simple = DrawList::new();
    simple.white_uv = WHITE_UV;
    simple.push_clip_rect(
        Vec2 { x: 70.0, y: 70.0 },
        Vec2 { x: 170.0, y: 170.0 },
        false,
    );
    simple.prim_rect(Vec2 { x: 60.0, y: 60.0 }, Vec2 { x: 200.0, y: 200.0 }, COL);
    simple.pop_clip_rect();
    simple.prim_rect(
        Vec2 { x: 210.0, y: 210.0 },
        Vec2 { x: 250.0, y: 250.0 },
        COL,
    );
    dump_list(&mut out, "clip_simple", &simple);

    let mut intersect = DrawList::new();
    intersect.white_uv = WHITE_UV;
    intersect.push_clip_rect(
        Vec2 { x: 60.0, y: 60.0 },
        Vec2 { x: 200.0, y: 200.0 },
        false,
    );
    intersect.push_clip_rect(Vec2 { x: 70.0, y: 70.0 }, Vec2 { x: 300.0, y: 300.0 }, true);
    intersect.prim_rect(Vec2 { x: 65.0, y: 65.0 }, Vec2 { x: 290.0, y: 290.0 }, COL);
    intersect.pop_clip_rect();
    intersect.prim_rect(Vec2 { x: 65.0, y: 65.0 }, Vec2 { x: 190.0, y: 190.0 }, COL);
    intersect.pop_clip_rect();
    dump_list(&mut out, "clip_intersect", &intersect);

    out
}

/// The `cmd_split` scenario: one window draw list where every clip change has to cut the command
/// the same way the reference does.
///
/// A clip that does not change must not start a command, one that does must, and a push/pop pair
/// that draws nothing merges back into the command it came from. Drawing on a window's list is
/// deliberate: the reference faults when it is handed a loose `ImDrawList` inside a frame.
pub fn cmd_split_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    // The clip the window started with, which is the clip of the command already in the buffer.
    let win = ctx.draw_list().current_clip_rect();
    let cmin = Vec2 {
        x: win[0],
        y: win[1],
    };
    let cmax = Vec2 {
        x: win[2],
        y: win[3],
    };
    let rect = |list: &mut oxidized_imgui::DrawList, x0: f32, y0: f32, x1: f32, y1: f32| {
        list.add_rect_filled(Vec2 { x: x0, y: y0 }, Vec2 { x: x1, y: y1 }, COL);
    };

    let list = ctx.draw_list_mut();
    // 1. The window clip first, the command every later step is compared against.
    rect(list, 70.0, 70.0, 110.0, 90.0);
    // 2. Pushing that very rectangle is not a change: no new command.
    list.push_clip_rect(cmin, cmax, false);
    rect(list, 70.0, 100.0, 110.0, 120.0);
    // 3. A second identical push, nested, neither.
    list.push_clip_rect(cmin, cmax, false);
    rect(list, 70.0, 130.0, 110.0, 150.0);
    list.pop_clip_rect();
    // 4. Popping back to the clip the command already carries: still no split.
    list.pop_clip_rect();
    rect(list, 120.0, 70.0, 160.0, 90.0);
    // 5. Intersecting with a larger rectangle leaves the clip alone: no split.
    list.push_clip_rect(
        Vec2 {
            x: cmin.x - 20.0,
            y: cmin.y - 20.0,
        },
        Vec2 {
            x: cmax.x + 20.0,
            y: cmax.y + 20.0,
        },
        true,
    );
    rect(list, 120.0, 100.0, 160.0, 120.0);
    list.pop_clip_rect();
    // 6. Intersecting with a smaller one does change it: the command is cut here.
    list.push_clip_rect(
        Vec2 { x: 130.0, y: 60.0 },
        Vec2 { x: 200.0, y: 200.0 },
        true,
    );
    rect(list, 120.0, 130.0, 180.0, 160.0);
    list.pop_clip_rect();
    // 7. Back at the window clip, which the command just closed does not carry: cut again.
    rect(list, 120.0, 170.0, 160.0, 190.0);
    // 8. A push that changes the clip and a pop that undoes it with nothing drawn in between: the
    // empty command merges back into the one it came from, so this rectangle joins the previous one
    // instead of opening a fourth command.
    list.push_clip_rect(
        Vec2 { x: 62.0, y: 62.0 },
        Vec2 { x: 300.0, y: 150.0 },
        false,
    );
    list.pop_clip_rect();
    rect(list, 70.0, 170.0, 110.0, 190.0);

    let out = dump("cmd_split", ctx.draw_list());
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `aa_circles` scenario: filled discs and stroked circles below the fast arc cutoff radius
/// (140.11), the range that samples the pinned arc table instead of calling `cos`/`sin`.
///
/// Every automatic segment step the table can ask for is covered, plus the alpha-multiplied minimum
/// radius and the stroke that swallows its circle.
pub fn aa_circles_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags};

    // The stroke table is a pinned input: the atlas packer decides where the rows land, so the
    // fixture is written by the same reference run that produced the golden.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/aa_circles.lineuvs.txt"
    );
    let text = std::fs::read_to_string(path).expect("line uv fixture");

    let mut ctx = Context::new();
    ctx.set_line_uv_lines(parse_line_uvs(&text));
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 40.0, y: 40.0 }),
        Some(Vec2 { x: 520.0, y: 400.0 }),
        false,
    );

    let list = ctx.draw_list_mut();
    let center = |x: f32, y: f32| Vec2 { x, y };
    // Filled discs: radii 2, 5, 12, 20, 30, 45 and 63 take the table steps 12, 4, 3, 2, 2, 1 and 1.
    list.add_circle_filled(center(100.0, 100.0), 2.0, COL, 0);
    list.add_circle_filled(center(140.0, 100.0), 5.0, COL, 0);
    list.add_circle_filled(center(190.0, 100.0), 12.0, COL, 0);
    list.add_circle_filled(center(250.0, 100.0), 20.0, COL, 0);
    list.add_circle_filled(center(320.0, 100.0), 30.0, COL, 0);
    list.add_circle_filled(center(400.0, 100.0), 45.0, COL, 0);
    list.add_circle_filled(center(490.0, 100.0), 63.0, COL, 0);
    // Below the minimum radius the reference scales the alpha and draws at the minimum instead.
    list.add_circle_filled(center(100.0, 230.0), 0.6, COL, 0);

    // Stroked circles, inside stroke by default.
    list.add_circle(center(140.0, 230.0), 5.0, COL, 0, 1.0);
    list.add_circle(center(190.0, 230.0), 10.0, COL, 0, 1.0);
    list.add_circle(center(250.0, 230.0), 20.0, COL, 0, 3.0);
    list.add_circle(center(320.0, 230.0), 30.0, COL, 0, 1.0);
    list.add_circle(center(430.0, 230.0), 60.0, COL, 0, 2.0);
    // A stroke thicker than the radius collapses into a filled disc of the outer radius.
    list.add_circle(center(490.0, 330.0), 2.0, COL, 0, 3.0);

    let out = dump("aa_circles", ctx.draw_list());
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_basic` scenario: a table with three fixed columns and two rows of text, the first
/// cut of the table layout.
///
/// It pins where each cell's content starts, the item rectangle of the text, the row and column
/// indices the API reports and where the cursor ends up once the table is closed. No borders, no
/// headers, no sizing policy and no table scrolling are involved.
pub fn tables_basic_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    // The glyph table is a pinned input, written by the same reference run as the golden.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_basic.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_basic\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    for row in 0..2 {
        ctx.table_next_row();
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_basic", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_headers` scenario: the same three fixed columns, but opened by `TableHeadersRow`.
///
/// It pins the header row (a `TableHeaderBg` band across the table, the column names in their
/// cells), that the header row counts for `TableGetRowIndex`, and that the two data rows below it
/// start at `y = 27` and `y = 44`.
pub fn tables_headers_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_headers.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_headers\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    ctx.table_headers_row();
    out.push_str(&format!(
        "after headers rowindex {}\n",
        ctx.table_get_row_index()
    ));

    for row in 0..2 {
        ctx.table_next_row();
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x} rowindex {}\n",
        bits(end_cursor.x),
        bits(end_cursor.y),
        ctx.table_get_row_index()
    ));

    let full = dump("tables_headers", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_rowbg` scenario: the same three fixed columns with `ImGuiTableFlags_RowBg`, so every
/// other data row gets the `TableRowBgAlt` band while the header row keeps its own colour.
///
/// It pins that the odd/even counter skips the header row, that the even colour is fully transparent
/// and draws nothing, and that the bands land in the background channel.
pub fn tables_rowbg_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_rowbg.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_rowbg\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, table_flags::ROW_BG, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    ctx.table_headers_row();
    out.push_str(&format!(
        "after headers rowindex {}\n",
        ctx.table_get_row_index()
    ));

    for row in 0..4 {
        ctx.table_next_row();
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_rowbg", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_cellbg` scenario: `TableSetBgColor` for the background of two cells of the first row.
///
/// The fills are collected while the cells are submitted and painted when the row closes, into the
/// background channel, each clipped to its own column.
pub fn tables_cellbg_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_cellbg.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_cellbg\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    for row in 0..2 {
        ctx.table_next_row();
        for col in 0..3 {
            let visible = ctx.table_next_column();
            if row == 0 && col == 0 {
                ctx.table_set_cell_bg_color(0xFF28_28C8);
            }
            if row == 0 && col == 2 {
                ctx.table_set_cell_bg_color(0xFF28_C828);
            }
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_cellbg", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_borders` scenario: `ImGuiTableFlags_BordersInner`, the grid inside the table.
///
/// The horizontal line above each row after the first (strong under a header row) and one vertical
/// line at the right edge of every column but the last. The outer border, an anti-aliased stroke that
/// samples the atlas line textures, is not in this cut.
pub fn tables_borders_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_borders.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_borders\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let flags = table_flags::BORDERS_INNER_H | table_flags::BORDERS_INNER_V;
    let began = ctx.begin_table("T", 3, flags, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    ctx.table_headers_row();
    out.push_str(&format!(
        "after headers rowindex {}\n",
        ctx.table_get_row_index()
    ));

    for row in 0..2 {
        ctx.table_next_row();
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_borders", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_row_height` scenario: `TableNextRow` with a minimum height taller than the cells.
///
/// Each row is 20 px instead of the 17 its text needs, and the rows below start lower; the table is
/// then 60 px tall and the cursor ends below it.
pub fn tables_row_height_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_row_height.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_row_height\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    for row in 0..3 {
        ctx.table_next_row_min(20.0);
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_row_height", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_borders_outer` scenario: `ImGuiTableFlags_Borders`, the outer rectangle included.
///
/// The cells hold a `Dummy` instead of text on purpose: with whole coordinates the outer border takes
/// the pixel-aligned fast path of `AddRect` (white texture), so no atlas fixture is needed.
pub fn tables_borders_outer_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags, table_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_borders_outer\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let flags = table_flags::BORDERS_INNER_H
        | table_flags::BORDERS_INNER_V
        | table_flags::BORDERS_OUTER_H
        | table_flags::BORDERS_OUTER_V;
    let began = ctx.begin_table("T", 3, flags, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    for row in 0..4 {
        ctx.table_next_row_min(20.0);
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_borders_outer", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_stretch` scenario: `ImGuiTableFlags_SizingStretchSame` with columns that ask for no
/// width, so they share the table's width in equal parts and the rounding remainder goes to the
/// right-most one.
pub fn tables_stretch_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_stretch.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_stretch\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, table_flags::SIZING_STRETCH_SAME, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", 0, 0.0);
    ctx.table_setup_column("B", 0, 0.0);
    ctx.table_setup_column("C", 0, 0.0);

    for row in 0..2 {
        ctx.table_next_row_min(20.0);
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_stretch", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_stretch_weights` scenario: one fixed column and two stretch columns with explicit
/// weights (2 and 1), so the leftover width after the fixed column is shared in that ratio.
pub fn tables_stretch_weights_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_stretch_weights.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_stretch_weights\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, table_flags::SIZING_STRETCH_PROP, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_STRETCH, 2.0);
    ctx.table_setup_column("C", column_flags::WIDTH_STRETCH, 1.0);

    for row in 0..2 {
        ctx.table_next_row_min(20.0);
        for col in 0..3 {
            let visible = ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "cell {row} {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
                i32::from(visible),
                bits(cursor.x),
                bits(cursor.y),
                ctx.table_get_row_index(),
                ctx.table_get_column_index()
            ));
            ctx.text(&format!("A{row}{col}"));
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "cell {row} {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_stretch_weights", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_set_column` scenario: `TableSetColumnIndex` addresses cells out of order in one row.
/// The row grows to the tallest cell (a 30 px `Dummy` in the middle column) whatever order the
/// cells come in.
pub fn tables_set_column_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_set_column.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_set_column\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 3, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);

    ctx.table_next_row();
    for col in [1usize, 0, 2] {
        let visible = ctx.table_set_column_index(col);
        let cursor = local(ctx.cursor_screen_pos());
        out.push_str(&format!(
            "cell {col} visible {} cursor {:08x} {:08x} rowindex {} colindex {}\n",
            i32::from(visible),
            bits(cursor.x),
            bits(cursor.y),
            ctx.table_get_row_index(),
            ctx.table_get_column_index()
        ));
        if col == 1 {
            ctx.dummy(Vec2 { x: 10.0, y: 30.0 });
        } else {
            ctx.text(if col == 0 { "A0" } else { "A2" });
        }
        let min = local(ctx.item_rect_min());
        let max = local(ctx.item_rect_max());
        out.push_str(&format!(
            "cell {col} item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x),
            bits(min.y),
            bits(max.x),
            bits(max.y)
        ));
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_set_column", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_names` scenario: the table's public column API — `TableGetColumnCount`,
/// `TableGetColumnName` and `TableGetColumnIndex` — inside the table and after it closes.
pub fn tables_names_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_names\n");

    let began = ctx.begin_table("T", 3, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    out.push_str(&format!("count {}\n", ctx.table_get_column_count()));
    out.push_str(&format!(
        "name before declaration 0 '{}'\n",
        ctx.table_get_column_name(0).unwrap_or("")
    ));
    ctx.table_setup_column("Alpha", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("Beta", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_setup_column("Gamma", column_flags::WIDTH_FIXED, 100.0);
    for n in 0..ctx.table_get_column_count() {
        out.push_str(&format!(
            "name {n} '{}'\n",
            ctx.table_get_column_name(n as i32).unwrap_or("")
        ));
    }

    ctx.table_next_row();
    for n in 0..3 {
        ctx.table_set_column_index(n);
        out.push_str(&format!(
            "inside name {n} '{}' colindex {}\n",
            ctx.table_get_column_name(n as i32).unwrap_or(""),
            ctx.table_get_column_index()
        ));
    }
    ctx.end_table();
    let count = ctx.table_get_column_count();
    let name0 = ctx
        .table_get_column_name(0)
        .map(str::to_string)
        .unwrap_or_else(|| "(null)".to_string());
    out.push_str(&format!("after count {count} name0 '{name0}'\n"));

    let full = dump("tables_names", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_header_id` scenario: a column label may carry a `##id` suffix. `table_get_column_name`
/// keeps the whole string while the header draws only the part before `##`.
pub fn tables_header_id_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_header_id.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_header_id\n");

    let began = ctx.begin_table("T", 2, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("Alpha##1", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("Beta##2", column_flags::WIDTH_FIXED, 80.0);
    out.push_str(&format!(
        "name 0 '{}' name 1 '{}'\n",
        ctx.table_get_column_name(0).unwrap_or(""),
        ctx.table_get_column_name(1).unwrap_or("")
    ));
    ctx.table_headers_row();
    ctx.end_table();

    let full = dump("tables_header_id", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_clip` scenario: a 10 px column whose text is wider than the column. The items of a
/// cell are clipped to the column, and because the content overflows its clip the column ends up in
/// a draw command of its own carrying the column's clip.
pub fn tables_clip_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_clip.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_clip\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 2, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 10.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 100.0);

    ctx.table_next_row_min(20.0);
    for col in 0..2 {
        ctx.table_next_column();
        let cursor = local(ctx.cursor_screen_pos());
        out.push_str(&format!(
            "cell {col} cursor {:08x} {:08x}\n",
            bits(cursor.x),
            bits(cursor.y)
        ));
        ctx.text("A00");
        let min = local(ctx.item_rect_min());
        let max = local(ctx.item_rect_max());
        out.push_str(&format!(
            "cell {col} item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x),
            bits(min.y),
            bits(max.x),
            bits(max.y)
        ));
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_clip", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_auto_width` scenario: columns declared with no width in a `SizingFixedFit` table that
/// is not resizable, so each column's width comes from how far its contents reached on the previous
/// frame. The first frame gives them the minimum, the second sizes them and the third confirms it.
pub fn tables_auto_width_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_auto_width.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;

    let mut out = String::new();
    for frame in 0..7 {
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            out.push_str(&format!(
                "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
            ));
            out.push_str("scenario tables_auto_width\n");
        }
        let window_pos = ctx.window().pos;
        let local = |p: Vec2| Vec2 {
            x: p.x - window_pos.x,
            y: p.y - window_pos.y,
        };
        let began = ctx.begin_table("T", 3, table_flags::SIZING_FIXED_FIT, Vec2::default());
        if frame == 0 {
            out.push_str(&format!("table begin {}\n", i32::from(began)));
        }
        ctx.table_setup_column("A", 0, 0.0);
        ctx.table_setup_column("B", 0, 0.0);
        ctx.table_setup_column("C", 0, 0.0);

        ctx.table_next_row_min(20.0);
        let labels = ["A0", "B0", "C0"];
        for (col, label) in labels.iter().enumerate() {
            ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "frame {frame} cell {col} cursor {:08x} {:08x}\n",
                bits(cursor.x),
                bits(cursor.y)
            ));
            ctx.text(label);
            let min = local(ctx.item_rect_min());
            let max = local(ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} cell {col} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x),
                bits(min.y),
                bits(max.x),
                bits(max.y)
            ));
        }

        ctx.end_table();
        if frame == 6 {
            let end_cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "after cursor {:08x} {:08x}\n",
                bits(end_cursor.x),
                bits(end_cursor.y)
            ));
            let full = dump("tables_auto_width", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_header_inrow` scenario: `TableHeader` submitted outside a header row. The reference
/// fills that cell with `TableHeaderBg`, the only background a plain row gets.
pub fn tables_header_inrow_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_header_inrow.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_header_inrow\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 2, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);

    ctx.table_next_row_min(20.0);
    ctx.table_set_column_index(0);
    ctx.table_header("A");
    let min = local(ctx.item_rect_min());
    let max = local(ctx.item_rect_max());
    out.push_str(&format!(
        "header item {:08x} {:08x} {:08x} {:08x}\n",
        bits(min.x),
        bits(min.y),
        bits(max.x),
        bits(max.y)
    ));
    ctx.table_set_column_index(1);
    let cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "cell 1 cursor {:08x} {:08x}\n",
        bits(cursor.x),
        bits(cursor.y)
    ));
    ctx.text("B");

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_header_inrow", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_column_flags` scenario: `TableGetColumnFlags` after the table policy filled in the
/// width kind, the resize bit and the indentation bit, for a fixed table and for a stretch one.
pub fn tables_column_flags_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags, table_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_column_flags\n");

    let began = ctx.begin_table("T", 3, table_flags::SIZING_FIXED_FIT, Vec2::default());
    out.push_str(&format!(
        "table begin {} count {}\n",
        i32::from(began),
        ctx.table_get_column_count()
    ));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", 0, 0.0);
    ctx.table_setup_column(
        "C",
        column_flags::WIDTH_FIXED | column_flags::NO_RESIZE,
        80.0,
    );
    for n in 0..3 {
        out.push_str(&format!(
            "fixed column {n} flags {:08x}\n",
            ctx.table_get_column_flags(n)
        ));
    }
    ctx.table_next_row_min(20.0);
    ctx.table_next_column();
    for n in 0..3 {
        out.push_str(&format!(
            "fixed inside {n} flags {:08x}\n",
            ctx.table_get_column_flags(n)
        ));
    }
    ctx.end_table();
    out.push_str(&format!(
        "after flags {:08x}\n",
        ctx.table_get_column_flags(0)
    ));

    let began2 = ctx.begin_table("T2", 2, table_flags::SIZING_STRETCH_SAME, Vec2::default());
    out.push_str(&format!("table2 begin {}\n", i32::from(began2)));
    ctx.table_setup_column("A", 0, 0.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 40.0);
    for n in 0..2 {
        out.push_str(&format!(
            "stretch column {n} flags {:08x}\n",
            ctx.table_get_column_flags(n)
        ));
    }
    ctx.end_table();

    let full = dump("tables_column_flags", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_rowbg_headers` scenario: `ImGuiTableFlags_RowBg` with a header row first, so the
/// bands of the data rows are decided by the counter the header leaves alone.
pub fn tables_rowbg_headers_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_rowbg_headers.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_rowbg_headers\n");

    let began = ctx.begin_table("T", 1, table_flags::ROW_BG, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_headers_row();
    for _ in 0..2 {
        ctx.table_next_row_min(20.0);
        ctx.table_next_column();
        ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
    }
    ctx.end_table();

    let full = dump("tables_rowbg_headers", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_next_column` scenario: `TableNextColumn` walks the row and, past the last column,
/// starts a new row by itself. Five calls on a two-column table fill two rows and open a third.
pub fn tables_next_column_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_next_column\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 2, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);

    for n in 0..5 {
        let visible = ctx.table_next_column();
        let cursor = local(ctx.cursor_screen_pos());
        out.push_str(&format!(
            "cell {n} visible {} row {} col {} cursor {:08x} {:08x}\n",
            i32::from(visible),
            ctx.table_get_row_index(),
            ctx.table_get_column_index(),
            bits(cursor.x),
            bits(cursor.y)
        ));
        ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
    }

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_next_column", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_header_menu` scenario: `TableOpenContextMenu(-1)` on a two-column table with outer
/// borders, so the header context menu opens deterministically without simulating a right click. The
/// popup is a window of its own, which is why every list is dumped.
pub fn tables_header_menu_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_header_hover.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_down[0] = false;
    ctx.io_mut().mouse_pos = None;

    let mut out = String::new();
    for frame in 0..4 {
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            out.push_str(&format!(
                "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
            ));
            out.push_str("scenario tables_header_menu\n");
        }
        let began = ctx.begin_table(
            "T",
            2,
            table_flags::BORDERS_OUTER_H | table_flags::BORDERS_OUTER_V,
            Vec2 { x: 0.0, y: 100.0 },
        );
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_headers_row();
        if frame == 0 {
            ctx.table_open_context_menu(-1);
        }
        ctx.end_table();
        if frame == 3 {
            out.push_str(&format!("table begin {}\n", i32::from(began)));
        }
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_header_menu", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The `tables_header_hover` scenario: the mouse rests on the only header cell. Headers use
/// `AllowOverlap`, which only reports hover when the item was already hovered on the previous frame,
/// so the highlight shows up on the third frame; the dump is that one.
pub fn tables_header_hover_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_header_hover.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_down[0] = false;

    let mut out = String::new();
    for frame in 0..3 {
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 100.0, y: 75.0 });
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            out.push_str(&format!(
                "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
            ));
            out.push_str("scenario tables_header_hover\n");
        }
        let began = ctx.begin_table("T", 1, 0, Vec2 { x: 0.0, y: 100.0 });
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_headers_row();
        ctx.end_table();
        if frame == 2 {
            out.push_str(&format!("table begin {}\n", i32::from(began)));
            let full = dump("tables_header_hover", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_header_active` scenario: the mouse presses the header of a one-column table after
/// hovering it long enough, so the cell takes `HeaderActive` while the button stays down.
pub fn tables_header_active_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_header_active.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;

    let mut out = String::new();
    for frame in 0..4 {
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 100.0, y: 75.0 });
        ctx.io_mut().mouse_down[0] = frame == 3;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            out.push_str(&format!(
                "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
            ));
            out.push_str("scenario tables_header_active\n");
        }
        let began = ctx.begin_table("T", 1, 0, Vec2 { x: 0.0, y: 100.0 });
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_headers_row();
        ctx.end_table();
        if frame == 3 {
            out.push_str(&format!("table begin {}\n", i32::from(began)));
            let full = dump("tables_header_active", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_hovered` scenario: `TableGetHoveredColumn` and `TableGetHoveredRow` with the mouse
/// over the second column. The column is immediate, the row has one frame of latency.
pub fn tables_hovered_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_down[0] = false;

    let mut out = String::new();
    for frame in 0..4 {
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 150.0, y: 95.0 });
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            out.push_str(&format!(
                "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
            ));
            out.push_str("scenario tables_hovered\n");
        }
        let began = ctx.begin_table("T", 2, 0, Vec2::default());
        if frame == 0 {
            out.push_str(&format!("table begin {}\n", i32::from(began)));
        }
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        for _ in 0..2 {
            ctx.table_next_row_min(20.0);
            for _ in 0..2 {
                ctx.table_next_column();
                ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
            }
        }
        out.push_str(&format!(
            "frame {frame} hovered col {} row {}\n",
            ctx.table_get_hovered_column(),
            ctx.table_get_hovered_row()
        ));
        ctx.end_table();
        if frame == 3 {
            let full = dump("tables_hovered", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_stretch_prop` scenario: `SizingStretchProp` derives each stretch column's weight from
/// the width its contents reached, so the columns end up proportional to their labels.
pub fn tables_stretch_prop_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_stretch_prop.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;

    let mut out = String::new();
    let labels = ["A", "BB", "CCC"];
    for frame in 0..7 {
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            out.push_str(&format!(
                "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
            ));
            out.push_str("scenario tables_stretch_prop\n");
        }
        let window_pos = ctx.window().pos;
        let local = |p: Vec2| Vec2 {
            x: p.x - window_pos.x,
            y: p.y - window_pos.y,
        };
        let began = ctx.begin_table("T", 3, table_flags::SIZING_STRETCH_PROP, Vec2::default());
        if frame == 0 {
            out.push_str(&format!("table begin {}\n", i32::from(began)));
        }
        ctx.table_setup_column("A", 0, 0.0);
        ctx.table_setup_column("B", 0, 0.0);
        ctx.table_setup_column("C", 0, 0.0);
        ctx.table_next_row_min(20.0);
        for (col, label) in labels.iter().enumerate() {
            ctx.table_next_column();
            let cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "frame {frame} cell {col} cursor {:08x} {:08x}\n",
                bits(cursor.x),
                bits(cursor.y)
            ));
            ctx.text(label);
        }
        ctx.end_table();
        if frame == 6 {
            let end_cursor = local(ctx.cursor_screen_pos());
            out.push_str(&format!(
                "after cursor {:08x} {:08x}\n",
                bits(end_cursor.x),
                bits(end_cursor.y)
            ));
            let full = dump("tables_stretch_prop", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_row_bg_color` scenario: `TableSetBgColor(RowBg0, ...)` paints one row with an explicit
/// colour, with no need for the `RowBg` flag; the next row goes back to having no background.
pub fn tables_row_bg_color_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_row_bg_color\n");

    let began = ctx.begin_table("T", 1, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    for row in 0..2 {
        ctx.table_next_row_min(20.0);
        if row == 0 {
            ctx.table_set_row_bg_color(0xFF33_6699);
        }
        ctx.table_next_column();
        ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
    }
    ctx.end_table();

    let full = dump("tables_row_bg_color", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_column_bounds` scenario: `TableNextColumn` called before any row starts one, so the
/// caller does not need `TableNextRow` at all.
pub fn tables_column_bounds_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_column_bounds\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table("T", 2, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);

    let first = ctx.table_next_column();
    let cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "next column outside a row {} row {} col {} cursor {:08x} {:08x}\n",
        i32::from(first),
        ctx.table_get_row_index(),
        ctx.table_get_column_index(),
        bits(cursor.x),
        bits(cursor.y)
    ));

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_column_bounds", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_cell_bg_twice` scenario: two `TableSetBgColor(CellBg)` calls on the same cell. The
/// second one replaces the first, while the next cell keeps its own colour.
pub fn tables_cell_bg_twice_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_cell_bg_twice\n");

    let began = ctx.begin_table("T", 2, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_next_row_min(20.0);
    ctx.table_next_column();
    ctx.table_set_cell_bg_color(0xFFFF_0000);
    ctx.table_set_cell_bg_color(0xFF00_FF00);
    ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
    ctx.table_next_column();
    ctx.table_set_cell_bg_color(0xFF00_00FF);
    ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
    ctx.end_table();

    let full = dump("tables_cell_bg_twice", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_column_hovered_flag` scenario: the `IsHovered` bit of `TableGetColumnFlags` marks the
/// column under the mouse, as `TableGetHoveredColumn` reports it.
pub fn tables_column_hovered_flag_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_down[0] = false;

    let mut out = String::new();
    for frame in 0..7 {
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 150.0, y: 95.0 });
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            out.push_str(&format!(
                "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
            ));
            out.push_str("scenario tables_column_hovered_flag\n");
        }
        let began = ctx.begin_table("T", 2, 0, Vec2::default());
        if frame == 0 {
            out.push_str(&format!("table begin {}\n", i32::from(began)));
        }
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        for _ in 0..2 {
            ctx.table_next_row_min(20.0);
            for _ in 0..2 {
                ctx.table_next_column();
                ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
            }
        }
        out.push_str(&format!(
            "frame {frame} flags {:08x} {:08x}\n",
            ctx.table_get_column_flags(0),
            ctx.table_get_column_flags(1)
        ));
        ctx.end_table();
        if frame == 6 {
            let full = dump("tables_column_hovered_flag", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_scroll_child` scenario: a `ScrollY` table builds its rows in an inner child window (no
/// padding, no border) with a draw list of its own, so the frame's draw data carries two lists: the
/// host's empty one and the child's with the whole table. The content fits, so no scrollbar shows.
pub fn tables_scroll_child_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_scroll_child.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables scroll child fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_scroll_child\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let began = ctx.begin_table(
            "SCROLL",
            3,
            table_flags::SCROLL_Y | table_flags::ROW_BG,
            Vec2 { x: 0.0, y: 400.0 },
        );
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);
        ctx.table_headers_row();
        for row in 0..2 {
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text(&format!("R{row}"));
            ctx.table_next_column();
            ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
            ctx.table_next_column();
            ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_scroll_child", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `tables_scroll_bar` scenario: a `ScrollY` table whose rows overflow the height it asks for,
/// so the inner child's vertical bar turns on from the second frame. The bar is drawn while the host
/// still owns the draw list, which is why it lands in the host's list carrying the host's clip and
/// shrinks the table's inner clip by its width.
pub fn tables_scroll_bar_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_scroll_bar.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables scroll bar fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_scroll_bar\n");

    for frame in 0..7 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let began = ctx.begin_table("BAR", 1, table_flags::SCROLL_Y, Vec2 { x: 0.0, y: 80.0 });
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        for _row in 0..9 {
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("A");
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_scroll_bar", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `tables_scroll_wheel` scenario: the wheel over a scrolling table moves its inner window, so
/// the rows and the bar's grab move in the same frame the wheel arrives. The last frame puts the
/// mouse away from the table and checks that the wheel no longer reaches it.
pub fn tables_scroll_wheel_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_scroll_wheel.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables scroll wheel fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_scroll_wheel\n");

    let xs = [200.0f32, 200.0, 200.0, 200.0, 200.0, 700.0];
    let ys = [100.0f32, 100.0, 100.0, 100.0, 100.0, 500.0];
    let wheels = [0.0f32, -1.0, 0.0, -1.0, 1.0, -1.0];
    for frame in 0..6 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 {
            x: xs[frame],
            y: ys[frame],
        });
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_wheel = wheels[frame];
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let began = ctx.begin_table("WHEEL", 1, table_flags::SCROLL_Y, Vec2 { x: 0.0, y: 80.0 });
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        out.push_str(&format!(
            "frame {frame} scroll {:08x}\n",
            ctx.window().scroll.y.to_bits()
        ));
        for _row in 0..9 {
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("A");
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_scroll_wheel", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `tables_scroll_drag` scenario: pressing the table's scrollbar grab and dragging it moves the
/// inner window, and a click below the grab seeks straight to that point. The bar spans x 338..352
/// and, with the content at the top, the grab covers y 70..109.
pub fn tables_scroll_drag_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_scroll_drag.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables scroll drag fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_scroll_drag\n");

    let frames = [
        (0.0f32, 0.0f32, false),
        (0.0, 0.0, false),
        (0.0, 0.0, false),
        (0.0, 0.0, false),
        (345.0, 88.0, false),
        (345.0, 88.0, true),
        (345.0, 110.0, true),
        (345.0, 130.0, true),
        (345.0, 130.0, false),
        (0.0, 0.0, false),
        (345.0, 140.0, true),
        (345.0, 140.0, false),
        (0.0, 0.0, false),
    ];
    for (mx, my, down) in frames {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table("DRAG", 1, table_flags::SCROLL_Y, Vec2 { x: 0.0, y: 80.0 });
        ctx.table_next_row();
        ctx.table_next_column();
        ctx.text("A");
        out.push_str(&format!(
            "frame scroll {:08x}\n",
            ctx.window().scroll.y.to_bits()
        ));
        for _row in 0..8 {
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("A");
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_scroll_drag", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `tables_rowbg_two_columns` scenario: `RowBg` with two fixed columns and a header row. The
/// alternating band covers the table's whole work width, not only the first column, and the header
/// keeps its own band.
pub fn tables_rowbg_two_columns_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_rowbg_two_columns.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables rowbg two columns fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_rowbg_two_columns\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 40.0, y: 40.0 }),
            Some(Vec2 { x: 400.0, y: 300.0 }),
            false,
        );
        let began = ctx.begin_table("T", 2, table_flags::ROW_BG, Vec2 { x: 0.0, y: 0.0 });
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_headers_row();
        for _row in 0..4 {
            ctx.table_next_row_min(20.0);
            ctx.table_next_column();
            ctx.text("A");
            ctx.table_next_column();
            ctx.text("B");
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_rowbg_two_columns", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `tables_column_enabled` scenario: `TableSetColumnEnabled` hides the middle column from the next
/// layout on, and the row walk skips it, so the remaining columns keep their own widths and the cells
/// reflow. Re-enabling it brings it back with its declared width.
pub fn tables_column_enabled_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_column_enabled.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables column enabled fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_column_enabled\n");

    for frame in 0..6 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let began = ctx.begin_table("HIDE", 3, table_flags::HIDEABLE, Vec2 { x: 0.0, y: 0.0 });
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);
        if frame == 2 {
            ctx.table_set_column_enabled(1, false);
        }
        if frame == 4 {
            ctx.table_set_column_enabled(1, true);
        }
        // Printed after the header row because that is where the layout runs.
        ctx.table_headers_row();
        out.push_str(&format!(
            "frame {frame} flags {:08x} {:08x} {:08x}\n",
            ctx.table_get_column_flags(0),
            ctx.table_get_column_flags(1),
            ctx.table_get_column_flags(2)
        ));
        for row in 0..2 {
            ctx.table_next_row_min(20.0);
            for n in 0..3 {
                let visible = ctx.table_next_column();
                if visible {
                    let cursor = ctx.cursor_pos();
                    out.push_str(&format!(
                        "cell {row} {n} visible 1 col {} cursor {:08x} {:08x}\n",
                        ctx.table_get_column_index(),
                        cursor.x.to_bits(),
                        cursor.y.to_bits()
                    ));
                    ctx.text(match n {
                        0 => "A",
                        1 => "B",
                        _ => "C",
                    });
                } else {
                    out.push_str(&format!(
                        "cell {row} {n} visible 0 col {}\n",
                        ctx.table_get_column_index()
                    ));
                }
            }
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_column_enabled", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `text_wrapped` scenario: `PushTextWrapPos` makes the text break at a narrow column, and
/// `TextWrapped` uses the window's work width. Both take the wrapped size in the layout.
pub fn text_wrapped_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/text_wrapped.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("text wrapped fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario text_wrapped\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        ctx.push_text_wrap_pos(Some(80.0));
        ctx.text("AAAA BBBB CCCC");
        let cursor = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} narrow cursor {:08x} {:08x}\n",
            cursor.x.to_bits(),
            cursor.y.to_bits()
        ));
        ctx.pop_text_wrap_pos();
        ctx.text_wrapped("AAAA BBBB CCCC DDDD EEEE FFFF GGGG HHHH");
        let cursor = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} wrapped cursor {:08x} {:08x}\n",
            cursor.x.to_bits(),
            cursor.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("text_wrapped", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `menu_item_check` scenario: a menu row with the `selected` flag paints its tick in the mark
/// column of the vertical menu, which is an AA stroke and needs the line rows of the fixture.
pub fn menu_item_check_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/menu_item_check.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("menu item check fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario menu_item_check\n");

    for frame in 0..7 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 100.0, y: 100.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        if frame == 0 {
            ctx.open_popup("P");
        }
        // A fixed position, so the scene only depends on the menu rows and not on the
        // reference's avoid-the-mouse offset when the popup opens at the cursor.
        if ctx.begin_popup("P", Some(Vec2 { x: 120.0, y: 90.0 })) {
            ctx.menu_item_ex_selected("AAAA", None, true);
            ctx.menu_item_ex_selected("BBBB", None, false);
            ctx.end_popup();
        }
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("menu_item_check", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `drag_float` scenario: the pointer presses on the widget and then moves to the right.
pub fn drag_float_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/drag_float.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("drag float fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);
    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario drag_float\n");
    let mut value = 0.0f32;
    for frame in 0..7 {
        ctx.io_mut().delta_time = 0.1;
        let x = if (3..=5).contains(&frame) {
            100.0 + (frame - 2) as f32 * 10.0
        } else {
            100.0
        };
        ctx.io_mut().mouse_pos = if frame >= 2 {
            Some(Vec2 { x, y: 77.0 })
        } else {
            None
        };
        ctx.io_mut().mouse_down[0] = (2..=5).contains(&frame);
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.drag_float("D", &mut value, 1.0, 0.0, 100.0);
        out.push_str(&format!(
            "frame {frame} value {:08x} active {}\n",
            bits(value),
            u8::from(ctx.is_item_active())
        ));
        ctx.text("0");
        ctx.end_window();
        if frame == 6 {
            let body = dump("drag_float", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
    }
    out
}

/// The `ini_save` scenario: `SaveIniSettingsToMemory` writes one entry per window with its position,
/// its full size and its collapsed flag, in creation order, each entry followed by a blank line.
pub fn ini_save_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ini_save.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("ini save fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario ini_save\n");

    let flags = WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE;
    for _frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        // The session date is the machine date: excluded from the golden, covered by a unit test.
        ctx.io_mut().config_ini_settings_save_last_used_date = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(flags);
        ctx.begin_window_ex(
            "A",
            Some(Vec2 { x: 80.0, y: 60.0 }),
            Some(Vec2 { x: 200.0, y: 100.0 }),
            false,
        );
        ctx.end_window();
        ctx.set_next_window_flags(flags);
        ctx.begin_window_ex(
            "B",
            Some(Vec2 { x: 140.0, y: 120.0 }),
            Some(Vec2 { x: 220.0, y: 140.0 }),
            false,
        );
        ctx.end_window();
        ctx.end_frame();
    }
    // The harness leaves a `Debug##Default` window open, which the port does not model: its block is
    // dropped here and in the driver so the golden compares the scene's own windows.
    let ini = ctx.save_ini_settings();
    out.push_str("ini_start\n");
    let mut skipping = false;
    for line in ini.split_terminator('\n') {
        if line == "[Window][Debug##Default]" {
            skipping = true;
        } else if skipping && line.is_empty() {
            skipping = false;
        } else if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str("ini_end\n");
    out
}

/// The `group` scenario: `BeginGroup`/`EndGroup` makes the rows between them a single item whose box
/// is their extent, so the next row starts below the whole group and `item_rect` reports that box.
pub fn group_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/group.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("group fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario group\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        ctx.text("A");
        ctx.begin_group();
        ctx.text("B");
        ctx.text("C");
        ctx.end_group();
        let min = ctx.item_rect_min();
        let max = ctx.item_rect_max();
        let cursor = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} group {:08x} {:08x} {:08x} {:08x} cursor {:08x} {:08x}\n",
            min.x.to_bits(),
            min.y.to_bits(),
            max.x.to_bits(),
            max.y.to_bits(),
            cursor.x.to_bits(),
            cursor.y.to_bits()
        ));
        ctx.text("D");
        let after = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after {:08x} {:08x}\n",
            after.x.to_bits(),
            after.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("group", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `align_text_frame_padding` scenario: `AlignTextToFramePadding` pushes the text of the current
/// line down by the frame padding and grows the line to a framed widget's height.
pub fn align_text_frame_padding_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/align_text_frame_padding.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("align text fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario align_text_frame_padding\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        ctx.text("A");
        ctx.same_line_with(0.0, 0.0);
        ctx.align_text_to_frame_padding();
        ctx.text("B");
        let after_b = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after_b {:08x} {:08x}\n",
            after_b.x.to_bits(),
            after_b.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("align_text_frame_padding", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `layout_indent` scenario: `Indent`/`Unindent` move the line start and the cursor by
/// `IndentSpacing`, or by the width given, so the rows below are offset and come back.
pub fn layout_indent_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/layout_indent.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("layout indent fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario layout_indent\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        ctx.text("A");
        ctx.indent(None);
        ctx.text("B");
        let after_b = ctx.cursor_pos();
        ctx.unindent(None);
        ctx.text("C");
        let after_c = ctx.cursor_pos();
        ctx.indent(Some(10.0));
        ctx.text("D");
        let after_d = ctx.cursor_pos();
        ctx.unindent(Some(10.0));
        ctx.text("E");
        let after_e = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after_b {:08x} {:08x} after_c {:08x} {:08x} after_d {:08x} {:08x} after_e {:08x} {:08x}\n",
            after_b.x.to_bits(),
            after_b.y.to_bits(),
            after_c.x.to_bits(),
            after_c.y.to_bits(),
            after_d.x.to_bits(),
            after_d.y.to_bits(),
            after_e.x.to_bits(),
            after_e.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("layout_indent", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `windows_queries` scenario: `IsWindowFocused`, `IsWindowHovered`, `IsWindowCollapsed` and
/// `IsWindowAppearing` read the state of the window that is current, so the scene asks each of the two
/// windows for it; the click on A raises and focuses it.
pub fn windows_queries_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_queries.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("windows queries fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_queries\n");

    let xs = [0.0f32, 0.0, 70.0, 70.0, 70.0];
    let ys = [0.0f32, 0.0, 70.0, 70.0, 70.0];
    let left = [false, false, false, true, false];
    let flags = WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE;
    for frame in 0..5 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 {
            x: xs[frame],
            y: ys[frame],
        });
        ctx.io_mut().mouse_down[0] = left[frame];
        ctx.begin_frame();
        ctx.set_next_window_flags(flags);
        ctx.begin_window_ex(
            "A",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 200.0, y: 120.0 }),
            true,
        );
        let a = (
            ctx.is_window_focused(),
            ctx.is_window_hovered(),
            ctx.is_window_collapsed(),
            ctx.is_window_appearing(),
        );
        ctx.text("A");
        ctx.end_window();
        ctx.set_next_window_flags(flags);
        ctx.begin_window_ex(
            "B",
            Some(Vec2 { x: 150.0, y: 100.0 }),
            Some(Vec2 { x: 200.0, y: 120.0 }),
            true,
        );
        let b = (
            ctx.is_window_focused(),
            ctx.is_window_hovered(),
            ctx.is_window_collapsed(),
            ctx.is_window_appearing(),
        );
        ctx.text("A");
        ctx.end_window();
        out.push_str(&format!(
            "frame {frame} A f{} h{} c{} a{} B f{} h{} c{} a{}\n",
            i32::from(a.0),
            i32::from(a.1),
            i32::from(a.2),
            i32::from(a.3),
            i32::from(b.0),
            i32::from(b.1),
            i32::from(b.2),
            i32::from(b.3)
        ));
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("windows_queries", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `frame_capture` scenario: the capture flags the application reads every frame.
/// `io.want_capture_mouse` follows the hover and the held buttons (a press that started on a window
/// keeps the mouse) and `io.want_capture_keyboard` follows the active item.
pub fn frame_capture_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/frame_capture.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("frame capture fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario frame_capture\n");

    let xs = [0.0f32, 70.0, 70.0, 70.0, 0.0];
    let ys = [0.0f32, 75.0, 75.0, 75.0, 0.0];
    let left = [false, false, true, false, false];
    for frame in 0..5 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 {
            x: xs[frame],
            y: ys[frame],
        });
        ctx.io_mut().mouse_down[0] = left[frame];
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "A",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 200.0, y: 120.0 }),
            true,
        );
        ctx.button("A");
        ctx.end_window();
        out.push_str(&format!(
            "frame {frame} dt {:08x} time {:08x} mouse {} keyboard {}\n",
            ctx.io().delta_time.to_bits(),
            (ctx.time() as f32).to_bits(),
            i32::from(ctx.io().want_capture_mouse),
            i32::from(ctx.io().want_capture_keyboard)
        ));
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("frame_capture", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `table_ini_save` scenario: the `.ini` section of a table. A `Hideable` table hides its second
/// column, which is what makes the block carry the `Visible` flags besides the id and the column count.
pub fn table_ini_save_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/table_ini_save.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("table ini fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario table_ini_save\n");

    let flags = WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE;
    for frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().config_ini_settings_save_last_used_date = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(flags);
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        ctx.begin_table("CTX", 3, table_flags::HIDEABLE, Vec2 { x: 0.0, y: 0.0 });
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);
        if frame == 1 {
            ctx.table_set_column_enabled(1, false);
        }
        ctx.table_headers_row();
        ctx.table_next_row_min(20.0);
        ctx.table_next_column();
        ctx.text("A");
        ctx.table_next_column();
        ctx.text("A");
        ctx.table_next_column();
        ctx.text("A");
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
    }
    let ini = ctx.save_ini_settings();
    out.push_str("ini_start\n");
    let mut skipping = false;
    for line in ini.split_terminator('\n') {
        if line == "[Window][Debug##Default]" {
            skipping = true;
        } else if skipping && line.is_empty() {
            skipping = false;
        } else if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str("ini_end\n");
    out
}

/// The `text_newlines` scenario: `CalcTextSize` counts a line height per `\n`, skips `\r` and does not
/// count a trailing newline, so the height of a text follows the lines it actually draws.
pub fn text_newlines_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/text_newlines.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("text newlines fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario text_newlines\n");
    let texts = ["A", "A\nB", "A\r\nB", "A\n", "A\nB\nC", "\n"];
    for (i, sample) in texts.iter().enumerate() {
        let size = font.calc_text_size(sample, 13.0);
        out.push_str(&format!(
            "text {i} size {:08x} {:08x}\n",
            size.x.to_bits(),
            size.y.to_bits()
        ));
    }

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        ctx.text("A\nB");
        let after = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after {:08x} {:08x}\n",
            after.x.to_bits(),
            after.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("text_newlines", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `ime_input_queue` scenario: the backend queues characters with `add_input_characters_utf8`
/// before the frame and the input text of that frame receives them; the queue is empty on the next.
pub fn ime_input_queue_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ime_input_queue.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("ime input queue fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario ime_input_queue\n");

    let xs = [0.0f32, 70.0, 70.0, 70.0, 0.0];
    let ys = [0.0f32, 80.0, 80.0, 80.0, 0.0];
    let left = [false, true, false, false, false];
    let mut buffer = String::from("A");
    for frame in 0..5 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 {
            x: xs[frame],
            y: ys[frame],
        });
        ctx.io_mut().mouse_down[0] = left[frame];
        if frame == 2 {
            ctx.io_mut().add_input_characters_utf8("áñ");
        }
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "A",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 200.0, y: 120.0 }),
            true,
        );
        ctx.input_text("T", &mut buffer);
        ctx.end_window();
        out.push_str(&format!(
            "frame {frame} buffer {buffer} queue {}\n",
            ctx.io().input_queue_characters.len()
        ));
        ctx.end_frame();
    }
    out
}

/// The `input_text_label` scenario: an `InputText` nobody clicked still draws the caller value and, to
/// its right, the label.
pub fn input_text_label_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_text_label.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input text label fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_text_label\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let mut buffer = String::from("A");
        ctx.input_text("T", &mut buffer);
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("input_text_label", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `window_size_constraints` scenario: `SetNextWindowSizeConstraints` clamps the size the window
/// asks for between its two bounds, and a negative bound leaves that axis as it was.
pub fn window_size_constraints_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_size_constraints.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("window size constraints fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_size_constraints\n");

    let flags = WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE;
    for frame in 0..7 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(flags);
        if frame == 0 {
            ctx.set_next_window_size_constraints(
                Vec2 { x: 100.0, y: 80.0 },
                Vec2 { x: 250.0, y: 160.0 },
            );
            ctx.set_next_window_size(Vec2 { x: 400.0, y: 300.0 });
        } else if frame == 1 {
            ctx.set_next_window_size_constraints(
                Vec2 { x: 100.0, y: 80.0 },
                Vec2 { x: 250.0, y: 160.0 },
            );
            ctx.set_next_window_size(Vec2 { x: 50.0, y: 40.0 });
        } else {
            // A negative bound leaves the axis alone, so the window keeps what it had.
            ctx.set_next_window_size_constraints(
                Vec2 { x: -1.0, y: -1.0 },
                Vec2 { x: -1.0, y: -1.0 },
            );
        }
        ctx.begin_window_ex("S", Some(Vec2 { x: 60.0, y: 60.0 }), None, false);
        let size = ctx.window_size();
        out.push_str(&format!(
            "frame {frame} size {:08x} {:08x}\n",
            size.x.to_bits(),
            size.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("window_size_constraints", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `window_pos_cond` scenario: `set_next_window_pos_first_use_ever` only places the window while it
/// has no stored state, so asking again on the next frame does not move it, while the unconditional call
/// moves it every time.
pub fn window_pos_cond_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_pos_cond.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("window pos cond fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_pos_cond\n");

    let flags = WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE;
    for frame in 0..4 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(flags);
        if frame == 0 {
            ctx.set_next_window_pos_first_use_ever(Vec2 { x: 100.0, y: 100.0 });
        } else if frame == 1 {
            ctx.set_next_window_pos_first_use_ever(Vec2 { x: 200.0, y: 200.0 });
        } else if frame == 3 {
            ctx.set_next_window_pos(Vec2 { x: 200.0, y: 200.0 });
        } else {
            ctx.set_next_window_pos_first_use_ever(Vec2 { x: 30.0, y: 40.0 });
        }
        ctx.begin_window_ex("S", None, Some(Vec2 { x: 120.0, y: 90.0 }), false);
        let pos = ctx.window_pos();
        out.push_str(&format!(
            "frame {frame} pos {:08x} {:08x}\n",
            pos.x.to_bits(),
            pos.y.to_bits()
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("window_pos_cond", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `tables_borders_scroll` scenario: a scrolling table with every border and alternating row
/// backgrounds. The row border that would sit on the table bottom is not drawn.
pub fn tables_borders_scroll_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_borders_scroll.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables borders scroll fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_borders_scroll\n");

    let flags = WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE;
    for frame in 0..1 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 150.0, y: 120.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_wheel = 0.0;
        ctx.begin_frame();
        ctx.set_next_window_flags(flags);
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            3,
            table_flags::SCROLL_Y
                | table_flags::ROW_BG
                | table_flags::BORDERS_OUTER_H
                | table_flags::BORDERS_OUTER_V
                | table_flags::BORDERS_INNER_H
                | table_flags::BORDERS_INNER_V,
            Vec2 { x: 0.0, y: 120.0 },
        );
        for label in ["A", "B", "C"] {
            ctx.table_setup_column(label, 0, 0.0);
        }
        ctx.table_headers_row();
        for _row in 0..10 {
            ctx.table_next_row();
            for label in ["A", "B", "C"] {
                ctx.table_next_column();
                ctx.text(label);
            }
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_borders_scroll", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `tables_sort_multi` scenario: a plain click turns the default sort of A into descending, then
/// a Shift+click on B appends it as the second spec, which makes B draw its order number "2".
pub fn tables_sort_multi_dump() -> String {
    use oxidized_imgui::{Context, Font, Key, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_sort_multi.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables sort multi fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_sort_multi\n");

    let xs = [
        0.0f32, 100.0, 100.0, 100.0, 100.0, 180.0, 180.0, 180.0, 180.0, 0.0,
    ];
    let ys = [0.0f32, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 0.0];
    let downs = [
        false, false, true, false, false, false, true, false, false, false,
    ];
    for frame in 0..10 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().add_key_event(Key::ModShift, frame == 7);
        ctx.io_mut().mouse_pos = Some(Vec2 {
            x: xs[frame],
            y: ys[frame],
        });
        ctx.io_mut().mouse_down[0] = downs[frame];
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let began = ctx.begin_table(
            "SORTM",
            3,
            table_flags::SORTABLE | table_flags::SORT_MULTI,
            Vec2::default(),
        );
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        ctx.table_setup_column(
            "A",
            column_flags::WIDTH_FIXED | column_flags::DEFAULT_SORT,
            60.0,
        );
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);
        ctx.table_headers_row();
        out.push_str(&format!(
            "frame {frame} hovered {}\n",
            ctx.table_get_hovered_column()
        ));
        let shift = ctx.io().key_shift;
        match ctx.table_get_sort_specs() {
            Some((specs, dirty)) => {
                out.push_str(&format!(
                    "frame {frame} specs 1 count {} dirty {} shift {}",
                    specs.len(),
                    i32::from(dirty),
                    i32::from(shift)
                ));
                for (column, direction) in &specs {
                    out.push_str(&format!(" {column}:{direction}"));
                }
                out.push('\n');
            }
            None => out.push_str(&format!(
                "frame {frame} specs 0 count -1 dirty -1 shift {}\n",
                i32::from(shift)
            )),
        }
        ctx.end_table();
        if matches!(frame, 0 | 4 | 7 | 8 | 9) {
            out.push_str(&format!("frame {frame} dump\n"));
            let full = dump("tables_sort_multi", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_reorder` scenario: dragging a header past its edge moves the column to the
/// neighbour's display position. The drag queues the move and the next `BeginTable` applies it, so the
/// frame the drag starts on still draws the old order. Two moves: B before A, then C before A. The
/// hovered column at a fixed mouse position is the text proof that the display order changed.
pub fn tables_reorder_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_reorder.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables reorder fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_reorder\n");

    let xs = [
        0.0f32, 180.0, 180.0, 180.0, 120.0, 120.0, 120.0, 120.0, 280.0, 280.0, 280.0, 170.0, 170.0,
        170.0, 170.0, 170.0, 0.0,
    ];
    let ys = [
        0.0f32, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0,
        75.0, 0.0,
    ];
    let downs = [
        false, false, true, true, true, true, false, false, false, true, true, true, true, false,
        false, false, false,
    ];
    for frame in 0..17 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 {
            x: xs[frame],
            y: ys[frame],
        });
        ctx.io_mut().mouse_down[0] = downs[frame];
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let began = ctx.begin_table("ORDER", 3, table_flags::REORDERABLE, Vec2::default());
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);
        ctx.table_headers_row();
        out.push_str(&format!(
            "frame {frame} hovered {}\n",
            ctx.table_get_hovered_column()
        ));
        ctx.end_table();
        if matches!(frame, 0 | 4 | 5 | 12 | 13 | 15) {
            out.push_str(&format!("frame {frame} dump\n"));
            let full = dump("tables_reorder", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_sort_click` scenario: clicking a header cycles its sort direction, twice
/// (ascending -> descending -> ascending). The frame sequence covers the hover latch the header needs
/// before it can press, the press, and the release that applies the click — on that frame the arrow
/// still shows the old direction, because the reference draws it before handling the click.
///
/// The specs are handed out right after the header row, so `SpecsDirty` shows what the caller sees:
/// it is set when the specs are rebuilt and stays set until the caller clears it.
pub fn tables_sort_click_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_sort_click.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables sort click fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_sort_click\n");

    let xs = [
        0.0f32, 100.0, 100.0, 100.0, 100.0, 100.0, 100.0, 100.0, 100.0, 100.0, 0.0, 0.0,
    ];
    let ys = [
        0.0f32, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 75.0, 0.0, 0.0,
    ];
    let downs = [
        false, false, true, true, false, false, true, true, false, false, false, false,
    ];
    for frame in 0..12 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 {
            x: xs[frame],
            y: ys[frame],
        });
        ctx.io_mut().mouse_down[0] = downs[frame];
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let began = ctx.begin_table("SORT", 3, table_flags::SORTABLE, Vec2::default());
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        ctx.table_setup_column(
            "A",
            column_flags::WIDTH_FIXED | column_flags::DEFAULT_SORT,
            60.0,
        );
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column(
            "C",
            column_flags::WIDTH_FIXED | column_flags::NO_SORT,
            100.0,
        );
        ctx.table_headers_row();
        match ctx.table_get_sort_specs() {
            Some((specs, dirty)) => {
                out.push_str(&format!(
                    "frame {frame} specs 1 count {} dirty {}",
                    specs.len(),
                    i32::from(dirty)
                ));
                for (column, direction) in &specs {
                    out.push_str(&format!(" {column}:{direction}"));
                }
                out.push('\n');
            }
            None => out.push_str(&format!("frame {frame} specs 0 count -1 dirty -1\n")),
        }
        ctx.end_table();
        if matches!(frame, 0 | 2 | 4 | 5 | 8 | 9) {
            out.push_str(&format!("frame {frame} dump\n"));
            let full = dump("tables_sort_click", ctx.draw_list());
            for line in full.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `tables_sort_specs` scenario: `TableGetSortSpecs` right after the first row, on a sortable table
/// whose second column asked for the default sort.
pub fn tables_sort_specs_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags, table_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_sort_specs\n");

    let began = ctx.begin_table("T", 3, table_flags::SORTABLE, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column(
        "B",
        column_flags::WIDTH_FIXED | column_flags::DEFAULT_SORT,
        80.0,
    );
    ctx.table_setup_column(
        "C",
        column_flags::WIDTH_FIXED | column_flags::NO_SORT,
        100.0,
    );
    ctx.table_next_row_min(20.0);
    ctx.table_next_column();
    ctx.dummy(Vec2 { x: 10.0, y: 10.0 });

    match ctx.table_get_sort_specs() {
        Some((specs, dirty)) => {
            out.push_str(&format!(
                "specs 1 count {} dirty {}\n",
                specs.len(),
                i32::from(dirty)
            ));
            for (n, (column, direction)) in specs.iter().enumerate() {
                out.push_str(&format!("spec {n} column {column} direction {direction}\n"));
            }
        }
        None => out.push_str("specs 0 count -1 dirty -1\n"),
    }
    ctx.end_table();

    let full = dump("tables_sort_specs", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_sort_tristate` scenario: a sortable table with `SortTristate` and no default column. It
/// still starts with exactly one spec, on the first sortable column.
pub fn tables_sort_tristate_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags, table_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_sort_tristate\n");

    let began = ctx.begin_table(
        "T",
        2,
        table_flags::SORTABLE | table_flags::SORT_TRISTATE,
        Vec2::default(),
    );
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_next_row_min(20.0);
    ctx.table_next_column();
    ctx.dummy(Vec2 { x: 10.0, y: 10.0 });

    match ctx.table_get_sort_specs() {
        Some((specs, dirty)) => out.push_str(&format!(
            "specs 1 count {} dirty {}\n",
            specs.len(),
            i32::from(dirty)
        )),
        None => out.push_str("specs 0 count -1 dirty -1\n"),
    }
    ctx.end_table();

    let full = dump("tables_sort_tristate", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_sort_arrow` scenario: the sort arrow a sortable header draws for the columns the specs
/// point at, with the sort order number when the spec is not the first one. `SortMulti` lets two
/// columns keep orders 0 and 1, `PreferSortDescending` turns the second arrow down, and the `NoSort`
/// column draws no arrow at all.
///
/// The atlas line rows travel in the fixture because the arrows are anti-aliased strokes, and every
/// glyph the scenario draws is in the glyph table beside them.
pub fn tables_sort_arrow_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_sort_arrow.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables sort arrow fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "S",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_sort_arrow\n");

    let window_pos = ctx.window().pos;
    let local = |p: Vec2| Vec2 {
        x: p.x - window_pos.x,
        y: p.y - window_pos.y,
    };
    let began = ctx.begin_table(
        "SORT",
        3,
        table_flags::SORTABLE | table_flags::SORT_MULTI,
        Vec2::default(),
    );
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column(
        "A",
        column_flags::WIDTH_FIXED | column_flags::DEFAULT_SORT,
        60.0,
    );
    ctx.table_setup_column(
        "B",
        column_flags::WIDTH_FIXED
            | column_flags::DEFAULT_SORT
            | column_flags::PREFER_SORT_DESCENDING,
        80.0,
    );
    ctx.table_setup_column(
        "C",
        column_flags::WIDTH_FIXED | column_flags::NO_SORT,
        100.0,
    );

    // The reference builds the specs here, which is what linearizes the two default sort orders.
    match ctx.table_get_sort_specs() {
        Some((specs, dirty)) => {
            out.push_str(&format!(
                "specs 1 count {} dirty {}\n",
                specs.len(),
                i32::from(dirty)
            ));
            for (n, (column, direction)) in specs.iter().enumerate() {
                out.push_str(&format!("spec {n} column {column} direction {direction}\n"));
            }
        }
        None => out.push_str("specs 0 count -1 dirty -1\n"),
    }

    ctx.table_headers_row();
    out.push_str(&format!(
        "after headers rowindex {}\n",
        ctx.table_get_row_index()
    ));

    ctx.end_table();
    let end_cursor = local(ctx.cursor_screen_pos());
    out.push_str(&format!(
        "after cursor {:08x} {:08x}\n",
        bits(end_cursor.x),
        bits(end_cursor.y)
    ));

    let full = dump("tables_sort_arrow", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_column_sorted_flag` scenario: the `IsSorted` bit of `TableGetColumnFlags`, which marks
/// the columns the sort specs point at.
pub fn tables_column_sorted_flag_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags, table_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_column_sorted_flag\n");

    let began = ctx.begin_table("T", 3, table_flags::SORTABLE, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column(
        "B",
        column_flags::WIDTH_FIXED | column_flags::DEFAULT_SORT,
        80.0,
    );
    ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);
    ctx.table_next_row_min(20.0);
    ctx.table_next_column();
    ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
    out.push_str(&format!(
        "flags {:08x} {:08x} {:08x}\n",
        ctx.table_get_column_flags(0),
        ctx.table_get_column_flags(1),
        ctx.table_get_column_flags(2)
    ));
    ctx.end_table();

    let full = dump("tables_column_sorted_flag", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `tables_after_end` scenario: the query API once the table is closed. Every getter answers
/// without a table instead of failing.
pub fn tables_after_end_dump() -> String {
    use oxidized_imgui::{Context, Vec2, WindowFlags, column_flags};

    let mut ctx = Context::new();
    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_after_end\n");

    let began = ctx.begin_table("T", 2, 0, Vec2::default());
    out.push_str(&format!("table begin {}\n", i32::from(began)));
    ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
    ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
    ctx.table_next_row_min(20.0);
    ctx.table_next_column();
    ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
    ctx.end_table();

    let sortable = i32::from(ctx.table_get_sort_specs().is_some());
    out.push_str(&format!(
        "after row {} col {} count {} hovered col {} row {} flags {:08x} sortable {}\n",
        ctx.table_get_row_index(),
        ctx.table_get_column_index(),
        ctx.table_get_column_count(),
        ctx.table_get_hovered_column(),
        ctx.table_get_hovered_row(),
        ctx.table_get_column_flags(0),
        sortable
    ));

    let full = dump("tables_after_end", ctx.draw_list());
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `text_draw` scenario: glyph quads for a short string.
///
/// UVs are **omitted on purpose**: the atlas coordinates depend on the reference's internal
/// packer and differ between runs of the same driver, so they cannot be a stable contract. What is
/// compared is the geometry (positions, colours, indices), which is what text layout decides.
pub fn text_draw_dump() -> String {
    use oxidized_imgui::{Font, Vec2};

    // The atlas is only stable inside the process that baked it, so the table travels with the
    // scenario as a fixture written by the same reference run that produced the golden.
    const GLYPHS: &str = include_str!("../tests/fixtures/text_draw.glyphs.txt");
    let font = Font::from_pinned(GLYPHS).expect("glyph fixture");

    let mut list = DrawList::new();
    list.white_uv = WHITE_UV;
    list.fringe_scale = 1.0;
    // The reference calls `ImFont::RenderText` with the display rectangle as the clip, on a list
    // whose command clip is still zero, so the text is drawn against the rectangle it passes.
    list.add_text_in(
        &font,
        13.0,
        Vec2 { x: 10.0, y: 20.0 },
        0xFFFF_FFFF,
        "Hi",
        Some([0.0, 0.0, 1280.0, 720.0]),
        None,
    );
    dump("text_draw", &list)
}
/// The `button` scenario: one button, six frames of mouse input, printing the item rect, the
/// hover/active state, the return value and the cursor afterwards.
pub fn button_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let frames: [(f32, f32, bool); 6] = [
        (0.0, 0.0, false),
        (96.0, 89.0, false),
        (96.0, 89.0, true),
        (96.0, 89.0, true),
        (96.0, 89.0, false),
        (96.0, 89.0, false),
    ];

    let mut ctx = Context::new();
    // The reference runs one frame before the loop so its font is available.
    ctx.begin_frame();
    ctx.end_frame();

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario button\n");

    for (i, (x, y, down)) in frames.iter().enumerate() {
        {
            let io = ctx.io_mut();
            io.delta_time = 0.1;
            io.mouse_pos = Some(Vec2 { x: *x, y: *y });
            io.mouse_down[0] = *down;
        }
        ctx.begin_frame();
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.set_cursor_screen_pos(Vec2 { x: 80.0, y: 80.0 });
        let ret = ctx.button("Hi");
        let min = ctx.item_rect_min();
        let max = ctx.item_rect_max();
        let cursor = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "f{i} pos {:08x} {:08x} down {} rect {:08x} {:08x} {:08x} {:08x} hov {} act {} ret {} cursor {:08x} {:08x}\n",
            bits(*x),
            bits(*y),
            *down as u8,
            bits(min.x),
            bits(min.y),
            bits(max.x),
            bits(max.y),
            ctx.is_item_hovered() as u8,
            ctx.is_item_active() as u8,
            ret as u8,
            bits(cursor.x),
            bits(cursor.y),
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `widgets_basic` scenario: a label's item rect and a checkbox over six frames.
pub fn widgets_basic_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    // The checkbox strokes its mark here, so the line table has to be pinned.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    ctx.begin_frame();
    ctx.end_frame();

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario widgets_basic\n");

    // Label.
    {
        let io = ctx.io_mut();
        io.delta_time = 0.1;
        io.mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        io.mouse_down[0] = false;
    }
    ctx.begin_frame();
    ctx.begin_window(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
    );
    ctx.set_cursor_screen_pos(Vec2 { x: 80.0, y: 80.0 });
    ctx.label("Hi");
    let min = ctx.item_rect_min();
    let max = ctx.item_rect_max();
    let cursor = ctx.cursor_screen_pos();
    out.push_str(&format!(
        "label rect {:08x} {:08x} {:08x} {:08x} cursor {:08x} {:08x}\n",
        bits(min.x),
        bits(min.y),
        bits(max.x),
        bits(max.y),
        bits(cursor.x),
        bits(cursor.y)
    ));
    ctx.end_window();
    ctx.end_frame();

    // Checkbox.
    let frames: [(f32, f32, bool); 6] = [
        (0.0, 0.0, false),
        (98.0, 89.0, false),
        (98.0, 89.0, true),
        (98.0, 89.0, false),
        (0.0, 0.0, false),
        (98.0, 89.0, true),
    ];
    let mut value = false;
    for (i, (x, y, down)) in frames.iter().enumerate() {
        {
            let io = ctx.io_mut();
            io.delta_time = 0.1;
            io.mouse_pos = Some(Vec2 { x: *x, y: *y });
            io.mouse_down[0] = *down;
        }
        ctx.begin_frame();
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.set_cursor_screen_pos(Vec2 { x: 80.0, y: 80.0 });
        let ret = ctx.checkbox("Hi", &mut value);
        let min = ctx.item_rect_min();
        let max = ctx.item_rect_max();
        let cursor = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "cb{i} rect {:08x} {:08x} {:08x} {:08x} hov {} act {} v {} ret {} cursor {:08x} {:08x}\n",
            bits(min.x),
            bits(min.y),
            bits(max.x),
            bits(max.y),
            ctx.is_item_hovered() as u8,
            ctx.is_item_active() as u8,
            value as u8,
            ret as u8,
            bits(cursor.x),
            bits(cursor.y),
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `slider_basic` scenario: a float slider pressed, dragged and released.
pub fn slider_basic_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let frames: [(f32, f32, bool); 5] = [
        (0.0, 0.0, false),
        (130.0, 129.0, false),
        (130.0, 129.0, true),
        (150.0, 129.0, true),
        (150.0, 129.0, false),
    ];

    let mut ctx = Context::new();
    ctx.begin_frame();
    ctx.end_frame();

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario slider_basic\n");

    let mut value = 5.0f32;
    for (i, (x, y, down)) in frames.iter().enumerate() {
        {
            let io = ctx.io_mut();
            io.delta_time = 0.1;
            io.mouse_pos = Some(Vec2 { x: *x, y: *y });
            io.mouse_down[0] = *down;
        }
        ctx.begin_frame();
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.set_cursor_screen_pos(Vec2 { x: 80.0, y: 120.0 });
        let ret = ctx.slider_float("S", &mut value, 0.0, 10.0, 100.0);
        let min = ctx.item_rect_min();
        let max = ctx.item_rect_max();
        let cursor = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "sl{i} rect {:08x} {:08x} {:08x} {:08x} hov {} act {} v {:08x} ret {} cursor {:08x} {:08x}\n",
            bits(min.x),
            bits(min.y),
            bits(max.x),
            bits(max.y),
            ctx.is_item_hovered() as u8,
            ctx.is_item_active() as u8,
            bits(value),
            ret as u8,
            bits(cursor.x),
            bits(cursor.y),
        ));
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `style_defaults` scenario: the default style's colours, roundings and border sizes — the
/// value layer of appearance.
pub fn style_defaults_dump() -> String {
    use oxidized_imgui::{Col, Style};

    let style = Style::default();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario style_defaults\n");

    let entries: [(&str, Col); 17] = [
        ("Text", Col::Text),
        ("TextDisabled", Col::TextDisabled),
        ("WindowBg", Col::WindowBg),
        ("FrameBg", Col::FrameBg),
        ("FrameBgHovered", Col::FrameBgHovered),
        ("FrameBgActive", Col::FrameBgActive),
        ("Button", Col::Button),
        ("ButtonHovered", Col::ButtonHovered),
        ("ButtonActive", Col::ButtonActive),
        ("CheckMark", Col::CheckMark),
        ("SliderGrab", Col::SliderGrab),
        ("SliderGrabActive", Col::SliderGrabActive),
        ("Border", Col::Border),
        ("Separator", Col::Separator),
        ("Header", Col::Header),
        ("HeaderHovered", Col::HeaderHovered),
        ("HeaderActive", Col::HeaderActive),
    ];
    for (name, col) in entries {
        out.push_str(&format!("col {name} {:08x}\n", style.color_u32(col)));
    }

    out.push_str(&format!(
        "round frame {:08x} window {:08x} grab {:08x} child {:08x} popup {:08x} scrollbar {:08x} tab {:08x}\n",
        bits(style.frame_rounding),
        bits(style.window_rounding),
        bits(style.grab_rounding),
        bits(style.child_rounding),
        bits(style.popup_rounding),
        bits(style.scrollbar_rounding),
        bits(style.tab_rounding),
    ));
    out.push_str(&format!(
        "border window {:08x} frame {:08x} child {:08x} popup {:08x}\n",
        bits(style.window_border_size),
        bits(style.frame_border_size),
        bits(style.child_border_size),
        bits(style.popup_border_size),
    ));
    out
}

/// The `aa_round_rect` scenario: a rounded rectangle, antialiased. Prints the corner arc points
/// and then the full draw list. `arc_step` is pinned: the reference's automatic segment count is
/// not ported yet.
pub fn aa_round_rect_dump() -> String {
    use oxidized_imgui::{DrawList, Vec2};

    let min = Vec2 { x: 10.5, y: 20.25 };
    let max = Vec2 { x: 60.5, y: 50.75 };

    let points = DrawList::path_rect_rounded(min, max, 5.0);
    let mut list = DrawList::new();
    list.white_uv = WHITE_UV;
    list.fringe_scale = 1.0;
    list.add_rect_filled_aa_rounded(min, max, 5.0, COL);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario aa_round_rect\n");
    for (i, p) in points.iter().enumerate() {
        out.push_str(&format!("p {i} {:08x} {:08x}\n", bits(p.x), bits(p.y)));
    }
    let full = dump("aa_round_rect", &list);
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The `arc_steps` scenario: the reference's automatic corner sampling for a range of radii, as the
/// number of points it produces for a rounded rectangle and the step that follows from it.
pub fn arc_steps_dump() -> String {
    use oxidized_imgui::{DrawList, Vec2};

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario arc_steps\n");
    for radius in 1..=14u32 {
        let points = DrawList::path_rect_rounded(
            Vec2 { x: 10.5, y: 20.25 },
            Vec2 {
                x: 200.5,
                y: 150.75,
            },
            radius as f32,
        );
        let per_corner = points.len() / 4;
        let step = 12 / (per_corner as i32 - 1);
        out.push_str(&format!(
            "r {radius} rect_pts {} step {step}\n",
            points.len()
        ));
    }
    out
}

/// The `bezier_points` scenario: the auto-tessellated points of a cubic bezier. Pure arithmetic, so
/// this is the one curve that can be compared bit for bit.
pub fn bezier_points_dump() -> String {
    use oxidized_imgui::Vec2;

    let mut path = vec![Vec2 { x: 10.0, y: 10.0 }];
    oxidized_imgui::path_bezier_cubic_to(
        &mut path,
        Vec2 { x: 50.0, y: 90.0 },
        Vec2 { x: 130.0, y: -20.0 },
        Vec2 { x: 180.0, y: 60.0 },
        1.12,
        1.0,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario bezier_points\n");
    out.push_str(&format!("n {}\n", path.len()));
    for (i, p) in path.iter().enumerate() {
        out.push_str(&format!("p {i} {:08x} {:08x}\n", bits(p.x), bits(p.y)));
    }
    out
}

/// The `button_draw` scenario: the draw list of a frame holding a single button, in a window
/// without background so the list contains only the widget. The glyph table travels as a fixture
/// because the atlas is only stable inside the reference process.
pub fn button_draw_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    const GLYPHS: &str = include_str!("../tests/fixtures/button_draw.glyphs.txt");
    let font = Font::from_pinned(GLYPHS).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );
    ctx.set_cursor_screen_pos(Vec2 { x: 80.0, y: 80.0 });
    ctx.set_font_for_drawing(font);
    let _ = ctx.button("Hi");
    let out = dump("button_draw", ctx.draw_list());
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `window_bg` scenario: a window background with no border.
pub fn window_bg_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    ctx.style_mut().window_border_size = 0.0;
    ctx.begin_frame();
    ctx.begin_window(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
    );
    ctx.end_window();
    dump("window_bg", ctx.draw_list())
}

/// The `window_border` scenario: a window with its background and one-pixel border.
pub fn window_border_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    ctx.begin_frame();
    ctx.begin_window(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
    );
    ctx.end_window();
    dump("window_border", ctx.draw_list())
}

/// The `window_title` scenario: a titled window, so the title band and its text are in the list.
pub fn window_title_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    // Read at run time: the fixture is written by the reference in the same run as the golden, and
    // an atlas re-bake can move a glyph by a pixel, so a compile-time copy could be stale.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_title.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.begin_frame();
    ctx.begin_window_titled(
        "W",
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
    );
    ctx.end_window();
    dump("window_title", ctx.draw_list())
}

/// The `cmd_offsets` scenario: two commands in one list, so each carries the cumulative vertex and
/// index offsets of the buffers at the moment it opened.
pub fn cmd_offsets_dump() -> String {
    use oxidized_imgui::{DrawList, Vec2};

    let mut list = DrawList::new();
    list.white_uv = WHITE_UV;
    list.fringe_scale = 1.0;
    list.add_rect_filled(
        Vec2 { x: 10.0, y: 10.0 },
        Vec2 { x: 50.0, y: 30.0 },
        0xFF00_00FF,
    );
    list.push_clip_rect(Vec2 { x: 20.0, y: 20.0 }, Vec2 { x: 80.0, y: 60.0 }, false);
    list.add_rect_filled(
        Vec2 { x: 30.0, y: 25.0 },
        Vec2 { x: 70.0, y: 45.0 },
        0xFF00_FF00,
    );
    dump("cmd_offsets", &list)
}
/// The `scene_window_button` scenario: a titled window with a button inside, compared whole. The
/// reference settles for twelve frames first, because a window does not know its title bar height
/// during its first one; the dump is taken after the window closes, pinning the command list too.
pub fn scene_window_button_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/scene_window_button.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.begin_frame();
    ctx.begin_window_titled(
        "W",
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
    );
    let _ = ctx.button("Hi");
    ctx.end_window();
    let out = dump("scene_window_button", ctx.draw_list());
    ctx.end_frame();
    out
}
/// The `button_states` scenario: the same button resting, hovered and held down. The frames run in
/// order so the press registers, and each state is dumped right after its frame.
pub fn button_states_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/button_states.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario button_states\n");

    let run = |ctx: &mut Context, label: &str, mx: f32, my: f32, down: bool, out: &mut String| {
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        ctx.set_cursor_screen_pos(Vec2 { x: 80.0, y: 80.0 });
        let _ = ctx.button("Hi");
        // The reference's list is dumped after the window closes, which is why it carries the
        // trailing empty command the clip pop opens.
        ctx.end_window();
        let section = dump(label, ctx.draw_list());
        out.push_str(&format!("state {label}\n"));
        for line in section.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    run(&mut ctx, "resting", 0.0, 0.0, false, &mut out);
    run(&mut ctx, "hovered", 85.0, 85.0, false, &mut out);
    run(&mut ctx, "active", 85.0, 85.0, true, &mut out);
    out
}
/// The `button_border` scenario: the button with `FrameBorderSize` set, so its frame has an outline.
pub fn button_border_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/button_border.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.style_mut().frame_border_size = 1.0;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        false,
    );
    ctx.set_cursor_screen_pos(Vec2 { x: 80.0, y: 80.0 });
    let _ = ctx.button("Hi");
    ctx.end_window();
    let out = dump("button_border", ctx.draw_list());
    ctx.end_frame();
    out
}
/// The `aa_strokes` scenario: the anti-aliased stroke path **with the atlas line textures**, which
/// is the path a real window's draw list takes. Three lines of different thickness, an open
/// polyline with a soft join, the inside stroke with anti-aliased ends that a window icon uses, a
/// corner sharp enough to bevel, and a closed inside stroke.
///
/// The line table is a pinned input: the atlas packer decides where the rows land, so the fixture
/// is written by the same reference run that produced the golden.
pub fn aa_strokes_dump() -> String {
    use oxidized_imgui::{DrawList, Vec2, draw_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/aa_strokes.lineuvs.txt"
    );
    let text = std::fs::read_to_string(path).expect("line uv fixture");

    let mut list = DrawList::new();
    list.white_uv = WHITE_UV;
    list.fringe_scale = 1.0;
    list.tex_uv_lines = parse_line_uvs(&text);
    // `ImDrawListSharedData::InitialDrawFlags`: the defaults a window's draw list starts with.
    list.flags = draw_flags::AALINES
        | draw_flags::AAFILL
        | draw_flags::USE_TEX_FOR_ROUND_CORNERS
        | draw_flags::ALLOW_TEX_FOR_ROUND_CORNERS;

    let p = |x: f32, y: f32| Vec2 { x, y };

    list.add_line(p(10.0, 10.0), p(50.0, 30.0), COL, 1.0, 0);
    list.add_line(p(10.0, 40.0), p(50.0, 60.0), COL, 2.0, 0);
    list.add_line(p(10.0, 70.0), p(50.0, 90.0), COL, 4.0, 0);

    let points = [p(70.5, 10.25), p(120.5, 45.75), p(180.25, 20.5)];
    list.add_polyline(&points, COL, 3.0, 0);

    // The shape a window's collapse arrow takes: inside stroke, anti-aliased ends, soft join.
    let arrow = [p(70.5, 120.25), p(75.5, 125.75), p(80.5, 120.25)];
    list.add_polyline(
        &arrow,
        COL,
        2.0,
        draw_flags::STROKE_INSIDE | draw_flags::AALINE_ENDS,
    );

    // A corner sharp enough that the miter limit turns the join into a clipped bevel.
    let sharp = [p(10.5, 200.25), p(200.5, 200.75), p(10.5, 205.25)];
    list.add_polyline(
        &sharp,
        COL,
        2.0,
        draw_flags::STROKE_INSIDE | draw_flags::AALINE_ENDS,
    );

    list.add_rect_border_inside_aa(p(100.5, 100.25), p(180.5, 150.75), COL, 2.0);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario aa_strokes\n");
    out.push_str(&format!("list_flags {:08x}\n", list.flags));
    let full = dump("aa_strokes", &list);
    for line in full.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Reads the atlas line-texture table the reference wrote: one `line <n> <u0> <u1> <v> <1/width>`
/// per baked thickness, as raw float bits. Rows of the other tables a fixture may carry (the font
/// header and the glyphs) are ignored, so one file can hold both.
fn parse_line_uvs(text: &str) -> Vec<[f32; 4]> {
    let mut table: Vec<[f32; 4]> = vec![[0.0; 4]; 46];
    for line in text.lines().filter(|l| l.starts_with("line ")) {
        let mut fields = line.split_whitespace();
        assert_eq!(fields.next(), Some("line"), "unexpected line fixture row");
        let index: usize = fields.next().expect("index").parse().expect("line index");
        let mut entry = [0.0f32; 4];
        for slot in entry.iter_mut() {
            let bits = u32::from_str_radix(fields.next().expect("value"), 16).expect("hex bits");
            *slot = f32::from_bits(bits);
        }
        table[index] = entry;
    }
    table
}

/// The `window_icons` scenario: a titled window that carries both window icons — a close cross
/// because it is closable, a collapse arrow because it is collapsible — dumped whole.
///
/// The title is text and the icons are strokes, so the fixture carries both pinned tables: the
/// glyphs and the atlas line rows.
pub fn window_icons_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_icons.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("window icons fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut open = true;
    // The reference settles first: a window does not know its title bar height during its first
    // frame. The port computes it directly, but runs the same frames so both sides are compared
    // after the same history.
    let mut out = String::new();
    for frame in 0..14 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.begin_window_titled_with_icons(
            "W",
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            Some(&mut open),
            true,
        );
        ctx.end_window();
        if frame == 13 {
            // Dumped after the window closes, like the other window scenarios.
            out = dump("window_icons", ctx.draw_list());
        }
        ctx.end_frame();
    }
    out
}

/// The `window_icons_states` scenario: the same window hovered, held, released inside and outside,
/// collapsed and expanded. Each state is one dumped section taken right after its frame, and each
/// prints the flags the frame produced: `open`, `collapsed` and what `Begin` returned.
pub fn window_icons_states_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_icons_states.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("window icons fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut open = true;

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_icons_states\n");

    // Settle, then one extra frame that wires the atlas tables, like the reference does.
    for _ in 0..14 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.begin_window_titled_with_icons(
            "W",
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            Some(&mut open),
            true,
        );
        ctx.end_window();
        ctx.end_frame();
    }

    // The two icon squares: the arrow at (65, 63) and the cross at (342, 63), 13x13 each.
    let (arrow_x, arrow_y) = (70.0f32, 69.0f32);
    let (close_x, close_y) = (348.0f32, 69.0f32);

    let s = |ctx: &mut oxidized_imgui::Context,
             out: &mut String,
             open: &mut bool,
             name: &str,
             mx: f32,
             my: f32,
             down: bool| {
        icons_state_section(ctx, out, open, name, mx, my, down);
    };

    s(&mut ctx, &mut out, &mut open, "resting", 0.0, 0.0, false);
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "hover_arrow",
        arrow_x,
        arrow_y,
        false,
    );
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "hover_close",
        close_x,
        close_y,
        false,
    );
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "held_close",
        close_x,
        close_y,
        true,
    );
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "released_close",
        close_x,
        close_y,
        false,
    );

    // The same press, released away from the button: it must not close.
    open = true;
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "held_close_again",
        close_x,
        close_y,
        true,
    );
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "released_outside",
        100.0,
        150.0,
        false,
    );

    // Collapse with the arrow, then expand again.
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "held_arrow",
        arrow_x,
        arrow_y,
        true,
    );
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "released_arrow",
        arrow_x,
        arrow_y,
        false,
    );
    s(&mut ctx, &mut out, &mut open, "collapsed", 0.0, 0.0, false);
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "collapsed_hover_arrow",
        arrow_x,
        arrow_y,
        false,
    );
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "held_arrow_collapsed",
        arrow_x,
        arrow_y,
        true,
    );
    s(
        &mut ctx,
        &mut out,
        &mut open,
        "released_arrow_collapsed",
        arrow_x,
        arrow_y,
        false,
    );
    s(&mut ctx, &mut out, &mut open, "expanded", 0.0, 0.0, false);
    out
}

/// One frame of the `window_icons_states` scenario, dumped with the flags it produced.
fn icons_state_section(
    ctx: &mut oxidized_imgui::Context,
    out: &mut String,
    open: &mut bool,
    name: &str,
    mx: f32,
    my: f32,
    down: bool,
) {
    use oxidized_imgui::Vec2;

    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
    ctx.io_mut().mouse_down[0] = down;
    ctx.begin_frame();
    let began = ctx.begin_window_titled_with_icons(
        "W",
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        Some(open),
        true,
    );
    let collapsed = ctx.window().collapsed;
    ctx.end_window();
    out.push_str(&format!(
        "state {name} open {} collapsed {} began {}\n",
        *open as u8, collapsed as u8, began as u8
    ));
    // The reference dumps right after the frame, before the next one resets the list.
    let body = dump("window_icons_states", ctx.draw_list());
    for line in body.lines().skip(2) {
        out.push_str(line);
        out.push('\n');
    }
    ctx.end_frame();
}

/// The `window_icons_drag` scenario: the mouse grabs the collapse arrow and drags past the
/// threshold, which starts moving the window (the reference's `CollapseButton` calls
/// `StartMouseMovingWindow`). Each state prints the window position, so a mismatch says where the
/// window actually was.
///
/// The window is movable here — no `ImGuiWindowFlags_NoMove` — and its position is only requested
/// on the first frame, because asking for it every frame would override the drag.
pub fn window_icons_drag_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_icons_drag.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("window icons fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut open = true;

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_icons_drag\n");

    let frame = |ctx: &mut Context, out: &mut String, open: &mut bool, first: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        let pos = if first {
            Some(Vec2 { x: 60.0, y: 60.0 })
        } else {
            None
        };
        let size = if first {
            Some(Vec2 { x: 300.0, y: 200.0 })
        } else {
            None
        };
        ctx.begin_window_titled_with_icons("W", "W", pos, size, Some(open), false);
        ctx.end_window();
        ctx.end_frame();
        let _ = out;
    };

    // Settle: the first frame places the window, the rest keep it where it is.
    frame(&mut ctx, &mut out, &mut open, true);
    for _ in 0..13 {
        frame(&mut ctx, &mut out, &mut open, false);
    }

    let section = |ctx: &mut Context,
                   out: &mut String,
                   open: &mut bool,
                   name: &str,
                   mx: f32,
                   my: f32,
                   down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        let began = ctx.begin_window_titled_with_icons("W", "W", None, None, Some(open), false);
        let pos = ctx.window().pos;
        let collapsed = ctx.window().collapsed;
        ctx.end_window();
        out.push_str(&format!(
            "state {name} pos {:08x} {:08x} open {} collapsed {} began {} down {}\n",
            pos.x.to_bits(),
            pos.y.to_bits(),
            *open as u8,
            collapsed as u8,
            began as u8,
            down as u8
        ));
        let body = dump("window_icons_drag", ctx.draw_list());
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    section(&mut ctx, &mut out, &mut open, "idle", 0.0, 0.0, false);
    section(
        &mut ctx,
        &mut out,
        &mut open,
        "hover_arrow",
        70.0,
        69.0,
        false,
    );
    section(&mut ctx, &mut out, &mut open, "press", 70.0, 69.0, true);
    section(
        &mut ctx,
        &mut out,
        &mut open,
        "below_threshold",
        74.0,
        70.0,
        true,
    );
    section(
        &mut ctx,
        &mut out,
        &mut open,
        "drag_start",
        90.0,
        90.0,
        true,
    );
    section(&mut ctx, &mut out, &mut open, "dragged", 110.0, 100.0, true);
    section(
        &mut ctx, &mut out, &mut open, "released", 110.0, 100.0, false,
    );
    section(
        &mut ctx,
        &mut out,
        &mut open,
        "after_release",
        0.0,
        0.0,
        false,
    );
    out
}

/// The `windows_order` scenario: two overlapping titled windows and what a click does to the order
/// they are rendered in.
///
/// The dump is the renderer's view — the `ImDrawList`s `GetDrawData()` would hand the backend, in
/// order — plus the window the mouse is over. The click's own frame already shows the raised order,
/// because the reference raises before it builds the draw data.
pub fn windows_order_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_order.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&glyphs).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_order\n");

    let frame =
        |ctx: &mut Context, out: &mut String, n: usize, tag: &str, mx: f32, my: f32, down: bool| {
            ctx.io_mut().delta_time = 0.1;
            ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
            ctx.io_mut().mouse_down[0] = down;
            ctx.begin_frame();
            ctx.begin_window_titled(
                "A",
                "A",
                Some(Vec2 { x: 60.0, y: 60.0 }),
                Some(Vec2 { x: 300.0, y: 200.0 }),
            );
            ctx.end_window();
            ctx.begin_window_titled(
                "B",
                "B",
                Some(Vec2 { x: 110.0, y: 100.0 }),
                Some(Vec2 { x: 300.0, y: 200.0 }),
            );
            ctx.end_window();
            let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
            ctx.end_frame();
            let lists = ctx.render_lists();
            out.push_str(&format!(
                "frame {n} {tag} hovered {hovered} lists {}\n",
                lists.len()
            ));
            for (i, (name, list)) in lists.iter().enumerate() {
                out.push_str(&format!("list {i} {name}\n"));
                let body = dump("windows_order", list);
                for line in body.lines().skip(2) {
                    out.push_str(line);
                    out.push('\n');
                }
            }
        };

    for _ in 0..6 {
        frame(&mut ctx, &mut out, 0, "settle", 0.0, 0.0, false);
    }
    out.clear();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_order\n");

    frame(&mut ctx, &mut out, 0, "idle", 0.0, 0.0, false);
    frame(&mut ctx, &mut out, 1, "press_a_only", 70.0, 70.0, true);
    frame(&mut ctx, &mut out, 2, "release_a_only", 70.0, 70.0, false);
    frame(&mut ctx, &mut out, 3, "idle_a_on_top", 0.0, 0.0, false);
    frame(&mut ctx, &mut out, 4, "press_both", 200.0, 150.0, true);
    frame(&mut ctx, &mut out, 5, "release_both", 200.0, 150.0, false);
    frame(&mut ctx, &mut out, 6, "press_b_only", 400.0, 290.0, true);
    frame(&mut ctx, &mut out, 7, "release_b_only", 400.0, 290.0, false);
    frame(&mut ctx, &mut out, 8, "idle_b_on_top", 0.0, 0.0, false);
    out
}

/// The `windows_focus` scenario: `SetNextWindowFocus` raises a window to the front of the display
/// order and gives it the focus without a click, so the draw order and the title bar colour swap.
pub fn windows_focus_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_focus.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("windows focus fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_focus\n");

    // `focus_a` and `focus_b` name the window the caller asks for; `None` leaves the order alone.
    let frame = |ctx: &mut Context,
                 out: &mut String,
                 n: usize,
                 tag: &str,
                 focus: Option<usize>,
                 record: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if focus == Some(0) {
            ctx.set_next_window_focus();
        }
        ctx.begin_window_titled(
            "A",
            "A",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.end_window();
        if focus == Some(1) {
            ctx.set_next_window_focus();
        }
        ctx.begin_window_titled(
            "B",
            "B",
            Some(Vec2 { x: 110.0, y: 100.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.end_window();
        let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
        ctx.end_frame();
        if !record {
            return;
        }
        let lists = ctx.render_lists();
        out.push_str(&format!(
            "frame {n} {tag} hovered {hovered} lists {}\n",
            lists.len()
        ));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("windows_focus", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    };

    // B is created last, so it starts on top; the frames then move the focus by hand.
    for _ in 0..6 {
        frame(&mut ctx, &mut out, 0, "", None, false);
    }
    frame(&mut ctx, &mut out, 0, "idle", None, true);
    frame(&mut ctx, &mut out, 1, "focus_a", Some(0), true);
    frame(&mut ctx, &mut out, 2, "idle_a_on_top", None, true);
    frame(&mut ctx, &mut out, 3, "focus_b", Some(1), true);
    frame(&mut ctx, &mut out, 4, "idle_b_on_top", None, true);
    frame(&mut ctx, &mut out, 5, "focus_a_again", Some(0), true);
    frame(&mut ctx, &mut out, 6, "idle_a_again", None, true);
    out
}

/// The `windows_collapse_api` scenario: `SetNextWindowCollapsed` collapses and expands a window without
/// touching its title bar arrow. A collapsed window draws only its bar and skips the items submitted
/// into it, which is what the button is there for.
pub fn windows_collapse_api_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_collapse_api.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("windows collapse fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_collapse_api\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 n: usize,
                 tag: &str,
                 collapsed: Option<bool>,
                 record: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if let Some(collapsed) = collapsed {
            ctx.set_next_window_collapsed(collapsed);
        }
        // The reference window is collapsible (NoCollapse is not set) and has no close cross, so
        // the arrow is drawn and the open pointer is None.
        ctx.begin_window_titled_with_icons(
            "C",
            "C",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            None,
            true,
        );
        ctx.button("B");
        ctx.end_window();
        let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
        ctx.end_frame();
        if !record {
            return;
        }
        let lists = ctx.render_lists();
        out.push_str(&format!(
            "frame {n} {tag} hovered {hovered} lists {}\n",
            lists.len()
        ));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("windows_collapse_api", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    };

    for _ in 0..6 {
        frame(&mut ctx, &mut out, 0, "", None, false);
    }
    frame(&mut ctx, &mut out, 0, "expanded", None, true);
    frame(&mut ctx, &mut out, 1, "collapse_api", Some(true), true);
    frame(&mut ctx, &mut out, 2, "collapsed", None, true);
    frame(&mut ctx, &mut out, 3, "expand_api", Some(false), true);
    frame(&mut ctx, &mut out, 4, "expanded_again", None, true);
    out
}

/// The `windows_set_pos` scenario: `SetWindowPos` by name moves a live window immediately, truncating
/// the coordinates, and the position stays on the following frames.
pub fn windows_set_pos_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_set_pos.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("windows set pos fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_set_pos\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 n: usize,
                 tag: &str,
                 set_pos: Option<Vec2>,
                 record: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if let Some(pos) = set_pos {
            ctx.set_window_pos("P", pos);
        }
        ctx.begin_window_titled("P", "P", None, None);
        ctx.button("B");
        ctx.end_window();
        let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
        ctx.end_frame();
        if !record {
            return;
        }
        let lists = ctx.render_lists();
        out.push_str(&format!(
            "frame {n} {tag} hovered {hovered} lists {}\n",
            lists.len()
        ));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("windows_set_pos", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    };

    // The first frames place the window explicitly so both sides start from the same remembered state.
    for _ in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_titled(
            "P",
            "P",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.button("B");
        ctx.end_window();
        ctx.end_frame();
    }

    for _ in 0..2 {
        frame(&mut ctx, &mut out, 0, "", None, false);
    }
    frame(&mut ctx, &mut out, 0, "idle", None, true);
    frame(
        &mut ctx,
        &mut out,
        1,
        "set_pos",
        Some(Vec2 { x: 120.4, y: 90.7 }),
        true,
    );
    frame(&mut ctx, &mut out, 2, "stays", None, true);
    frame(
        &mut ctx,
        &mut out,
        3,
        "set_pos_again",
        Some(Vec2 { x: 50.0, y: 40.0 }),
        true,
    );
    frame(&mut ctx, &mut out, 4, "stays_again", None, true);
    out
}

/// The `windows_set_size` scenario: `SetWindowSize` by name resizes a live window immediately,
/// truncating the axis, and the size stays on the following frames.
pub fn windows_set_size_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_set_size.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("windows set size fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_set_size\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 n: usize,
                 tag: &str,
                 set_size: Option<Vec2>,
                 record: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if let Some(size) = set_size {
            ctx.set_window_size("P", size);
        }
        ctx.begin_window_titled("P", "P", None, None);
        ctx.button("B");
        ctx.end_window();
        let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
        ctx.end_frame();
        if !record {
            return;
        }
        let lists = ctx.render_lists();
        out.push_str(&format!(
            "frame {n} {tag} hovered {hovered} lists {}\n",
            lists.len()
        ));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("windows_set_size", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    };

    for _ in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_titled(
            "P",
            "P",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.button("B");
        ctx.end_window();
        ctx.end_frame();
    }
    for _ in 0..2 {
        frame(&mut ctx, &mut out, 0, "", None, false);
    }
    frame(&mut ctx, &mut out, 0, "idle", None, true);
    frame(
        &mut ctx,
        &mut out,
        1,
        "set_size",
        Some(Vec2 { x: 200.9, y: 120.7 }),
        true,
    );
    frame(&mut ctx, &mut out, 2, "stays", None, true);
    frame(
        &mut ctx,
        &mut out,
        3,
        "set_size_again",
        Some(Vec2 { x: 300.0, y: 200.0 }),
        true,
    );
    frame(&mut ctx, &mut out, 4, "stays_again", None, true);
    out
}

/// The `separator` scenario: `Separator` between three labels. The line spans the window's work width,
/// is as thick as `Style::SeparatorSize` and is laid out as an item of that thickness.
pub fn separator_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/separator.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("separator fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario separator\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let window_pos = ctx.window().pos;
        ctx.text("A");
        ctx.separator();
        let min = ctx.item_rect_min();
        let max = ctx.item_rect_max();
        out.push_str(&format!(
            "frame {frame} sep0 item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y)
        ));
        ctx.text("B");
        ctx.separator();
        let min = ctx.item_rect_min();
        let max = ctx.item_rect_max();
        out.push_str(&format!(
            "frame {frame} sep1 item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y)
        ));
        ctx.text("C");
        let end = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "frame {frame} after cursor {:08x} {:08x}\n",
            bits(end.x - window_pos.x),
            bits(end.y - window_pos.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("separator", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `separator_text` scenario: `SeparatorText` between two labels. The item is as wide as the
/// window's work width and as tall as the label plus `SeparatorTextPadding`, with a line on each side
/// of the label.
pub fn separator_text_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/separator_text.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("separator text fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario separator_text\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let window_pos = ctx.window().pos;
        ctx.text("A");
        ctx.separator_text("S");
        let min = ctx.item_rect_min();
        let max = ctx.item_rect_max();
        out.push_str(&format!(
            "frame {frame} sep item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y)
        ));
        ctx.text("B");
        let end = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "frame {frame} after cursor {:08x} {:08x}\n",
            bits(end.x - window_pos.x),
            bits(end.y - window_pos.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("separator_text", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `menu_bar_separator` scenario: a `Separator` inside a menu bar takes the vertical form, a line
/// as tall as the line the bar already laid out, one pixel wide, which only advances the horizontal
/// layout.
pub fn menu_bar_separator_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/menu_bar_separator.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("menu bar separator fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario menu_bar_separator\n");

    for frame in 0..5 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE
                | WindowFlags::NO_SCROLLBAR
                | WindowFlags::NO_RESIZE
                | WindowFlags::MENU_BAR,
        );
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let window_pos = ctx.window().pos;
        ctx.begin_menu_bar();
        ctx.menu_item("File");
        ctx.separator();
        let (min, max, cursor) = (
            ctx.item_rect_min(),
            ctx.item_rect_max(),
            ctx.cursor_screen_pos(),
        );
        out.push_str(&format!(
            "frame {frame} sep item {:08x} {:08x} {:08x} {:08x} cursor {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y),
            bits(cursor.x - window_pos.x),
            bits(cursor.y - window_pos.y)
        ));
        ctx.menu_item("Edit");
        ctx.end_menu_bar();
        ctx.button("x");
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("menu_bar_separator", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `disabled` scenario: `BeginDisabled`/`EndDisabled`. Everything inside is drawn with
/// `Style::Alpha` scaled by `Style::DisabledAlpha` and does not hover nor press; the button after
/// `EndDisabled` is back to normal.
pub fn disabled_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/disabled.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("disabled fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario disabled\n");

    let steps = [
        (0.0f32, 0.0f32, false),
        (70.0, 130.0, true),
        (70.0, 130.0, false),
        (70.0, 150.0, false),
    ];
    for (frame, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.text("A");
        let b = ctx.button("B");
        ctx.begin_disabled();
        ctx.text("C");
        let d = ctx.button("D");
        ctx.end_disabled();
        let e = ctx.button("E");
        out.push_str(&format!(
            "frame {frame} pressed b {} d {} e {}\n",
            u8::from(b),
            u8::from(d),
            u8::from(e)
        ));
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("disabled", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `bullet` scenario: `Bullet` between two labels. The disc is `FontSize * 0.2` around a point
/// inside an item as wide as the font, and the label after it stays on the same line, indented.
pub fn bullet_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/bullet.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("bullet fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario bullet\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        ctx.text("A");
        ctx.bullet();
        let (min, max, cursor) = (
            ctx.item_rect_min(),
            ctx.item_rect_max(),
            ctx.cursor_screen_pos(),
        );
        out.push_str(&format!(
            "frame {frame} bullet item {:08x} {:08x} {:08x} {:08x} cursor {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y),
            bits(cursor.x - window_pos.x),
            bits(cursor.y - window_pos.y)
        ));
        ctx.text("B");
        let end = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "frame {frame} after cursor {:08x} {:08x}\n",
            bits(end.x - window_pos.x),
            bits(end.y - window_pos.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("bullet", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `progress_bar` scenario: the bar's frame, its filled part, the percentage overlay placed after
/// the fill and clipped to the bar, the width the reference's default `size_arg` fills, and the
/// indeterminate slice.
pub fn progress_bar_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/progress_bar.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("progress bar fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario progress_bar\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        // The fractions keep every filled edge on a whole pixel; a fractional one makes the reference
        // take AddRectFilled's anti-aliased path, which the port does not model yet.
        let bars = [
            ("quarter", 0.25f32, Some(Vec2 { x: 200.0, y: 19.0 }), None),
            (
                "three_quarters",
                0.75,
                Some(Vec2 { x: 200.0, y: 19.0 }),
                None,
            ),
            (
                "custom_overlay",
                0.5,
                Some(Vec2 { x: 200.0, y: 19.0 }),
                Some("half##bar"),
            ),
            ("default_width", 0.5, None, None),
        ];
        for (name, fraction, size, overlay) in bars {
            ctx.progress_bar(fraction, size, overlay);
            let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} {name} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x - window_pos.x),
                bits(min.y - window_pos.y),
                bits(max.x - window_pos.x),
                bits(max.y - window_pos.y)
            ));
        }
        ctx.end_window();
        if frame == 1 {
            let body = dump("progress_bar", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `text_colors` scenario: `Text` keeps the `ImGuiCol_Text` colour, `TextColored` pushes an
/// explicit one and `TextDisabled` uses `ImGuiCol_TextDisabled`.
pub fn text_colors_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/text_colors.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("text colors fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario text_colors\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.text("A");
        ctx.text_colored("B", [1.0, 0.0, 0.0, 1.0]);
        ctx.text_disabled("C");
        ctx.text("D");
        ctx.end_window();
        if frame == 1 {
            let body = dump("text_colors", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `label_text` scenario: `LabelText` puts a value in an item as wide as `CalcItemWidth`, with its
/// label after `ItemInnerSpacing.x` on the same line and both `FramePadding` down.
pub fn label_text_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/label_text.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("label text fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario label_text\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        ctx.label_text("N", "42");
        let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
        out.push_str(&format!(
            "frame {frame} labelled item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y)
        ));
        ctx.label_text("", "7");
        let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
        out.push_str(&format!(
            "frame {frame} bare item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("label_text", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `bullet_text` scenario: `BulletText` is one item that holds the disc and the text, with the
/// text starting at `FontSize + FramePadding.x * 2` from the item's left edge.
pub fn bullet_text_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/bullet_text.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("bullet text fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario bullet_text\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        for (name, text) in [("first", "A"), ("second", "B")] {
            ctx.bullet_text(text);
            let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} {name} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x - window_pos.x),
                bits(min.y - window_pos.y),
                bits(max.x - window_pos.x),
                bits(max.y - window_pos.y)
            ));
        }
        ctx.end_window();
        if frame == 1 {
            let body = dump("bullet_text", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `separator_text_empty` scenario: `SeparatorText("")` has no label, so it draws a single line
/// across the item instead of the two that surround a label.
pub fn separator_text_empty_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/separator_text_empty.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("separator text empty fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario separator_text_empty\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            false,
        );
        let window_pos = ctx.window().pos;
        ctx.text("A");
        ctx.separator_text("");
        let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
        out.push_str(&format!(
            "frame {frame} sep item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y)
        ));
        ctx.text("B");
        let end = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "frame {frame} after cursor {:08x} {:08x}\n",
            bits(end.x - window_pos.x),
            bits(end.y - window_pos.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("separator_text_empty", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `spacing` scenario: `Spacing` is an empty item that closes the line and leaves one
/// `ItemSpacing.y` gap, so the label after it starts a further line down.
pub fn spacing_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/spacing.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("spacing fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario spacing\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        ctx.text("A");
        ctx.spacing();
        let after = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "frame {frame} after spacing {:08x} {:08x}\n",
            bits(after.x - window_pos.x),
            bits(after.y - window_pos.y)
        ));
        ctx.text("B");
        let end = ctx.cursor_screen_pos();
        out.push_str(&format!(
            "frame {frame} after cursor {:08x} {:08x}\n",
            bits(end.x - window_pos.x),
            bits(end.y - window_pos.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("spacing", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `new_line` scenario: `NewLine` ends the line. On an empty line it reserves one font height;
/// after items it keeps their height, so the cursor moves below them.
pub fn new_line_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/new_line.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("new line fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario new_line\n");

    let cursor_line = |ctx: &Context, window_pos: Vec2, label: &str, frame: usize| {
        let pos = ctx.cursor_screen_pos();
        format!(
            "frame {frame} {label} {:08x} {:08x}\n",
            bits(pos.x - window_pos.x),
            bits(pos.y - window_pos.y)
        )
    };

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        ctx.new_line();
        out.push_str(&cursor_line(&ctx, window_pos, "on empty", frame));
        ctx.text("A");
        out.push_str(&cursor_line(&ctx, window_pos, "after a", frame));
        ctx.new_line();
        out.push_str(&cursor_line(&ctx, window_pos, "after newline", frame));
        ctx.text("B");
        out.push_str(&cursor_line(&ctx, window_pos, "after cursor", frame));
        ctx.end_window();
        if frame == 1 {
            let body = dump("new_line", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `indent` scenario: `Indent` moves the layout right by `IndentSpacing` (21) and `Unindent`
/// brings it back, so each label starts at a different x.
pub fn indent_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/indent.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("indent fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario indent\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.text("A");
        ctx.indent(None);
        ctx.text("B");
        ctx.unindent(None);
        ctx.text("C");
        ctx.end_window();
        if frame == 1 {
            let body = dump("indent", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `invisible_button` scenario: the widget draws nothing, it only takes an item of the given
/// size; the return value is the proof, and the draw list holds nothing but the window.
pub fn invisible_button_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/invisible_button.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("invisible button fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario invisible_button\n");

    let steps = [
        (0.0f32, 0.0f32, false),
        (70.0, 70.0, true),
        (70.0, 70.0, false),
        (0.0, 0.0, false),
    ];
    for (frame, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let pressed = ctx.invisible_button("hit", Vec2 { x: 50.0, y: 20.0 });
        ctx.text("A");
        ctx.end_window();
        out.push_str(&format!("frame {frame} pressed {}\n", u8::from(pressed)));
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("invisible_button", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `windows_set_collapsed` scenario: `SetWindowCollapsed` by name applies the state at the
/// window's next `Begin`, the remembered one, so the bar-only frame comes without touching the arrow.
pub fn windows_set_collapsed_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_set_collapsed.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("windows set collapsed fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_set_collapsed\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 n: usize,
                 tag: &str,
                 collapsed: Option<bool>,
                 record: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if let Some(collapsed) = collapsed {
            ctx.set_window_collapsed("C", collapsed);
        }
        ctx.begin_window_titled_with_icons("C", "C", None, None, None, true);
        ctx.button("B");
        ctx.end_window();
        let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
        ctx.end_frame();
        if !record {
            return;
        }
        let lists = ctx.render_lists();
        out.push_str(&format!(
            "frame {n} {tag} hovered {hovered} lists {}\n",
            lists.len()
        ));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("windows_set_collapsed", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    };

    for _ in 0..6 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_titled_with_icons(
            "C",
            "C",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            None,
            true,
        );
        ctx.button("B");
        ctx.end_window();
        ctx.end_frame();
    }
    frame(&mut ctx, &mut out, 0, "expanded", None, true);
    frame(&mut ctx, &mut out, 1, "collapse_api", Some(true), true);
    frame(&mut ctx, &mut out, 2, "collapsed", None, true);
    frame(&mut ctx, &mut out, 3, "expand_api", Some(false), true);
    frame(&mut ctx, &mut out, 4, "expanded_again", None, true);
    out
}

/// The `windows_set_focus` scenario: `SetWindowFocus` by name raises the window and gives it the
/// focus at once, so the draw order swaps on the same frame.
pub fn windows_set_focus_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/windows_set_focus.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("windows set focus fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_set_focus\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 n: usize,
                 tag: &str,
                 focus: Option<usize>,
                 record: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if focus == Some(0) {
            ctx.set_window_focus("A");
        } else if focus == Some(1) {
            ctx.set_window_focus("B");
        }
        ctx.begin_window_titled(
            "A",
            "A",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.end_window();
        ctx.begin_window_titled(
            "B",
            "B",
            Some(Vec2 { x: 110.0, y: 100.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.end_window();
        let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
        ctx.end_frame();
        if !record {
            return;
        }
        let lists = ctx.render_lists();
        out.push_str(&format!(
            "frame {n} {tag} hovered {hovered} lists {}\n",
            lists.len()
        ));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("windows_set_focus", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    };

    for _ in 0..6 {
        frame(&mut ctx, &mut out, 0, "", None, false);
    }
    frame(&mut ctx, &mut out, 0, "idle", None, true);
    frame(&mut ctx, &mut out, 1, "focus_a", Some(0), true);
    frame(&mut ctx, &mut out, 2, "idle_a_on_top", None, true);
    frame(&mut ctx, &mut out, 3, "focus_b", Some(1), true);
    frame(&mut ctx, &mut out, 4, "idle_b_on_top", None, true);
    out
}

/// The `cursor_pos` scenario: `GetCursorPos` reports the cursor in window coordinates and
/// `SetCursorPos` places it there, so a text after it starts at the given point.
pub fn cursor_pos_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/cursor_pos.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("cursor pos fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario cursor_pos\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut p = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} start {:08x} {:08x}\n",
            bits(p.x),
            bits(p.y)
        ));
        ctx.text("A");
        p = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after a {:08x} {:08x}\n",
            bits(p.x),
            bits(p.y)
        ));
        ctx.set_cursor_pos(Vec2 { x: 10.0, y: 5.0 });
        p = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} set {:08x} {:08x}\n",
            bits(p.x),
            bits(p.y)
        ));
        ctx.text("B");
        p = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after b {:08x} {:08x}\n",
            bits(p.x),
            bits(p.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("cursor_pos", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `window_bg_alpha` scenario: `SetNextWindowBgAlpha` paints the next window background with
/// that alpha instead of the full one.
pub fn window_bg_alpha_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_bg_alpha.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("window bg alpha fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_bg_alpha\n");

    for (frame, tag) in ["opaque", "half"].iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if frame == 1 {
            ctx.set_next_window_bg_alpha(0.5);
        }
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.text("A");
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} {tag} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("window_bg_alpha", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// The `item_heights` scenario: `GetTextLineHeight`, `GetTextLineHeightWithSpacing`,
/// `GetFrameHeight` and `GetFrameHeightWithSpacing`, printed as raw float bits.
pub fn item_heights_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/item_heights.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("item heights fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario item_heights\n");

    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        true,
    );
    out.push_str(&format!("text line {:08x}\n", bits(ctx.text_line_height())));
    out.push_str(&format!(
        "text line with spacing {:08x}\n",
        bits(ctx.text_line_height_with_spacing())
    ));
    out.push_str(&format!("frame {:08x}\n", bits(ctx.get_frame_height())));
    out.push_str(&format!(
        "frame with spacing {:08x}\n",
        bits(ctx.frame_height_with_spacing())
    ));
    ctx.text("A");
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `cursor_pos_xy` scenario: `SetCursorPosX` and `SetCursorPosY` move one axis of the cursor at a
/// time, leaving the other where it was.
pub fn cursor_pos_xy_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/cursor_pos_xy.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("cursor pos xy fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario cursor_pos_xy\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut p = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} start {:08x} {:08x}\n",
            bits(p.x),
            bits(p.y)
        ));
        ctx.set_cursor_pos_x(10.0);
        p = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after x {:08x} {:08x}\n",
            bits(p.x),
            bits(p.y)
        ));
        // The reference asserts when a manual cursor position is not followed by an item, and the
        // item is what ends the line and puts the cursor back at its start.
        ctx.dummy(Vec2 { x: 10.0, y: 10.0 });
        ctx.set_cursor_pos_y(30.0);
        p = ctx.cursor_pos();
        out.push_str(&format!(
            "frame {frame} after y {:08x} {:08x}\n",
            bits(p.x),
            bits(p.y)
        ));
        ctx.text("A");
        ctx.end_window();
        if frame == 1 {
            let body = dump("cursor_pos_xy", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `item_width` scenario: `PushItemWidth` fixes the width the items take and `PopItemWidth`
/// returns to the window default, which `LabelText` shows in its value box.
pub fn item_width_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/item_width.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("item width fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario item_width\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        let report = |ctx: &Context, out: &mut String, tag: &str| {
            let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} {tag} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x - window_pos.x),
                bits(min.y - window_pos.y),
                bits(max.x - window_pos.x),
                bits(max.y - window_pos.y)
            ));
        };
        ctx.label_text("N", "42");
        report(&ctx, &mut out, "default");
        ctx.push_item_width(100.0);
        ctx.label_text("N", "42");
        report(&ctx, &mut out, "pushed");
        ctx.push_item_width(0.0);
        ctx.label_text("N", "42");
        report(&ctx, &mut out, "zero");
        ctx.pop_item_width();
        ctx.pop_item_width();
        ctx.label_text("N", "42");
        report(&ctx, &mut out, "popped");
        // A negative width is that much less than the content available from the cursor.
        ctx.push_item_width(-20.0);
        ctx.label_text("N", "42");
        report(&ctx, &mut out, "negative");
        ctx.pop_item_width();
        ctx.end_window();
        if frame == 1 {
            let body = dump("item_width", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `content_avail` scenario: `GetContentRegionAvail` is the content region from the cursor to
/// its far corner, so it shrinks as the cursor advances and when the line start moves right.
pub fn content_avail_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/content_avail.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("content avail fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario content_avail\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut a = ctx.content_avail();
        out.push_str(&format!(
            "frame {frame} start {:08x} {:08x}\n",
            bits(a.x),
            bits(a.y)
        ));
        ctx.text("A");
        a = ctx.content_avail();
        out.push_str(&format!(
            "frame {frame} after text {:08x} {:08x}\n",
            bits(a.x),
            bits(a.y)
        ));
        ctx.indent(Some(50.0));
        a = ctx.content_avail();
        out.push_str(&format!(
            "frame {frame} after indent {:08x} {:08x}\n",
            bits(a.x),
            bits(a.y)
        ));
        ctx.unindent(Some(50.0));
        ctx.end_window();
        if frame == 1 {
            let body = dump("content_avail", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `style_color` scenario: `PushStyleColor` overrides one entry of the style colours until
/// `PopStyleColor`, so only the button in the middle is drawn with the pushed colour.
pub fn style_color_dump() -> String {
    use oxidized_imgui::style::Col;
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/style_color.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("style color fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario style_color\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.button("A");
        ctx.push_style_color(Col::Button, 0xFF00_00FF);
        ctx.button("B");
        ctx.pop_style_color();
        ctx.button("C");
        ctx.end_window();
        if frame == 1 {
            let body = dump("style_color", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `style_var` scenario: `PushStyleVar(FramePadding, (4, 8))` makes the framed widgets inside the
/// scope taller, and `PopStyleVar` brings them back.
pub fn style_var_dump() -> String {
    use oxidized_imgui::context::StyleVar;
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/style_var.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("style var fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario style_var\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        let report = |ctx: &Context, out: &mut String, tag: &str| {
            let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} {tag} item {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x - window_pos.x),
                bits(min.y - window_pos.y),
                bits(max.x - window_pos.x),
                bits(max.y - window_pos.y)
            ));
        };
        ctx.button("A");
        report(&ctx, &mut out, "default");
        ctx.push_style_var(StyleVar::FramePadding, Vec2 { x: 4.0, y: 8.0 });
        ctx.button("B");
        report(&ctx, &mut out, "pushed");
        ctx.pop_style_var();
        ctx.button("C");
        report(&ctx, &mut out, "popped");
        ctx.end_window();
        if frame == 1 {
            let body = dump("style_var", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `style_var_alpha` scenario: `PushStyleVar(ScalarStyleVar::Alpha, 0.5)` halves the alpha of
/// every colour drawn inside the scope, and the pop restores it.
pub fn style_var_alpha_dump() -> String {
    use oxidized_imgui::context::ScalarStyleVar;
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/style_var_alpha.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("style var alpha fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario style_var_alpha\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.text("A");
        ctx.push_style_var_f32(ScalarStyleVar::Alpha, 0.5);
        ctx.text("A");
        ctx.pop_style_var_f32();
        ctx.text("A");
        ctx.end_window();
        if frame == 1 {
            let body = dump("style_var_alpha", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `calc_text_size` scenario: `CalcTextSize` reports the size a string takes with the current
/// font, printed as raw float bits.
pub fn calc_text_size_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/calc_text_size.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("calc text size fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario calc_text_size\n");

    ctx.io_mut().delta_time = 0.1;
    ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
    ctx.io_mut().mouse_down[0] = false;
    ctx.begin_frame();
    ctx.set_next_window_flags(
        WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
    );
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 60.0, y: 60.0 }),
        Some(Vec2 { x: 300.0, y: 200.0 }),
        true,
    );
    for (name, text) in [("one", "A"), ("three", "ABC"), ("spaced", "A C")] {
        let size = ctx.calc_text_size(text);
        out.push_str(&format!(
            "{name} {:08x} {:08x}\n",
            bits(size.x),
            bits(size.y)
        ));
    }
    ctx.end_window();
    ctx.end_frame();
    out
}

/// The `set_next_item_open` scenario: `SetNextItemOpen(true)` forces the next collapsing header
/// open, and the header keeps that state afterwards.
pub fn set_next_item_open_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/set_next_item_open.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("set next item open fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario set_next_item_open\n");

    for frame in 0..7 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if frame == 1 {
            ctx.set_next_item_open(true);
        }
        let open = ctx.collapsing_header("T");
        if open {
            ctx.text("A");
        }
        out.push_str(&format!("frame {frame} open {}\n", open as u8));
        ctx.end_window();
        if frame == 6 {
            let body = dump("set_next_item_open", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `close_current_popup` scenario: `CloseCurrentPopup` inside the popup closes it, and the frame
/// that asked for it still draws the popup.
pub fn close_current_popup_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/close_current_popup.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("close current popup fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario close_current_popup\n");

    for frame in 0..4 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if frame == 0 {
            ctx.open_popup("P");
        }
        let mut open = false;
        if ctx.begin_popup("P", None) {
            open = true;
            ctx.text("A");
            if frame == 2 {
                ctx.close_current_popup();
            }
            ctx.end_popup();
        }
        out.push_str(&format!("frame {frame} open {}\n", open as u8));
        ctx.end_window();
        if frame == 3 {
            let body = dump("close_current_popup", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `small_button` scenario: `SmallButton` keeps the horizontal frame padding and drops the
/// vertical one, so it is as tall as the text line and as wide as a normal button.
pub fn small_button_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/small_button.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("small button fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario small_button\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        let report = |ctx: &Context, out: &mut String, tag: &str| {
            let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} {tag} {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x - window_pos.x),
                bits(min.y - window_pos.y),
                bits(max.x - window_pos.x),
                bits(max.y - window_pos.y)
            ));
        };
        ctx.button("A");
        report(&ctx, &mut out, "button");
        ctx.small_button("A");
        report(&ctx, &mut out, "small");
        ctx.end_window();
        if frame == 1 {
            let body = dump("small_button", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `same_line_offset` scenario: `SameLine(offset, spacing)` places the next item at an absolute
/// offset from the window edge, and `SameLine(0, spacing)` places it after the previous item.
pub fn same_line_offset_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/same_line_offset.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("same line offset fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario same_line_offset\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        ctx.text("A");
        ctx.same_line_with(50.0, -1.0);
        ctx.text("A");
        ctx.same_line_with(0.0, 10.0);
        ctx.text("A");
        ctx.same_line_with(0.0, -1.0);
        ctx.text("A");
        let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
        out.push_str(&format!(
            "frame {frame} last item {:08x} {:08x} {:08x} {:08x}\n",
            bits(min.x - window_pos.x),
            bits(min.y - window_pos.y),
            bits(max.x - window_pos.x),
            bits(max.y - window_pos.y)
        ));
        ctx.end_window();
        if frame == 1 {
            let body = dump("same_line_offset", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `user_guide` scenario: `ShowUserGuide`'s own lines and bullets, drawn into a plain window, with
/// every printable ASCII glyph baked because the guide's text is all ASCII.
pub fn user_guide_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/user_guide.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("user guide fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    // The bullets are filled circles, which the crate draws as anti-aliased strokes sampling the atlas
    // line table the fixture carries.
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario user_guide\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 420.0, y: 560.0 }),
            true,
        );
        ctx.show_user_guide();
        ctx.end_window();
        if frame == 1 {
            let body = dump("user_guide", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `tables_column_width` scenario: `TableSetColumnWidth` called from the body on the frame before
/// the layout locks. The first column is asked for 120 where it declared 60, and the fixed path gives it
/// that width while the columns after it are merely offset.
pub fn tables_column_width_dump() -> String {
    use oxidized_imgui::tables::{column_flags, table_flags};
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_column_width.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("column width fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_column_width\n");

    for frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 320.0, y: 160.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        ctx.begin_table(
            "T",
            3,
            table_flags::RESIZABLE | table_flags::BORDERS_INNER_V,
            Vec2 { x: 0.0, y: 0.0 },
        );
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_column("C", column_flags::WIDTH_FIXED, 100.0);
        if frame == 1 {
            ctx.table_set_column_width(0, 120.0);
        }
        ctx.table_headers_row();
        ctx.table_next_row();
        ctx.table_next_column();
        ctx.text("A");
        ctx.table_next_column();
        ctx.text("B");
        ctx.table_next_column();
        ctx.text("C");
        ctx.end_table();
        let after = ctx.get_cursor_screen_pos();
        out.push_str(&format!(
            "frame {frame} after {:08x} {:08x}\n",
            (after.x - window_pos.x).to_bits(),
            (after.y - window_pos.y).to_bits()
        ));
        ctx.end_window();
        if frame == 2 {
            let body = dump("tables_column_width", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `table_angled_headers` scenario: `TableAngledHeadersRow` with every column asking for an angled
/// header, so the row draws one leaning shape and one turned label per column.
///
/// **Not registered yet**: its fixture is in place (`table_angled_headers.glyphs.txt`), the header band is
/// now drawn (`AddRectFilled(BgClipRect.Min, (BgClipRect.Max.x, RowPosY2))` in the header colour at 25 %)
/// and the dump lines up down to the band's **top**: the reference's spans y 68..111 and the crate's
/// y 68..109, so the band is two pixels SHORTER while starting at the same place. The row's height is what
/// differs, not its position. The ellipsis path is in (`RenderTextEllipsis`) but in this scenario the
/// labels fit, so it does not change the dump.
pub fn table_angled_headers_dump() -> String {
    use oxidized_imgui::tables::{column_flags, table_flags};
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/table_angled_headers.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("angled headers fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    // The second pass draws an anti-aliased border line, which samples the atlas' line-texture table.
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario table_angled_headers\n");

    for frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 320.0, y: 160.0 }),
            true,
        );
        ctx.begin_table(
            "T",
            3,
            table_flags::BORDERS_INNER_V
                | table_flags::BORDERS_OUTER_H
                | table_flags::BORDERS_OUTER_V,
            Vec2 { x: 0.0, y: 0.0 },
        );
        let angled = column_flags::ANGLED_HEADER | column_flags::WIDTH_FIXED;
        ctx.table_setup_column("Alpha", angled, 90.0);
        ctx.table_setup_column("Beta", angled, 90.0);
        ctx.table_setup_column("C", angled, 90.0);
        ctx.table_angled_headers_row();
        ctx.table_next_row();
        ctx.table_next_column();
        ctx.text("A");
        ctx.table_next_column();
        ctx.text("B");
        ctx.table_next_column();
        ctx.text("C");
        ctx.end_table();
        ctx.end_window();
        if frame == 2 {
            let body = dump("table_angled_headers", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `text_link` scenario: `TextLink` at rest, hovered and held. It draws no frame, so the dump shows
/// the text in the link colour and the line under it, which brightens with the mouse.
pub fn text_link_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/text_link.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("text link fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario text_link\n");

    // The link sits at the window's content origin, (68,68) on screen; the three frames put the mouse
    // away, over it, and over it with the button held.
    let steps: [(f32, f32, bool); 3] = [(0.0, 0.0, false), (75.0, 75.0, false), (75.0, 75.0, true)];
    for (frame, (x, y, down)) in steps.into_iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x, y });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        out.push_str(&format!("frame {frame}\n"));
        let pressed = ctx.text_link("Link");
        let (min, max) = (ctx.get_item_rect_min(), ctx.get_item_rect_max());
        out.push_str(&format!(
            "  link pressed {} rect {:08x} {:08x} {:08x} {:08x} cursor {}\n",
            usize::from(pressed),
            (min.x - window_pos.x).to_bits(),
            (min.y - window_pos.y).to_bits(),
            (max.x - window_pos.x).to_bits(),
            (max.y - window_pos.y).to_bits(),
            ctx.io().mouse_cursor as i32
        ));
        ctx.end_window();
        let body = dump("text_link", ctx.draw_list());
        for line in body.lines().skip(2) {
            out.push_str(&format!("{line}\n"));
        }
        ctx.end_frame();
    }
    out
}

/// The `debug_log_window` scenario: `ShowDebugLogWindow` with two lines in the log and the IO event
/// enabled. Its height is fixed at twelve text lines and its width follows the lines.
///
/// **Not registered yet**: the boxes, their colours and the window's size now match the reference's, and
/// what is left is the log child's border ring (32 vertices) and the window bar's track (12). The
/// traspaso carries the colour histogram that shows it.
pub fn debug_log_window_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, debug_log};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/debug_log_window.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("debug log fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario debug_log_window\n");

    ctx.set_debug_log_flags(debug_log::EVENT_IO);
    ctx.debug_log_line(debug_log::EVENT_IO, "first line\n");
    ctx.debug_log_line(debug_log::EVENT_IO, "second line\n");

    for frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.debug_log_window(None);
        let (size, flags) = ctx
            .last_window()
            .map(|window| (window.size, ctx.debug_log_flags()))
            .unwrap_or_default();
        out.push_str(&format!(
            "frame {frame} size {:08x} {:08x} flags {:08x}\n",
            size.x.to_bits(),
            size.y.to_bits(),
            flags
        ));
        ctx.end_frame();
        if frame == 2 {
            // Every list, because the log's child is its own window and the reference keeps one list per
            // window.
            for (index, (name, list)) in ctx.render_lists().iter().enumerate() {
                out.push_str(&format!("list {index} {name}\n"));
                let body = dump("debug_log_window", list);
                for line in body.lines().skip(2) {
                    out.push_str(&format!("{line}\n"));
                }
            }
        }
    }
    out
}

/// The `child_scroll_flags` scenario: `BeginChild` with and without `AlwaysVerticalScrollbar`. Without
/// the flag a region only grows a bar when its content does not fit; with it the bar is always there.
pub fn child_scroll_flags_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/child_scroll_flags.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("child scroll fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario child_scroll_flags\n");

    for (tag, always) in [("fits", false), ("forced", true)] {
        for frame in 0..2 {
            ctx.io_mut().delta_time = 0.1;
            ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
            ctx.io_mut().mouse_down[0] = false;
            ctx.begin_frame();
            ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
            ctx.begin_window_ex(
                "W",
                Some(Vec2 { x: 60.0, y: 60.0 }),
                Some(Vec2 { x: 300.0, y: 200.0 }),
                true,
            );
            out.push_str(&format!("frame {frame} {tag}\n"));
            ctx.push_id(tag);
            let flags = if always {
                WindowFlags::ALWAYS_VERTICAL_SCROLLBAR
            } else {
                WindowFlags::NONE
            };
            ctx.begin_child_ex("##region", Vec2 { x: 120.0, y: 60.0 }, true, flags);
            ctx.text("short");
            ctx.end_child();
            ctx.pop_id();
            out.push_str(&format!("{tag} child drawn 1\n"));
            if frame == 1 {
                let body = dump("child_scroll_flags", ctx.draw_list());
                for line in body.lines().skip(2) {
                    out.push_str(&format!("{line}\n"));
                }
            }
            ctx.end_window();
            ctx.end_frame();
        }
    }
    out
}

/// The `item_picker` scenario: `DebugStartItemPicker` and the tooltip it draws while it follows the
/// mouse. **Not registered yet**: the crate's tooltip is measured on its first frame while the
/// reference's already draws, so the two dumps do not line up; the traspaso carries the diagnosis. It runs at the start of the frame and reads the item the mouse was over when the last one
/// ended, so the first frame reports zero and the second the button's id.
///
/// The click that records the id and stops the picker is not part of this dump: the reference aborts on
/// it (it expects a debugger hook there), so `tests/item_picker.rs` pins that half instead.
pub fn item_picker_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/item_picker.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("item picker fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario item_picker\n");

    ctx.debug_start_item_picker();
    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 75.0, y: 75.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.button("Pick me");
        // The tooltip is its own window, drawn and closed inside `begin_frame`.
        let hovered = ctx.hovered_id().unwrap_or(0);
        let tooltip = ctx
            .last_window()
            .map(|window| window.name == "##Tooltip_00")
            .unwrap_or(false);
        out.push_str(&format!(
            "frame {frame} active {} break {:08x} hovered {:08x} tooltip {}\n",
            usize::from(ctx.debug_item_picker_active()),
            ctx.debug_item_picker_break_id(),
            hovered,
            usize::from(tooltip)
        ));
        if tooltip {
            let body = dump("item_picker", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}

/// The `about_window` scenario: `ShowAboutWindow` with its build information folded, which is how it
/// opens. The window sizes itself to its contents, so the dump carries the whole box: the version, the
/// six links with their lines, the separator, the credits, and the checkbox.
pub fn about_window_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/about_window.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("about window fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario about_window\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_pos(Vec2 { x: 60.0, y: 60.0 });
        ctx.about_window(None);
        let (size, content) = ctx
            .last_window()
            .map(|window| (window.size, window.content_extent))
            .unwrap_or_default();
        out.push_str(&format!(
            "frame {frame} size {:08x} {:08x}\n",
            size.x.to_bits(),
            size.y.to_bits()
        ));
        if frame == 1 {
            out.push_str(&format!(
                "frame {frame} content {:08x} {:08x}\n",
                content.x.to_bits(),
                content.y.to_bits()
            ));
        }
        if frame == 1 {
            // `about_window` closes its own window, and the crate keeps the list it closed so the
            // dump can still read it.
            let body = dump("about_window", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `arrow_button` scenario: `ArrowButton` is a square framed button with an arrow inside,
/// `GetFrameHeight()` on each side, and the arrow centred on the frame.
pub fn arrow_button_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/arrow_button.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("arrow button fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");
    let line_uvs = parse_line_uvs(&glyphs);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario arrow_button\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        for (tag, left) in [("left", true), ("right", false)] {
            let id_str = if left { "##left" } else { "##right" };
            ctx.arrow_button(id_str, left);
            let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} {tag} {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x - window_pos.x),
                bits(min.y - window_pos.y),
                bits(max.x - window_pos.x),
                bits(max.y - window_pos.y)
            ));
        }
        ctx.end_window();
        if frame == 1 {
            let body = dump("arrow_button", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `rect_filled_aa` scenario: a single `AddRectFilled` with fractional coordinates, which takes
/// the anti-aliased convex-polygon path. Command boundaries are covered by other scenarios.
pub fn rect_filled_aa_dump() -> String {
    use oxidized_imgui::draw_list::draw_flags;
    use oxidized_imgui::{Context, DrawList, Vec2};

    let mut list = DrawList::new();
    // The white-pixel UV the atlas pins, as every other golden records it.
    list.white_uv = Vec2 {
        x: f32::from_bits(0x3a80_0000),
        y: f32::from_bits(0x3b80_0000),
    };
    list.fringe_scale = 1.0;
    let _ = draw_flags::JOIN_MITER;
    list.add_rect_filled(
        Vec2 { x: 10.5, y: 20.5 },
        Vec2 { x: 30.5, y: 50.5 },
        0xFF00_00FF,
    );

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario rect_filled_aa\n");
    out.push_str(&format!(
        "white_uv {:08x} {:08x}\n",
        list.white_uv.x.to_bits(),
        list.white_uv.y.to_bits()
    ));
    out.push_str(&format!(
        "fringe_scale {:08x}\n",
        list.fringe_scale.to_bits()
    ));
    out.push_str(&format!("vtx_count {}\n", list.vtx_buffer.len()));
    for (i, v) in list.vtx_buffer.iter().enumerate() {
        out.push_str(&format!(
            "vtx {i} pos {:08x} {:08x} uv {:08x} {:08x} col {:08x}\n",
            v.pos.x.to_bits(),
            v.pos.y.to_bits(),
            v.uv.x.to_bits(),
            v.uv.y.to_bits(),
            v.col
        ));
    }
    out.push_str(&format!("idx_count {}\n", list.idx_buffer.len()));
    for (tri, indices) in list.idx_buffer.chunks_exact(3).enumerate() {
        out.push_str(&format!(
            "tri {tri} {} {} {}\n",
            indices[0], indices[1], indices[2]
        ));
    }
    let _ = Context::new();
    out
}

/// The `progress_bar_indeterminate` scenario: a negative fraction animates a strip 20 % of the bar
/// wide, with fixed fractions so the result does not depend on time.
pub fn progress_bar_indeterminate_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/progress_bar_indeterminate.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("progress bar indeterminate fixture");
    let font = Font::from_pinned(&glyphs).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);

    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario progress_bar_indeterminate\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let window_pos = ctx.window().pos;
        let report = |ctx: &Context, out: &mut String, tag: &str| {
            let (min, max) = (ctx.item_rect_min(), ctx.item_rect_max());
            out.push_str(&format!(
                "frame {frame} {tag} {:08x} {:08x} {:08x} {:08x}\n",
                bits(min.x - window_pos.x),
                bits(min.y - window_pos.y),
                bits(max.x - window_pos.x),
                bits(max.y - window_pos.y)
            ));
        };
        ctx.progress_bar(-1.25, Some(Vec2 { x: 200.0, y: 20.0 }), None);
        report(&ctx, &mut out, "quarter");
        ctx.progress_bar(-1.75, Some(Vec2 { x: 200.0, y: 20.0 }), None);
        report(&ctx, &mut out, "threequarters");
        ctx.end_window();
        if frame == 1 {
            let body = dump("progress_bar_indeterminate", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(&format!("{line}\n"));
            }
        }
        ctx.end_frame();
    }
    out
}

/// The `windows_move` scenario: dragging one window by its title bar and by its body, and the clamp
/// that keeps it reachable when it is dragged off the display.
///
/// Only positions are compared: a window's geometry is what `windows_order` already pins.
pub fn windows_move_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario windows_move\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 tag: &str,
                 mx: f32,
                 my: f32,
                 down: bool,
                 first: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        let pos = if first {
            Some(Vec2 { x: 60.0, y: 60.0 })
        } else {
            None
        };
        let size = if first {
            Some(Vec2 { x: 300.0, y: 200.0 })
        } else {
            None
        };
        ctx.begin_window_titled_movable("W", "W", pos, size);
        let window_pos = ctx.window().pos;
        ctx.end_window();
        if !tag.is_empty() {
            out.push_str(&format!(
                "state {tag} pos {:08x} {:08x}\n",
                window_pos.x.to_bits(),
                window_pos.y.to_bits()
            ));
        }
        ctx.end_frame();
    };

    for i in 0..6 {
        frame(&mut ctx, &mut out, "", 0.0, 0.0, false, i == 0);
    }

    // The title bar of W is y 60..79 at x 60..360.
    frame(&mut ctx, &mut out, "settled", 0.0, 0.0, false, false);
    frame(&mut ctx, &mut out, "press_title", 100.0, 65.0, true, false);
    frame(&mut ctx, &mut out, "drag_title_1", 140.0, 90.0, true, false);
    frame(
        &mut ctx,
        &mut out,
        "drag_title_2",
        200.0,
        120.0,
        true,
        false,
    );
    frame(
        &mut ctx,
        &mut out,
        "release_title",
        200.0,
        120.0,
        false,
        false,
    );
    // And from the body: with MoveFromTitleBarOnly off, the whole window moves.
    frame(&mut ctx, &mut out, "press_body", 250.0, 200.0, true, false);
    frame(&mut ctx, &mut out, "drag_body", 280.0, 220.0, true, false);
    frame(
        &mut ctx,
        &mut out,
        "release_body",
        280.0,
        220.0,
        false,
        false,
    );
    // Far up-left: clamped so a corner stays inside the padded work area.
    frame(
        &mut ctx,
        &mut out,
        "press_topleft",
        300.0,
        240.0,
        true,
        false,
    );
    frame(&mut ctx, &mut out, "drag_to_origin", 0.0, 0.0, true, false);
    frame(
        &mut ctx,
        &mut out,
        "drag_off_screen",
        -400.0,
        -400.0,
        true,
        false,
    );
    frame(
        &mut ctx,
        &mut out,
        "release_off_screen",
        -400.0,
        -400.0,
        false,
        false,
    );
    // And far down-right.
    frame(&mut ctx, &mut out, "press_again", 0.0, 0.0, true, false);
    frame(
        &mut ctx,
        &mut out,
        "drag_far_right",
        2000.0,
        2000.0,
        true,
        false,
    );
    frame(
        &mut ctx,
        &mut out,
        "release_far_right",
        2000.0,
        2000.0,
        false,
        false,
    );
    out
}

/// The `window_scroll` scenario: a window without a scrollbar whose content is taller than the
/// window, scrolled by API. The scroll, its maximum and the interior rectangle are printed beside
/// the draw list so a mismatch says which of them moved.
pub fn window_scroll_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_scroll\n");

    let frame = |ctx: &mut Context, out: &mut String, scroll_y: Option<f32>| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if let Some(y) = scroll_y {
            ctx.set_next_window_scroll(Vec2 { x: 0.0, y });
        }
        ctx.begin_window(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let start = ctx.cursor_screen_pos();
        ctx.dummy(Vec2 { x: 100.0, y: 300.0 });
        let after = ctx.cursor_screen_pos();
        ctx.draw_list_mut().add_rect_filled(
            Vec2 {
                x: start.x,
                y: after.y,
            },
            Vec2 {
                x: start.x + 50.0,
                y: after.y + 20.0,
            },
            0xFF00_00FF,
        );
        // Dumped before `end_window`, like the reference: the clip pop at End would open one more
        // command.
        let body_text = dump("window_scroll", ctx.draw_list());
        let window = ctx.window();
        let (inner_min, inner_max) = window.inner_rect;
        let scroll_text = format!(
            "frame scroll {:08x} max {:08x} content {:08x} {:08x} inner {:08x} {:08x} {:08x} {:08x} start {:08x} {:08x} after {:08x} {:08x}\n",
            window.scroll.y.to_bits(),
            window.scroll_max.y.to_bits(),
            window.content_extent.x.to_bits(),
            window.content_extent.y.to_bits(),
            inner_min.x.to_bits(),
            inner_min.y.to_bits(),
            inner_max.x.to_bits(),
            inner_max.y.to_bits(),
            start.x.to_bits(),
            start.y.to_bits(),
            after.x.to_bits(),
            after.y.to_bits(),
        );
        ctx.end_window();
        out.push_str(&scroll_text);
        for line in body_text.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    for _ in 0..6 {
        frame(&mut ctx, &mut out, None);
    }
    for _ in 0..2 {
        frame(&mut ctx, &mut out, Some(40.0));
    }
    for _ in 0..2 {
        frame(&mut ctx, &mut out, Some(10000.0));
    }
    out
}

/// The `window_scrollbar` scenario: a window whose content does not fit, so the vertical scrollbar
/// appears and takes its width out of the interior. Drawing only — the mouse stays away, so the
/// grab is neither hovered nor held and cannot be dragged yet.
pub fn window_scrollbar_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_scrollbar\n");

    let frame = |ctx: &mut Context, out: &mut String, scroll_y: Option<f32>| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        if let Some(y) = scroll_y {
            ctx.set_next_window_scroll(Vec2 { x: 0.0, y });
        }
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.dummy(Vec2 { x: 100.0, y: 300.0 });
        let window = ctx.window();
        let (inner_min, inner_max) = window.inner_rect;
        let border = 1.0;
        let bar_min = Vec2 {
            x: window.pos.x + window.size.x - border - if window.scrollbar_y { 14.0 } else { 0.0 },
            y: inner_min.y + border,
        };
        let bar_max = Vec2 {
            x: window.pos.x + window.size.x - border,
            y: inner_max.y - border,
        };
        let text = format!(
            "frame scrollbar {} scroll {:08x} max {:08x} inner {:08x} {:08x} {:08x} {:08x} bar {:08x} {:08x} {:08x} {:08x}\n",
            window.scrollbar_y as u8,
            window.scroll.y.to_bits(),
            window.scroll_max.y.to_bits(),
            inner_min.x.to_bits(),
            inner_min.y.to_bits(),
            inner_max.x.to_bits(),
            inner_max.y.to_bits(),
            bar_min.x.to_bits(),
            bar_min.y.to_bits(),
            bar_max.x.to_bits(),
            bar_max.y.to_bits(),
        );
        let body = dump("window_scrollbar", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    for _ in 0..3 {
        frame(&mut ctx, &mut out, None);
    }
    for _ in 0..2 {
        frame(&mut ctx, &mut out, Some(40.0));
    }
    out
}

/// The `window_scrollbar_drag` scenario: grabbing the scrollbar and clicking its track.
///
/// The grab sits at the top while the scroll is 0, so the press at y 230 lands below it and seeks
/// straight to the maximum, and the one at y 70 seeks back to the top.
pub fn window_scrollbar_drag_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_scrollbar_drag\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.dummy(Vec2 { x: 100.0, y: 300.0 });
        let window = ctx.window();
        let text = format!(
            "frame scroll {:08x} max {:08x}\n",
            window.scroll.y.to_bits(),
            window.scroll_max.y.to_bits(),
        );
        let body = dump("window_scrollbar_drag", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    for _ in 0..4 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }
    // The bar spans x 345..359; the grab is at the top of it (y 63..185).
    frame(&mut ctx, &mut out, 352.0, 100.0, false);
    frame(&mut ctx, &mut out, 352.0, 100.0, true);
    frame(&mut ctx, &mut out, 352.0, 120.0, true);
    frame(&mut ctx, &mut out, 352.0, 140.0, true);
    frame(&mut ctx, &mut out, 352.0, 140.0, false);
    frame(&mut ctx, &mut out, 0.0, 0.0, false);
    // A click far below the grab: absolute seek to that point.
    frame(&mut ctx, &mut out, 352.0, 230.0, true);
    frame(&mut ctx, &mut out, 352.0, 230.0, false);
    frame(&mut ctx, &mut out, 0.0, 0.0, false);
    // And a click above it, which seeks back towards the top.
    frame(&mut ctx, &mut out, 352.0, 70.0, true);
    frame(&mut ctx, &mut out, 352.0, 70.0, false);
    frame(&mut ctx, &mut out, 0.0, 0.0, false);
    out
}

/// The `window_wheel` scenario: the mouse wheel over a window scrolls it.
///
/// The step is five font sizes (65 pixels here), capped at two thirds of the interior, and it is
/// symmetric: a notch up undoes a notch down.
pub fn window_wheel_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_wheel\n");

    let frame = |ctx: &mut Context, out: &mut String, wheel_y: f32| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 200.0, y: 150.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_wheel = wheel_y;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.dummy(Vec2 { x: 100.0, y: 300.0 });
        let window = ctx.window();
        let text = format!(
            "frame wheel {:08x} scroll {:08x} max {:08x}\n",
            wheel_y.to_bits(),
            window.scroll.y.to_bits(),
            window.scroll_max.y.to_bits(),
        );
        let body = dump("window_wheel", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    // The mouse sits over the window body, away from the scrollbar.
    for _ in 0..4 {
        frame(&mut ctx, &mut out, 0.0);
    }
    frame(&mut ctx, &mut out, -1.0);
    frame(&mut ctx, &mut out, -1.0);
    frame(&mut ctx, &mut out, 0.0);
    frame(&mut ctx, &mut out, 1.0);
    frame(&mut ctx, &mut out, 1.0);
    frame(&mut ctx, &mut out, 0.5);
    frame(&mut ctx, &mut out, 0.0);
    out
}

/// The `window_autosize` scenario: a window that takes the size its content needs.
///
/// The size is the content of the previous frame plus the window padding (and the title bar when
/// there is one), which is why the first frame shows only the padding: the content is not known yet.
pub fn window_autosize_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_autosize\n");

    let frame = |ctx: &mut Context, out: &mut String| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE
                | WindowFlags::NO_RESIZE
                | WindowFlags::NO_SCROLLBAR
                | WindowFlags::ALWAYS_AUTO_RESIZE,
        );
        ctx.begin_window("A", Some(Vec2 { x: 60.0, y: 60.0 }), None);
        ctx.dummy(Vec2 { x: 100.0, y: 300.0 });
        let window = ctx.window();
        let (inner_min, inner_max) = window.inner_rect;
        let text = format!(
            "frame size {:08x} {:08x} sizefull {:08x} {:08x} inner {:08x} {:08x} {:08x} {:08x} content {:08x} {:08x}\n",
            window.size.x.to_bits(),
            window.size.y.to_bits(),
            window.size_full.x.to_bits(),
            window.size_full.y.to_bits(),
            inner_min.x.to_bits(),
            inner_min.y.to_bits(),
            inner_max.x.to_bits(),
            inner_max.y.to_bits(),
            window.content_extent.x.to_bits(),
            window.content_extent.y.to_bits(),
        );
        let body = dump("window_autosize", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    for _ in 0..6 {
        frame(&mut ctx, &mut out);
    }
    out
}

/// The `window_autosize_change` scenario: an auto-sized window whose content changes.
///
/// The size always follows the content of the previous frame, so both shrinking and growing show up
/// one frame later. That is `CalcWindowAutoFitSize(window, window->ContentSizeIdeal, ...)`: the ideal
/// content size is measured at the end of a frame and only used by the next one.
pub fn window_autosize_change_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_autosize_change\n");

    let frame = |ctx: &mut Context, out: &mut String, content_h: f32| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE
                | WindowFlags::NO_RESIZE
                | WindowFlags::NO_SCROLLBAR
                | WindowFlags::ALWAYS_AUTO_RESIZE,
        );
        ctx.begin_window("A", Some(Vec2 { x: 60.0, y: 60.0 }), None);
        let window = ctx.window();
        let (inner_min, inner_max) = window.inner_rect;
        let text = format!(
            "frame draw {:08x} size {:08x} {:08x} content {:08x} {:08x} inner {:08x} {:08x} {:08x} {:08x}\n",
            content_h.to_bits(),
            window.size.x.to_bits(),
            window.size.y.to_bits(),
            window.content_extent.x.to_bits(),
            window.content_extent.y.to_bits(),
            inner_min.x.to_bits(),
            inner_min.y.to_bits(),
            inner_max.x.to_bits(),
            inner_max.y.to_bits(),
        );
        let body = dump("window_autosize_change", ctx.draw_list());
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.dummy(Vec2 {
            x: 100.0,
            y: content_h,
        });
        ctx.end_window();
        ctx.end_frame();
    };

    frame(&mut ctx, &mut out, 300.0);
    frame(&mut ctx, &mut out, 300.0);
    // The content shrinks: the size follows one frame later.
    frame(&mut ctx, &mut out, 50.0);
    frame(&mut ctx, &mut out, 50.0);
    // And grows: same one-frame lag.
    frame(&mut ctx, &mut out, 200.0);
    frame(&mut ctx, &mut out, 200.0);
    out
}

/// The `window_wheel_lock` scenario: the window the wheel is locked to keeps scrolling even when the
/// mouse moves over another one, until it moves past the drag threshold.
///
/// A = (60,60)-(360,260) and B = (358,60)-(658,260) overlap by two pixels, so a four pixel move takes
/// the mouse from A alone to a point inside both, where B is on top and therefore hovered.
pub fn window_wheel_lock_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_wheel_lock\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, wheel_y: f32| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_wheel = wheel_y;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window(
            "A",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let scroll_a = ctx.window().scroll.y;
        ctx.dummy(Vec2 { x: 100.0, y: 300.0 });
        ctx.end_window();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window(
            "B",
            Some(Vec2 { x: 358.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let scroll_b = ctx.window().scroll.y;
        ctx.dummy(Vec2 { x: 100.0, y: 300.0 });
        ctx.end_window();
        let hovered = ctx.hovered_window_name().unwrap_or("-").to_string();
        let locked = ctx.wheeling_window_name().unwrap_or("-").to_string();
        out.push_str(&format!(
            "frame wheel {:08x} a {:08x} b {:08x} hovered {hovered} locked {locked}\n",
            wheel_y.to_bits(),
            scroll_a.to_bits(),
            scroll_b.to_bits(),
        ));
        ctx.end_frame();
    };

    // Settle with the mouse over A alone (x 355 is left of B's edge at 358).
    for _ in 0..4 {
        frame(&mut ctx, &mut out, 355.0, 150.0, 0.0);
    }
    // A notch over A.
    frame(&mut ctx, &mut out, 355.0, 150.0, -1.0);
    // A four pixel move puts the mouse inside both, where B is on top and hovered.
    frame(&mut ctx, &mut out, 359.0, 150.0, 0.0);
    // The lock keeps the wheel on A even though B is hovered now.
    frame(&mut ctx, &mut out, 359.0, 150.0, -1.0);
    frame(&mut ctx, &mut out, 359.0, 150.0, 0.0);
    // A big move takes the mouse to B alone: the lock is released and B scrolls.
    frame(&mut ctx, &mut out, 500.0, 150.0, 0.0);
    frame(&mut ctx, &mut out, 500.0, 150.0, -1.0);
    frame(&mut ctx, &mut out, 500.0, 150.0, 0.0);
    out
}

/// The `window_hscrollbar` scenario: a window whose content is wider than itself, so the horizontal
/// scrollbar appears, takes its height off the bottom of the interior, and can be dragged.
pub fn window_hscrollbar_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_hscrollbar\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 scroll_x: Option<f32>,
                 mx: f32,
                 my: f32,
                 down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        if let Some(x) = scroll_x {
            ctx.set_next_window_scroll(Vec2 { x, y: 0.0 });
        }
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE | WindowFlags::HORIZONTAL_SCROLLBAR,
        );
        ctx.begin_window(
            "H",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.dummy(Vec2 { x: 400.0, y: 100.0 });
        let window = ctx.window();
        let (inner_min, inner_max) = window.inner_rect;
        let border = 1.0;
        let bar_min = Vec2 {
            x: inner_min.x + border,
            y: window.pos.y + window.size.y - border - if window.scrollbar_x { 14.0 } else { 0.0 },
        };
        let bar_max = Vec2 {
            x: inner_max.x - border,
            y: window.pos.y + window.size.y - border,
        };
        let text = format!(
            "frame scroll {:08x} max {:08x} {:08x} inner {:08x} {:08x} {:08x} {:08x} bar {:08x} {:08x} {:08x} {:08x} sb {} {}\n",
            window.scroll.x.to_bits(),
            window.scroll_max.x.to_bits(),
            window.scroll_max.y.to_bits(),
            inner_min.x.to_bits(),
            inner_min.y.to_bits(),
            inner_max.x.to_bits(),
            inner_max.y.to_bits(),
            bar_min.x.to_bits(),
            bar_min.y.to_bits(),
            bar_max.x.to_bits(),
            bar_max.y.to_bits(),
            window.scrollbar_x as u8,
            window.scrollbar_y as u8,
        );
        let body = dump("window_hscrollbar", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    // No content size on the first frame, so the bar appears on the second.
    frame(&mut ctx, &mut out, None, 0.0, 0.0, false);
    frame(&mut ctx, &mut out, None, 0.0, 0.0, false);
    // Scrolled by API: the grab moves right.
    frame(&mut ctx, &mut out, Some(60.0), 0.0, 0.0, false);
    // Grab the bar and drag it, then release.
    frame(&mut ctx, &mut out, None, 100.0, 253.0, false);
    frame(&mut ctx, &mut out, None, 100.0, 253.0, true);
    frame(&mut ctx, &mut out, None, 140.0, 253.0, true);
    frame(&mut ctx, &mut out, None, 140.0, 253.0, false);
    frame(&mut ctx, &mut out, None, 0.0, 0.0, false);
    out
}

/// The `window_scrollbar_page` scenario: `ConfigScrollbarScrollByPage` makes a click on the bar's
/// track scroll a page instead of jumping to the clicked point, and Shift forces the absolute seek
/// back even with the option on.
///
/// The content is 1000 tall in a 200 tall window, so the grab is short (38 px out of 194) and a click
/// below it lands far from the bottom: a page is 200, the absolute seek something else entirely.
pub fn window_scrollbar_page_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_scrollbar_page\n");

    let frame = |ctx: &mut Context,
                 out: &mut String,
                 scroll_y: Option<f32>,
                 by_page: bool,
                 shift: bool,
                 my: f32,
                 down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 352.0, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.io_mut().config_scrollbar_scroll_by_page = by_page;
        ctx.begin_frame();
        // `begin_frame` rebuilds the keyboard state, so Shift has to be set after it.
        ctx.io_mut().key_shift = shift;
        if let Some(y) = scroll_y {
            ctx.set_next_window_scroll(Vec2 { x: 0.0, y });
        }
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window(
            "P",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.dummy(Vec2 {
            x: 100.0,
            y: 1000.0,
        });
        let window = ctx.window();
        let text = format!(
            "frame scroll {:08x} max {:08x}\n",
            window.scroll.y.to_bits(),
            window.scroll_max.y.to_bits(),
        );
        let body = dump("window_scrollbar_page", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    for _ in 0..4 {
        frame(&mut ctx, &mut out, None, false, false, 0.0, false);
    }
    // By page, click below the grab: one page down (200), not the absolute seek.
    frame(&mut ctx, &mut out, None, true, false, 200.0, false);
    frame(&mut ctx, &mut out, None, true, false, 200.0, true);
    frame(&mut ctx, &mut out, None, true, false, 200.0, false);
    frame(&mut ctx, &mut out, None, true, false, 200.0, false);
    // Again from the same place: another page (400).
    frame(&mut ctx, &mut out, None, true, false, 200.0, true);
    frame(&mut ctx, &mut out, None, true, false, 200.0, false);
    // Shift forces the absolute seek even with the option on.
    frame(&mut ctx, &mut out, None, true, true, 200.0, false);
    frame(&mut ctx, &mut out, None, true, true, 200.0, true);
    frame(&mut ctx, &mut out, None, true, true, 200.0, false);
    // Option off: the click seeks to where it landed.
    frame(&mut ctx, &mut out, Some(0.0), false, false, 200.0, false);
    frame(&mut ctx, &mut out, Some(0.0), false, false, 200.0, true);
    frame(&mut ctx, &mut out, Some(0.0), false, false, 200.0, false);
    out
}

/// The `window_min_size` scenario: `WindowMinSize` clamps a size asked for by API, while an
/// auto-sized window uses the 1 pixel hard minimum instead and can end up smaller than the style.
pub fn window_min_size_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_min_size\n");

    let frame =
        |ctx: &mut Context, out: &mut String, w: f32, h: f32, auto: bool, dump_frame: bool| {
            ctx.io_mut().delta_time = 0.1;
            ctx.io_mut().mouse_pos = Some(Vec2 { x: 0.0, y: 0.0 });
            ctx.io_mut().mouse_down[0] = false;
            ctx.begin_frame();
            if auto {
                // An auto-sized window ignores the requested size, because the size was set by API.
                ctx.set_next_window_flags(
                    WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE | WindowFlags::ALWAYS_AUTO_RESIZE,
                );
            }
            ctx.begin_window(
                "M",
                Some(Vec2 { x: 60.0, y: 60.0 }),
                Some(Vec2 { x: w, y: h }),
            );
            if auto {
                ctx.dummy(Vec2 { x: 1.0, y: 1.0 });
            }
            let window = ctx.window();
            if !dump_frame {
                ctx.end_window();
                ctx.end_frame();
                return;
            }
            let text = format!(
                "frame requested {:08x} {:08x} auto {} size {:08x} {:08x} min {:08x} {:08x}\n",
                w.to_bits(),
                h.to_bits(),
                auto as u8,
                window.size.x.to_bits(),
                window.size.y.to_bits(),
                ctx.style().window_min_size.x.to_bits(),
                ctx.style().window_min_size.y.to_bits(),
            );
            let body = dump("window_min_size", ctx.draw_list());
            ctx.end_window();
            out.push_str(&text);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
            ctx.end_frame();
        };

    // A tiny requested size is bumped to the minimum.
    frame(&mut ctx, &mut out, 10.0, 10.0, false, true);
    frame(&mut ctx, &mut out, 10.0, 10.0, false, true);
    // Just under: also bumped.
    frame(&mut ctx, &mut out, 31.0, 31.0, false, true);
    // Exactly at the minimum: unchanged.
    frame(&mut ctx, &mut out, 32.0, 32.0, false, true);
    // Above it: unchanged.
    frame(&mut ctx, &mut out, 120.0, 80.0, false, true);
    frame(&mut ctx, &mut out, 10.0, 10.0, true, true);
    out
}

/// The `window_resize_grips` scenario: the lower corner grips of a resizable window. The lower-right
/// one is visible at rest, the lower-left one only while it is hovered or held, and the colours
/// change with the mouse. Resizing itself is not wired up yet, so only the drawing is pinned.
pub fn window_resize_grips_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_resize_grips\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR);
        ctx.begin_window(
            "G",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let window = ctx.window();
        let text = format!(
            "frame size {:08x} {:08x}\n",
            window.size.x.to_bits(),
            window.size.y.to_bits(),
        );
        let body = dump("window_resize_grips", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    // Away from the window: only the lower-right grip is visible, faintly.
    for _ in 0..3 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }
    // Over the lower-right grip (the window ends at 360,260; the handle reaches 12 pixels out).
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    frame(&mut ctx, &mut out, 357.0, 257.0, true);
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    // Over the lower-left grip: the second one shows up too.
    frame(&mut ctx, &mut out, 63.0, 257.0, false);
    frame(&mut ctx, &mut out, 0.0, 0.0, false);
    out
}

/// The `window_resize_drag` scenario: dragging the lower-right resize grip changes the window size.
///
/// The size comes from the mouse position and the offset inside the handle, so a drag is a delta; the
/// scenario asks for the same size every frame, which is why the size springs back on release.
pub fn window_resize_drag_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_resize_drag\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR);
        ctx.begin_window(
            "R",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let window = ctx.window();
        let text = format!(
            "frame size {:08x} {:08x} pos {:08x} {:08x}\n",
            window.size.x.to_bits(),
            window.size.y.to_bits(),
            window.pos.x.to_bits(),
            window.pos.y.to_bits(),
        );
        let body = dump("window_resize_drag", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    for _ in 0..4 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }
    // The window ends at (360, 260); the handle reaches 12 pixels out and 10 in.
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    frame(&mut ctx, &mut out, 357.0, 257.0, true);
    frame(&mut ctx, &mut out, 377.0, 277.0, true);
    frame(&mut ctx, &mut out, 397.0, 297.0, true);
    frame(&mut ctx, &mut out, 397.0, 297.0, false);
    frame(&mut ctx, &mut out, 0.0, 0.0, false);
    out
}

/// The `window_resize_edges` scenario: the lower-left grip, which moves the window as well as
/// resizing it, and the borders as grab areas. Each drag is a single axis, so the position and size
/// changes are easy to read in the dump.
pub fn window_resize_edges_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    // The grabbed border is stroked with the atlas line texture, so the same pinned table the
    // stroked scenarios use has to travel with the golden.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_resize_edges.lineuvs.txt"
    );
    let text = std::fs::read_to_string(path).expect("resize edges fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_resize_edges\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR);
        ctx.begin_window(
            "E",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let window = ctx.window();
        let text = format!(
            "frame size {:08x} {:08x} pos {:08x} {:08x}\n",
            window.size.x.to_bits(),
            window.size.y.to_bits(),
            window.pos.x.to_bits(),
            window.pos.y.to_bits(),
        );
        let body = dump("window_resize_edges", ctx.draw_list());
        ctx.end_window();
        out.push_str(&text);
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    for _ in 0..4 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }

    // Lower-left grip (the window is 60,60 to 360,260): drag left by twenty.
    frame(&mut ctx, &mut out, 63.0, 257.0, false);
    frame(&mut ctx, &mut out, 63.0, 257.0, true);
    frame(&mut ctx, &mut out, 43.0, 257.0, true);
    frame(&mut ctx, &mut out, 43.0, 257.0, false);

    // Right border: drag right by twenty, which only grows the width.
    frame(&mut ctx, &mut out, 362.0, 150.0, false);
    frame(&mut ctx, &mut out, 362.0, 150.0, true);
    frame(&mut ctx, &mut out, 382.0, 150.0, true);
    frame(&mut ctx, &mut out, 382.0, 150.0, false);

    // Bottom border: drag down by twenty, which only grows the height.
    frame(&mut ctx, &mut out, 200.0, 262.0, false);
    frame(&mut ctx, &mut out, 200.0, 262.0, true);
    frame(&mut ctx, &mut out, 200.0, 282.0, true);
    frame(&mut ctx, &mut out, 200.0, 282.0, false);
    out
}

/// The `window_resize_cursor` scenario: the cursor the handles ask for. The reference resets it to
/// the arrow at the top of every frame, and it waits 40 ms before it reports a border at all, so the
/// first frame of hovering one still shows the arrow.
pub fn window_resize_cursor_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    // Hovering a border strokes it, which samples the atlas line texture.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/window_resize_cursor.lineuvs.txt"
    );
    let text = std::fs::read_to_string(path).expect("resize cursor fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_resize_cursor\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR);
        ctx.begin_window(
            "C",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.end_window();
        ctx.end_frame();
        out.push_str(&format!("frame cursor {}\n", ctx.io().mouse_cursor as i32));
    };

    for _ in 0..3 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }
    // The lower-right grip, then the lower-left one.
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    frame(&mut ctx, &mut out, 357.0, 257.0, true);
    frame(&mut ctx, &mut out, 63.0, 257.0, false);
    // The right border needs two frames: the reference waits 40 ms before it reports a border.
    frame(&mut ctx, &mut out, 362.0, 150.0, false);
    frame(&mut ctx, &mut out, 362.0, 150.0, false);
    frame(&mut ctx, &mut out, 200.0, 262.0, false);
    // Back to nothing.
    frame(&mut ctx, &mut out, 200.0, 150.0, false);
    out
}

/// The `window_resize_autofit` scenario: double-clicking a resize grip fits the window to its
/// content, which is `CalcWindowAutoFitSize` followed by the size constraint.
pub fn window_resize_autofit_dump() -> String {
    use oxidized_imgui::{Context, Vec2};

    let mut ctx = Context::new();
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario window_resize_autofit\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR);
        ctx.begin_window(
            "A",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.dummy(Vec2 { x: 100.0, y: 50.0 });
        let window = ctx.window();
        let text = format!(
            "frame size {:08x} {:08x} pos {:08x} {:08x}\n",
            window.size.x.to_bits(),
            window.size.y.to_bits(),
            window.pos.x.to_bits(),
            window.pos.y.to_bits(),
        );
        ctx.end_window();
        ctx.end_frame();
        out.push_str(&text);
    };

    // Settle: the content size of the previous frame is what the fit will use.
    for _ in 0..4 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }
    // A single click on the lower-right grip: no fit, the size is asked for again every frame.
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    frame(&mut ctx, &mut out, 357.0, 257.0, true);
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    // Now a double click within the 0.30 s threshold: press, release, press.
    frame(&mut ctx, &mut out, 357.0, 257.0, true);
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    frame(&mut ctx, &mut out, 357.0, 257.0, true);
    frame(&mut ctx, &mut out, 357.0, 257.0, false);
    out
}

/// The `collapsing_header` scenario: a framed collapsing header. A click on the label toggles it on
/// release, a click on the arrow toggles it on press, and the arrow points down while open.
///
/// The fixture carries both tables: the labels are text and the arrow is a stroke.
pub fn collapsing_header_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/collapsing_header.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("collapsing header fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario collapsing_header\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "H",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        let first = ctx.collapsing_header("First");
        if first {
            ctx.dummy(Vec2 { x: 20.0, y: 10.0 });
        }
        let second = ctx.collapsing_header("Second");
        if second {
            ctx.dummy(Vec2 { x: 20.0, y: 10.0 });
        }
        let body = dump("collapsing_header", ctx.draw_list());
        ctx.end_window();
        out.push_str(&format!(
            "frame first {} second {}\n",
            first as u8, second as u8
        ));
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    // The headers sit at the top of the window: the first spans y 68 to 87, the second follows.
    for _ in 0..3 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }
    // A click on the label of the first one: press, then release inside it opens it.
    frame(&mut ctx, &mut out, 200.0, 78.0, false);
    frame(&mut ctx, &mut out, 200.0, 78.0, true);
    frame(&mut ctx, &mut out, 200.0, 78.0, false);
    // Hovering while it is open, then a second click closes it.
    frame(&mut ctx, &mut out, 200.0, 78.0, false);
    frame(&mut ctx, &mut out, 200.0, 78.0, true);
    frame(&mut ctx, &mut out, 200.0, 78.0, false);
    // A click on the arrow of the second header toggles on press instead.
    frame(&mut ctx, &mut out, 72.0, 95.0, false);
    frame(&mut ctx, &mut out, 72.0, 95.0, true);
    frame(&mut ctx, &mut out, 72.0, 95.0, false);
    out
}

/// The `tree_node` scenario: unframed tree nodes. A click on the arrow opens on press and a click on
/// the label on release, children move right by `IndentSpacing`, and the hover highlight spans the
/// work area even though the row only reacts where the text is.
pub fn tree_node_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tree_node.fixture.txt"
    );
    let text = std::fs::read_to_string(path).expect("tree node fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tree_node\n");

    let frame = |ctx: &mut Context, out: &mut String, mx: f32, my: f32, down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "T",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        if ctx.tree_node("Root") {
            ctx.dummy(Vec2 { x: 10.0, y: 8.0 });
            if ctx.tree_node("Leaf") {
                ctx.dummy(Vec2 { x: 10.0, y: 8.0 });
                ctx.tree_pop();
            }
            ctx.tree_pop();
        }
        ctx.dummy(Vec2 { x: 10.0, y: 8.0 });
        let body = dump("tree_node", ctx.draw_list());
        ctx.end_window();
        out.push_str("frame done\n");
        for line in body.lines().skip(2) {
            out.push_str(line);
            out.push('\n');
        }
        ctx.end_frame();
    };

    // The root node sits at the top of the window, spanning y 68 to 81.
    for _ in 0..3 {
        frame(&mut ctx, &mut out, 0.0, 0.0, false);
    }
    // A click on the label opens it on release, which shows the indented leaf underneath.
    frame(&mut ctx, &mut out, 100.0, 74.0, false);
    frame(&mut ctx, &mut out, 100.0, 74.0, true);
    frame(&mut ctx, &mut out, 100.0, 74.0, false);
    // Hovering the child, then opening it with its arrow.
    frame(&mut ctx, &mut out, 100.0, 90.0, false);
    frame(&mut ctx, &mut out, 95.0, 90.0, false);
    frame(&mut ctx, &mut out, 95.0, 90.0, true);
    frame(&mut ctx, &mut out, 95.0, 90.0, false);
    // A click on the label of the root closes it again.
    frame(&mut ctx, &mut out, 100.0, 74.0, false);
    frame(&mut ctx, &mut out, 100.0, 74.0, true);
    frame(&mut ctx, &mut out, 100.0, 74.0, false);
    out
}

/// The `child_region` scenario: `BeginChild` gives a region its own layout, padding, border and draw
/// list, and the child's list is submitted right after its host's.
pub fn child_region_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/child_region.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("child region fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario child_region\n");

    // A frame of the same scene, with the mouse and the wheel where the caller wants them.
    let frame = |ctx: &mut Context,
                 out: &mut String,
                 n: usize,
                 mx: f32,
                 my: f32,
                 wheel: f32,
                 down: bool| {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: mx, y: my });
        ctx.io_mut().mouse_down[0] = down;
        ctx.io_mut().mouse_wheel = wheel;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "P",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.button("AA");
        ctx.begin_child("Inside", Vec2 { x: 150.0, y: 60.0 }, true);
        ctx.button("BB");
        ctx.button("CC");
        ctx.button("DD");
        ctx.end_child();
        ctx.button("EE");
        ctx.end_window();
        ctx.end_frame();
        ctx.io_mut().mouse_wheel = 0.0;
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("child_region", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    };

    for n in 0..4 {
        frame(&mut ctx, &mut out, n, 0.0, 0.0, 0.0, false);
    }
    // The wheel over the region scrolls the region, not the window hosting it.
    let wheel_steps = [-1.0f32, -1.0, 0.0, 1.0];
    for (index, wheel) in wheel_steps.iter().enumerate() {
        frame(&mut ctx, &mut out, 4 + index, 140.0, 120.0, *wheel, false);
    }
    // Grabbing the region's own scrollbar and dragging it down.
    let bar_steps = [
        (210.0, 100.0, false),
        (210.0, 100.0, true),
        (210.0, 120.0, true),
        (210.0, 130.0, true),
        (210.0, 130.0, false),
    ];
    for (index, (mx, my, down)) in bar_steps.iter().enumerate() {
        frame(&mut ctx, &mut out, 8 + index, *mx, *my, 0.0, *down);
    }
    out
}

/// The `selectable` scenario: a row fills the available width and highlights when hovered or
/// selected, and a click on it reports which row it was.
pub fn selectable_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/selectable.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("selectable fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario selectable\n");

    let items = ["One", "Two", "Three"];
    let mut selected = 0usize;
    let steps = [
        (0.0f32, 0.0f32, false),
        (0.0, 0.0, false),
        (100.0, 75.0, false),
        (100.0, 75.0, true),
        (100.0, 75.0, false),
        (100.0, 95.0, false),
        (100.0, 95.0, true),
        (100.0, 95.0, false),
    ];
    for (n, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "S",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 200.0, y: 160.0 }),
        );
        for (index, item) in items.iter().enumerate() {
            if ctx.selectable(item, selected == index) {
                selected = index;
            }
        }
        ctx.end_window();
        ctx.end_frame();
        out.push_str(&format!("frame selected {selected}\n"));
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("selectable", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The `popup` scenario: a button opens a popup, the popup draws with its own background in a list of
/// its own, and it stays open while the click lands on empty space.
pub fn popup_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/popup.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("popup fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario popup\n");

    let items = ["One", "Two", "Three"];
    let steps = [
        (0.0f32, 0.0f32, false),
        (0.0, 0.0, false),
        (80.0, 75.0, false),
        (80.0, 75.0, true),
        (80.0, 75.0, false),
        (150.0, 120.0, false),
        (150.0, 120.0, true),
        (400.0, 300.0, true),
        (400.0, 300.0, false),
        (0.0, 0.0, false),
    ];
    for (n, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "P",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        if ctx.button("Open") {
            ctx.open_popup("##p");
        }
        if ctx.begin_popup("##p", Some(Vec2 { x: 120.0, y: 110.0 })) {
            for item in items {
                ctx.selectable(item, false);
            }
            ctx.end_popup();
        }
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("popup", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The `popup_click` scenario: a click on a row inside a popup must report the press, clear the state
/// on the next frame, and close the popup one frame later.
pub fn popup_click_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/popup_click.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("popup_click fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario popup_click\n");

    let items = ["One", "Two", "Three"];
    let mut row: i32 = -1;
    let steps = [
        (0.0f32, 0.0f32, false),
        (0.0, 0.0, false),
        (80.0, 75.0, true),
        (80.0, 75.0, false),
        (150.0, 135.0, false),
        (150.0, 135.0, true),
        (150.0, 135.0, false),
        (150.0, 135.0, false),
        (0.0, 0.0, false),
        (0.0, 0.0, false),
        (0.0, 0.0, false),
        (0.0, 0.0, false),
    ];
    for (n, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "P",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        if ctx.button("Open") {
            ctx.open_popup("##p");
        }
        if ctx.begin_popup("##p", Some(Vec2 { x: 120.0, y: 110.0 })) {
            for (index, item) in items.iter().enumerate() {
                if ctx.selectable(item, index as i32 == row) {
                    row = index as i32;
                }
            }
            ctx.end_popup();
        }
        ctx.end_window();
        ctx.end_frame();
        out.push_str(&format!("frame row {row}\n"));
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("popup_click", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The `combo` scenario: the box shows its preview and its popup is a window of its own under it,
/// holding the rows.
pub fn combo_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/combo.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("combo fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario combo\n");

    let items = ["One", "Two", "Three"];
    let mut current = 0usize;
    let steps = [
        (0.0f32, 0.0f32, false),
        (0.0, 0.0, false),
        (140.0, 75.0, false),
        (140.0, 75.0, true),
        (140.0, 75.0, false),
        (140.0, 108.0, false),
        (140.0, 108.0, true),
        (140.0, 108.0, false),
        (140.0, 135.0, false),
        (5.0, 5.0, true),
        (5.0, 5.0, false),
    ];
    for (n, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        if ctx.begin_combo("##combo", items[current], 150.0) {
            for (index, item) in items.iter().enumerate() {
                if ctx.selectable(item, current == index) {
                    current = index;
                }
            }
            ctx.end_combo();
        }
        ctx.end_window();
        ctx.end_frame();
        out.push_str(&format!("frame current {current}\n"));
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("combo", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The `tooltip` scenario: a tooltip is a window at the mouse that takes neither the mouse nor the
/// keyboard, so the item under it keeps hovering while it shows.
pub fn tooltip_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tooltip.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tooltip fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tooltip\n");

    let moves = [
        (0.0f32, 0.0f32),
        (0.0, 0.0),
        (80.0, 75.0),
        (80.0, 75.0),
        (400.0, 400.0),
        (400.0, 400.0),
    ];
    for (n, (mx, my)) in moves.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = false;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.button("Hover");
        if ctx.is_item_hovered() {
            ctx.begin_tooltip();
            ctx.text("Tip");
            ctx.end_tooltip();
        }
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tooltip", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The `menu_bar` scenario: a window with a menu bar whose entries are laid out in a row and take
/// their height out of the content area below.
pub fn menu_bar_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/menu_bar.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("menu_bar fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario menu_bar\n");

    let steps = [
        (0.0f32, 0.0f32, false),
        (0.0, 0.0, false),
        (75.0, 68.0, false),
        (130.0, 68.0, false),
        (0.0, 0.0, false),
    ];
    for (n, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE
                | WindowFlags::NO_SCROLLBAR
                | WindowFlags::NO_RESIZE
                | WindowFlags::MENU_BAR,
        );
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.begin_menu_bar();
        ctx.menu_item("File");
        ctx.menu_item("Edit");
        ctx.end_menu_bar();
        ctx.button("x");
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("menu_bar", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The `submenu` scenario: a menu-bar entry opens a child menu of its own, whose rows are menu
/// items laid out in columns measured across the rows and locked from the previous frame.
pub fn submenu_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/submenu.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("submenu fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario submenu\n");

    let steps = [
        (0.0f32, 0.0f32, false),
        (75.0, 68.0, false),
        (75.0, 68.0, true),
        (75.0, 68.0, false),
        (100.0, 95.0, false),
        (100.0, 95.0, true),
        (100.0, 95.0, false),
        (0.0, 0.0, false),
        (0.0, 0.0, false),
        (130.0, 62.0, false),
        (0.0, 0.0, false),
    ];
    for (n, (mx, my, down)) in steps.iter().enumerate() {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: *mx, y: *my });
        ctx.io_mut().mouse_down[0] = *down;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE
                | WindowFlags::NO_SCROLLBAR
                | WindowFlags::NO_RESIZE
                | WindowFlags::MENU_BAR,
        );
        ctx.begin_window(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
        );
        ctx.begin_menu_bar();
        if ctx.begin_menu("File") {
            ctx.menu_item_ex("New", Some("Ctrl+N"));
            ctx.menu_item("Open");
            ctx.end_menu();
        }
        ctx.menu_item("Edit");
        ctx.end_menu_bar();
        ctx.button("x");
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {n} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("submenu", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
/// The dump for a scenario, whichever family it belongs to.
pub fn dump_for(name: &str) -> Option<String> {
    match name {
        "window_layout" => Some(window_layout_dump()),
        "io_mouse_events" => Some(io_mouse_dump()),
        "io_keyboard_events" => Some(io_keyboard_dump()),
        "io_text_events" => Some(io_text_dump()),
        "text_clip" => Some(text_clip_dump()),
        "input_text" => Some(input_text_dump()),
        "input_text_edit" => Some(input_text_edit_dump()),
        "input_text_clipboard" => Some(input_text_clipboard_dump()),
        "input_text_mouse_undo" => Some(input_text_mouse_undo_dump()),
        "font_metrics" => Some(font_metrics_dump()),
        "clip_stack" => Some(clip_stack_dump()),
        "cmd_split" => Some(cmd_split_dump()),
        "aa_circles" => Some(aa_circles_dump()),
        "tables_basic" => Some(tables_basic_dump()),
        "tables_headers" => Some(tables_headers_dump()),
        "tables_rowbg" => Some(tables_rowbg_dump()),
        "tables_cellbg" => Some(tables_cellbg_dump()),
        "tables_borders" => Some(tables_borders_dump()),
        "tables_row_height" => Some(tables_row_height_dump()),
        "tables_borders_outer" => Some(tables_borders_outer_dump()),
        "tables_stretch" => Some(tables_stretch_dump()),
        "tables_stretch_weights" => Some(tables_stretch_weights_dump()),
        "tables_set_column" => Some(tables_set_column_dump()),
        "tables_names" => Some(tables_names_dump()),
        "tables_header_id" => Some(tables_header_id_dump()),
        "tables_clip" => Some(tables_clip_dump()),
        "tables_auto_width" => Some(tables_auto_width_dump()),
        "tables_header_inrow" => Some(tables_header_inrow_dump()),
        "tables_column_flags" => Some(tables_column_flags_dump()),
        "tables_rowbg_headers" => Some(tables_rowbg_headers_dump()),
        "tables_next_column" => Some(tables_next_column_dump()),
        "tables_header_hover" => Some(tables_header_hover_dump()),
        "tables_header_menu" => Some(tables_header_menu_dump()),
        "tables_header_active" => Some(tables_header_active_dump()),
        "tables_hovered" => Some(tables_hovered_dump()),
        "tables_stretch_prop" => Some(tables_stretch_prop_dump()),
        "tables_row_bg_color" => Some(tables_row_bg_color_dump()),
        "tables_column_bounds" => Some(tables_column_bounds_dump()),
        "tables_cell_bg_twice" => Some(tables_cell_bg_twice_dump()),
        "tables_column_hovered_flag" => Some(tables_column_hovered_flag_dump()),
        "tables_sort_specs" => Some(tables_sort_specs_dump()),
        "tables_sort_tristate" => Some(tables_sort_tristate_dump()),
        "tables_reorder" => Some(tables_reorder_dump()),
        "tables_scroll_child" => Some(tables_scroll_child_dump()),
        "tables_scroll_bar" => Some(tables_scroll_bar_dump()),
        "tables_scroll_wheel" => Some(tables_scroll_wheel_dump()),
        "tables_scroll_drag" => Some(tables_scroll_drag_dump()),
        "tables_rowbg_two_columns" => Some(tables_rowbg_two_columns_dump()),
        "checkbox" => Some(checkbox_dump()),
        "radio_button" => Some(radio_button_dump()),
        "table_widths" => Some(table_widths_dump()),
        "table_auto_widths" => Some(table_auto_widths_dump()),
        "table_row_flags" => Some(table_row_flags_dump()),
        "slider_draw" => Some(slider_draw_dump()),
        "slider_label" => Some(slider_label_dump()),
        "slider_int" => Some(slider_int_dump()),
        "color_button" => Some(color_button_dump()),
        "slider_angle" => Some(slider_angle_dump()),
        "input_int" => Some(input_int_dump()),
        "input_float" => Some(input_float_dump()),
        "checkbox_flags" => Some(checkbox_flags_dump()),
        "plot_histogram" => Some(plot_histogram_dump()),
        "image" => Some(image_dump()),
        "image_button" => Some(image_button_dump()),
        "list_box" => Some(list_box_dump()),
        "tab_bar_empty" => Some(tab_bar_empty_dump()),
        "tab_bar_empty_small" => Some(tab_bar_empty_small_dump()),
        "tab_bar_cursor" => Some(tab_bar_cursor_dump()),
        "tab_bar_offset" => Some(tab_bar_offset_dump()),
        "tab_item" => Some(tab_item_dump()),
        "tab_item_two" => Some(tab_item_two_dump()),
        "tab_item_hover" => Some(tab_item_hover_dump()),
        "input_text_multiline" => Some(input_text_multiline_dump()),
        "value_helpers" => Some(value_helpers_dump()),
        "plot_lines" => Some(plot_lines_dump()),
        "io_events" => Some(io_events_dump()),
        "tables_freeze" => Some(tables_freeze_dump()),
        "tables_column_enabled" => Some(tables_column_enabled_dump()),
        "text_wrapped" => Some(text_wrapped_dump()),
        "menu_item_check" => Some(menu_item_check_dump()),
        "ini_save" => Some(ini_save_dump()),
        "group" => Some(group_dump()),
        "align_text_frame_padding" => Some(align_text_frame_padding_dump()),
        "layout_indent" => Some(layout_indent_dump()),
        "windows_queries" => Some(windows_queries_dump()),
        "frame_capture" => Some(frame_capture_dump()),
        "table_ini_save" => Some(table_ini_save_dump()),
        "text_newlines" => Some(text_newlines_dump()),
        "ime_input_queue" => Some(ime_input_queue_dump()),
        "input_text_label" => Some(input_text_label_dump()),
        "window_size_constraints" => Some(window_size_constraints_dump()),
        "window_pos_cond" => Some(window_pos_cond_dump()),
        "tables_borders_scroll" => Some(tables_borders_scroll_dump()),
        "tables_sort_multi" => Some(tables_sort_multi_dump()),
        "tables_sort_arrow" => Some(tables_sort_arrow_dump()),
        "tables_sort_click" => Some(tables_sort_click_dump()),
        "tables_column_sorted_flag" => Some(tables_column_sorted_flag_dump()),
        "tables_after_end" => Some(tables_after_end_dump()),
        "text_draw" => Some(text_draw_dump()),
        "button" => Some(button_dump()),
        "widgets_basic" => Some(widgets_basic_dump()),
        "slider_basic" => Some(slider_basic_dump()),
        "style_defaults" => Some(style_defaults_dump()),
        "aa_round_rect" => Some(aa_round_rect_dump()),
        "aa_strokes" => Some(aa_strokes_dump()),
        "window_bg" => Some(window_bg_dump()),
        "window_border" => Some(window_border_dump()),
        "window_title" => Some(window_title_dump()),
        "window_icons" => Some(window_icons_dump()),
        "window_icons_states" => Some(window_icons_states_dump()),
        "window_icons_drag" => Some(window_icons_drag_dump()),
        "windows_order" => Some(windows_order_dump()),
        "windows_move" => Some(windows_move_dump()),
        "windows_focus" => Some(windows_focus_dump()),
        "windows_collapse_api" => Some(windows_collapse_api_dump()),
        "windows_set_pos" => Some(windows_set_pos_dump()),
        "windows_set_size" => Some(windows_set_size_dump()),
        "separator" => Some(separator_dump()),
        "separator_text" => Some(separator_text_dump()),
        "menu_bar_separator" => Some(menu_bar_separator_dump()),
        "disabled" => Some(disabled_dump()),
        "bullet" => Some(bullet_dump()),
        "progress_bar" => Some(progress_bar_dump()),
        "text_colors" => Some(text_colors_dump()),
        "label_text" => Some(label_text_dump()),
        "bullet_text" => Some(bullet_text_dump()),
        "separator_text_empty" => Some(separator_text_empty_dump()),
        "spacing" => Some(spacing_dump()),
        "new_line" => Some(new_line_dump()),
        "indent" => Some(indent_dump()),
        "invisible_button" => Some(invisible_button_dump()),
        "windows_set_collapsed" => Some(windows_set_collapsed_dump()),
        "windows_set_focus" => Some(windows_set_focus_dump()),
        "cursor_pos" => Some(cursor_pos_dump()),
        "window_bg_alpha" => Some(window_bg_alpha_dump()),
        "item_heights" => Some(item_heights_dump()),
        "cursor_pos_xy" => Some(cursor_pos_xy_dump()),
        "drag_float" => Some(drag_float_dump()),
        "item_width" => Some(item_width_dump()),
        "content_avail" => Some(content_avail_dump()),
        "style_color" => Some(style_color_dump()),
        "style_var" => Some(style_var_dump()),
        "style_var_alpha" => Some(style_var_alpha_dump()),
        "calc_text_size" => Some(calc_text_size_dump()),
        "set_next_item_open" => Some(set_next_item_open_dump()),
        "close_current_popup" => Some(close_current_popup_dump()),
        "small_button" => Some(small_button_dump()),
        "child_scroll_flags" => Some(child_scroll_flags_dump()),
        "about_window" => Some(about_window_dump()),
        "text_link" => Some(text_link_dump()),
        "tables_column_width" => Some(tables_column_width_dump()),
        "user_guide" => Some(user_guide_dump()),
        "same_line_offset" => Some(same_line_offset_dump()),
        "arrow_button" => Some(arrow_button_dump()),
        "rect_filled_aa" => Some(rect_filled_aa_dump()),
        "progress_bar_indeterminate" => Some(progress_bar_indeterminate_dump()),
        "window_scroll" => Some(window_scroll_dump()),
        "window_scrollbar" => Some(window_scrollbar_dump()),
        "window_scrollbar_drag" => Some(window_scrollbar_drag_dump()),
        "window_wheel" => Some(window_wheel_dump()),
        "window_autosize" => Some(window_autosize_dump()),
        "window_autosize_change" => Some(window_autosize_change_dump()),
        "window_wheel_lock" => Some(window_wheel_lock_dump()),
        "window_hscrollbar" => Some(window_hscrollbar_dump()),
        "window_scrollbar_page" => Some(window_scrollbar_page_dump()),
        "window_min_size" => Some(window_min_size_dump()),
        "window_resize_grips" => Some(window_resize_grips_dump()),
        "window_resize_drag" => Some(window_resize_drag_dump()),
        "window_resize_edges" => Some(window_resize_edges_dump()),
        "window_resize_cursor" => Some(window_resize_cursor_dump()),
        "window_resize_autofit" => Some(window_resize_autofit_dump()),
        "collapsing_header" => Some(collapsing_header_dump()),
        "tree_node" => Some(tree_node_dump()),
        "child_region" => Some(child_region_dump()),
        "selectable" => Some(selectable_dump()),
        "popup" => Some(popup_dump()),
        "popup_click" => Some(popup_click_dump()),
        "combo" => Some(combo_dump()),
        "tooltip" => Some(tooltip_dump()),
        "menu_bar" => Some(menu_bar_dump()),
        "submenu" => Some(submenu_dump()),
        "cmd_offsets" => Some(cmd_offsets_dump()),
        "scene_window_button" => Some(scene_window_button_dump()),
        "button_states" => Some(button_states_dump()),
        "button_border" => Some(button_border_dump()),
        "button_draw" => Some(button_draw_dump()),
        "arc_steps" => Some(arc_steps_dump()),
        "bezier_points" => Some(bezier_points_dump()),
        _ => scene(name).map(|list| dump(name, &list)),
    }
}

fn bits(value: f32) -> u32 {
    value.to_bits()
}

/// The `checkbox` scenario: one item off and one on, so the frame colour of the selected state and
/// the check mark are both in the dump.
pub fn checkbox_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/checkbox.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("checkbox fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario checkbox\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut off = false;
        let mut on = true;
        ctx.checkbox("A", &mut off);
        ctx.checkbox("B", &mut on);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("checkbox", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `radio_button` scenario: one off and one on, so the ring and the inner dot are both in the
/// dump. Circles are anti-aliased fans, which is the largest vertex count of any widget scenario.
pub fn radio_button_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/radio_button.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("radio_button fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario radio_button\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.radio_button("A", false);
        ctx.radio_button("B", true);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("radio_button", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `table_widths` scenario: `TableSetColumnWidth` on the middle column, which the reference only
/// allows while the layout is unlocked. The dump is taken after `EndTable`, so it is the merged list.
pub fn table_widths_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/table_widths.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("table_widths fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario table_widths\n");

    let tflags =
        table_flags::RESIZABLE | table_flags::SIZING_FIXED_FIT | table_flags::BORDERS_INNER_V;
    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if ctx.begin_table("T", 3, tflags, Vec2 { x: 0.0, y: 0.0 }) {
            ctx.table_setup_column("a", column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("b", column_flags::WIDTH_FIXED, 60.0);
            ctx.table_setup_column("c", column_flags::WIDTH_FIXED, 60.0);
            if frame == 1 {
                ctx.table_set_column_width(1, 120.0);
            }
            ctx.table_headers_row();
            ctx.end_table();
        }
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("table_widths", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `table_auto_widths` scenario: `TableSetColumnWidthAutoAll` over three stretch columns whose
/// cells hold text of different lengths, dumped after `EndTable` once the layout has settled.
pub fn table_auto_widths_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/table_auto_widths.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("table_auto_widths fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario table_auto_widths\n");

    let tflags = table_flags::SIZING_STRETCH_SAME | table_flags::BORDERS_INNER_V;
    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if ctx.begin_table("T", 3, tflags, Vec2 { x: 0.0, y: 0.0 }) {
            ctx.table_setup_column("a", 0, 0.0);
            ctx.table_setup_column("b", 0, 0.0);
            ctx.table_setup_column("c", 0, 0.0);
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("a");
            ctx.table_next_column();
            ctx.text("bb");
            ctx.table_next_column();
            ctx.text("ccc");
            ctx.table_set_column_width_auto_all();
            ctx.end_table();
        }
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("table_auto_widths", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `table_row_flags` scenario: a row with the `Headers` flag and a plain one, over a table that
/// asks for row backgrounds, so the header colour and the row colour are both in the dump.
pub fn table_row_flags_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/table_row_flags.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("table_row_flags fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario table_row_flags\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if ctx.begin_table("T", 2, table_flags::ROW_BG, Vec2 { x: 0.0, y: 0.0 }) {
            ctx.table_setup_column("a", 0, 0.0);
            ctx.table_setup_column("b", 0, 0.0);
            ctx.table_next_row_flags(table_flags::ROW_HEADERS, 0.0);
            ctx.table_next_column();
            ctx.text("a");
            ctx.table_next_column();
            ctx.text("b");
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("a");
            ctx.table_next_column();
            ctx.text("b");
            ctx.end_table();
        }
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("table_row_flags", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `slider_draw` scenario: the frame, the grab and the value text a slider paints, which the
/// `slider_basic` scenario never covered because it only checked the interaction.
pub fn slider_draw_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/slider_draw.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("slider_draw fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario slider_draw\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut value = 0.25f32;
        ctx.slider_float("##s", &mut value, 0.0, 1.0, 120.0);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("slider_draw", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `slider_label` scenario: the same slider as `slider_draw` with a label that is painted.
///
/// `slider_draw` passes `"##s"`, which hides the label behind the identifier, so a slider that reserved
/// the label's width in the layout and never painted it still matched its golden. This one is the same
/// frame with `"Label"` visible, which is how that defect reached a running window.
pub fn slider_label_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/slider_label.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("slider_label fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario slider_label\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut value = 0.25f32;
        ctx.slider_float("Label", &mut value, 0.0, 1.0, 120.0);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("slider_label", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `slider_int` scenario: the same frame and grab as `slider_draw`, over whole numbers.
pub fn slider_int_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/slider_int.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("slider_int fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario slider_int\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut value = 42i32;
        ctx.slider_int("##s", &mut value, 0, 100, 120.0);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("slider_int", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `color_button` scenario: the swatch rectangle and the one pixel border around it.
pub fn color_button_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/color_button.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("color_button fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario color_button\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.color_button(
            "##swatch",
            [0.20, 0.60, 0.40, 1.0],
            Some(Vec2 { x: 40.0, y: 24.0 }),
        );
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("color_button", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `slider_angle` scenario: a slider over degrees that reads and writes radians, with the value
/// printed as whole degrees.
pub fn slider_angle_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/slider_angle.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("slider_angle fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario slider_angle\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut radians = 1.5707964f32;
        ctx.slider_angle("##a", &mut radians, -180.0, 180.0, 120.0);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("slider_angle", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
            out.push_str(&format!("radians {:08x}\n", radians.to_bits()));
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `input_int` scenario: the number formatted into the input text and read back unchanged, with
/// the draw list the text field paints.
pub fn input_int_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_int.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input_int fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_int\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut value = 42i32;
        ctx.set_next_item_width(120.0);
        let ret = ctx.input_int("##i", &mut value);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("input_int", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
            out.push_str(&format!("value {value} ret {}\n", if ret { 1 } else { 0 }));
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `input_float` scenario: the number formatted with three decimals into the text field, and read
/// back unchanged.
pub fn input_float_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_float.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input_float fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_float\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut value = 0.25f32;
        ctx.set_next_item_width(120.0);
        let ret = ctx.input_float("##f", &mut value);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("input_float", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
            out.push_str(&format!(
                "value {:08x} ret {}\n",
                value.to_bits(),
                if ret { 1 } else { 0 }
            ));
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `checkbox_flags` scenario: two bitfield checkboxes, one on and one off, with the AA line table
/// the check mark needs taken from the fixture instead of a placeholder.
pub fn checkbox_flags_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/checkbox_flags.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("checkbox_flags fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(parse_line_uvs(&text));
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario checkbox_flags\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        let mut bits = 5u32;
        ctx.checkbox_flags("A", &mut bits, 1);
        ctx.checkbox_flags("B", &mut bits, 2);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("checkbox_flags", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
            out.push_str(&format!("bits {bits}\n"));
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `plot_histogram` scenario: the frame and one filled bar per pixel column.
pub fn plot_histogram_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plot_histogram.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("plot_histogram fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario plot_histogram\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.set_next_item_width(120.0);
        ctx.plot_histogram(
            "##h",
            &[0.2, 0.9, 0.4, 0.7, 0.1],
            0,
            0.0,
            1.0,
            Some(Vec2 { x: 0.0, y: 50.0 }),
        );
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("plot_histogram", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `image` scenario: the picture quad `ImageWithBg` draws with the default, zero, border size.
pub fn image_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/image.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("image fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario image\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.image(
            Vec2 { x: 40.0, y: 30.0 },
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 1.0, y: 1.0 },
        );
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("image", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `image_button` scenario: the button frame in its state colour with the picture inset by the
/// frame padding.
pub fn image_button_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/image_button.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("image_button fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario image_button\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.image_button(
            "##ib",
            Vec2 { x: 40.0, y: 30.0 },
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 1.0, y: 1.0 },
        );
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("image_button", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tab_item_hover` scenario: the mouse parked on the first tab, which is where the hover colour
/// of a tab is pinned.
pub fn tab_item_hover_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tab_item_hover.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tab_item_hover fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tab_item_hover\n");

    for frame in 0..4 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        // Frames 0 and 1 have no mouse; from frame 2 it sits over the first tab.
        ctx.io_mut().mouse_pos = if frame >= 2 {
            Some(Vec2 { x: 70.0, y: 75.0 })
        } else {
            None
        };
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if ctx.begin_tab_bar("##tb") {
            if ctx.begin_tab_item("A") {
                ctx.end_tab_item();
            }
            if ctx.begin_tab_item("AA") {
                ctx.end_tab_item();
            }
            ctx.end_tab_bar();
        }
        if frame == 3 {
            out.push_str("frame 3 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("tab_item_hover", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tab_item_two` scenario: two tabs, which is where the advance between them and the unselected
/// colour are pinned. The tab rounding is off on both sides, as in `tab_item`.
pub fn tab_item_two_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tab_item_two.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tab_item_two fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tab_item_two\n");

    for frame in 0..7 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if ctx.begin_tab_bar("##tb") {
            if ctx.begin_tab_item("A") {
                ctx.end_tab_item();
            }
            if ctx.begin_tab_item("AA") {
                ctx.end_tab_item();
            }
            ctx.end_tab_bar();
        }
        if frame == 6 {
            out.push_str("frame 6 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("tab_item_two", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tab_item` scenario: one tab with a label and the tab rounding off, which is the part of the
/// family the port draws so far.
pub fn tab_item_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tab_item.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tab_item fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tab_item\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if ctx.begin_tab_bar("##tb") {
            if ctx.begin_tab_item("A") {
                ctx.end_tab_item();
            }
            ctx.end_tab_bar();
        }
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("tab_item", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tab_bar_offset` scenario: a bar that does not start at the window's top, which pins its y to
/// the cursor instead of the window border.
pub fn tab_bar_offset_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tab_bar_offset.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tab_bar_offset fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tab_bar_offset\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.dummy(Vec2 { x: 0.0, y: 30.0 });
        ctx.begin_tab_bar("##tb");
        ctx.end_tab_bar();
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("tab_bar_offset", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tab_bar_cursor` scenario: what the reference does with the cursor after a tab bar, which the
/// item printed underneath pins.
pub fn tab_bar_cursor_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tab_bar_cursor.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tab_bar_cursor fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tab_bar_cursor\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_tab_bar("##tb");
        ctx.end_tab_bar();
        ctx.text("A");
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("tab_bar_cursor", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tab_bar_empty_small` scenario: the same empty bar in a different window, so the inset and the
/// height are pinned as a rule and not as one window's arithmetic.
pub fn tab_bar_empty_small_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tab_bar_empty_small.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tab_bar_empty_small fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tab_bar_empty_small\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 100.0, y: 40.0 }),
            Some(Vec2 { x: 220.0, y: 140.0 }),
            true,
        );
        ctx.begin_tab_bar("##tb");
        ctx.end_tab_bar();
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("tab_bar_empty_small", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tab_bar_empty` scenario: the bar with no tabs in it, which is the smallest slice of the family
/// and the only part of it the port draws so far.
pub fn tab_bar_empty_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tab_bar_empty.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tab_bar_empty fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tab_bar_empty\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.begin_tab_bar("##tb");
        ctx.end_tab_bar();
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("tab_bar_empty", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `list_box` scenario: a framed child holding two selectable rows, which is the first widget of
/// the family that draws into its own scrolling box.
pub fn list_box_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/list_box.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("list_box fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario list_box\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        if ctx.begin_list_box("##lb", Some(Vec2 { x: 120.0, y: 60.0 })) {
            ctx.selectable("A", false);
            ctx.selectable("B", false);
            if frame == 1 {
                out.push_str("list 1 Child\n");
                let body = dump("list_box", ctx.draw_list());
                for line in body.lines().skip(2) {
                    out.push_str(line);
                    out.push('\n');
                }
            }
            ctx.end_list_box();
        }
        if frame == 1 {
            out.push_str("frame 1 lists 2\n");
            out.push_str("list 0 W\n");
            let body = dump("list_box", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `input_text_multiline` scenario: the frame in the host list, with the text kept in a child of its
/// own, which is what the reference does.
pub fn input_text_multiline_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/input_text_multiline.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("input_text_multiline fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario input_text_multiline\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.input_text_multiline("##m", "AB\nCD", Vec2 { x: 120.0, y: 40.0 });
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("input_text_multiline", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `value_helpers` scenario: `Value` for an int, a bool and a float, which are formatted text
/// lines.
pub fn value_helpers_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/value_helpers.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("value_helpers fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario value_helpers\n");

    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.value_int("one", 1);
        ctx.value_bool("one", true);
        ctx.value_float("one", 1.0);
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("value_helpers", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `plot_lines` scenario: a three-point plot with an explicit scale, so the polyline is a known
/// geometry — the frame, then two anti-aliased segments between the lerped points.
pub fn plot_lines_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plot_lines.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("plot_lines fixture");
    let font = Font::from_pinned(&text).expect("font fixture");
    let line_uvs = parse_line_uvs(&text);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    ctx.set_line_uv_lines(line_uvs);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario plot_lines\n");

    let values = [0.0f32, 0.5, 1.0];
    for frame in 0..2 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_pos = None;
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 60.0, y: 60.0 }),
            Some(Vec2 { x: 300.0, y: 200.0 }),
            true,
        );
        ctx.plot_lines(
            "##plot",
            &values,
            0,
            0.0,
            1.0,
            Some(Vec2 { x: 100.0, y: 50.0 }),
        );
        if frame == 1 {
            out.push_str("frame 1 lists 1\n");
            out.push_str("list 0 W\n");
            let body = dump("plot_lines", ctx.draw_list());
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `io_events` scenario: every event is queued before the first frame and trickling spreads it
/// over the following ones, dumping the state the widgets see inside each frame.
pub fn io_events_dump() -> String {
    use oxidized_imgui::{Context, Font};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_freeze.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("glyph fixture");
    let font = Font::from_pinned(&text).expect("glyph fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario io_events\n");

    {
        let io = ctx.io_mut();
        io.delta_time = 0.1;
        io.input_events.push_mouse_pos(10.0, 10.0);
        io.input_events.push_mouse_pos(20.0, 20.0);
        io.input_events.push_mouse_button(0, true);
        io.input_events.push_mouse_button(0, false);
        io.input_events.push_text('A' as u32);
        io.input_events.push_mouse_wheel(0.0, 1.5);
        io.input_events.push_mouse_wheel(0.0, 1.5);
    }

    for frame in 0..4 {
        ctx.begin_frame();
        {
            let io = ctx.io_mut();
            let (x, y) = io
                .mouse_pos
                .map(|p| (p.x, p.y))
                .unwrap_or((f32::MAX, f32::MAX));
            out.push_str(&format!(
                "frame {frame} mouse {x:.0} {y:.0} down {} wheel {:.0} chars {}\n",
                i32::from(io.mouse_down[0]),
                io.mouse_wheel,
                io.input_queue_characters.len()
            ));
        }
        ctx.begin_window_ex("W", None, None, true);
        ctx.end_window();
        ctx.end_frame();
    }
    out
}
/// The `tables_freeze` scenario: a scrolling table with one frozen row, the oracle for the freeze
/// drawing. It is not in `SCENARIOS` yet because the reference paints one more command than the port,
/// the frozen band itself; it runs from the dump binary to measure that delta.
pub fn tables_freeze_dump() -> String {
    use oxidized_imgui::{Context, Font, Vec2, WindowFlags, column_flags, table_flags};

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/tables_freeze.glyphs.txt"
    );
    let text = std::fs::read_to_string(path).expect("tables freeze fixture");
    let font = Font::from_pinned(&text).expect("font fixture");

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    let mut out = String::new();
    out.push_str(&format!(
        "header imgui {IMGUI_VERSION} {IMGUI_VERSION_NUM}\n"
    ));
    out.push_str("scenario tables_freeze\n");

    for frame in 0..7 {
        ctx.io_mut().delta_time = 0.1;
        ctx.io_mut().mouse_pos = Some(Vec2 { x: 100.0, y: 200.0 });
        ctx.io_mut().mouse_down[0] = false;
        ctx.io_mut().mouse_wheel = if frame == 1 { -3.0 } else { 0.0 };
        ctx.begin_frame();
        ctx.set_next_window_flags(
            WindowFlags::NO_MOVE | WindowFlags::NO_SCROLLBAR | WindowFlags::NO_RESIZE,
        );
        ctx.begin_window_ex(
            "S",
            Some(Vec2 { x: 40.0, y: 40.0 }),
            Some(Vec2 { x: 400.0, y: 300.0 }),
            true,
        );
        let began = ctx.begin_table(
            "T",
            2,
            table_flags::ROW_BG | table_flags::RESIZABLE | table_flags::SCROLL_Y,
            Vec2 { x: 0.0, y: 100.0 },
        );
        out.push_str(&format!("frame {frame} table begin {}\n", i32::from(began)));
        ctx.table_setup_column("A", column_flags::WIDTH_FIXED, 60.0);
        ctx.table_setup_column("B", column_flags::WIDTH_FIXED, 80.0);
        ctx.table_setup_scroll_freeze(0, 1);
        ctx.table_headers_row();
        for _row in 0..6 {
            ctx.table_next_row_min(20.0);
            ctx.table_next_column();
            ctx.text("A");
            ctx.table_next_column();
            ctx.text("B");
        }
        ctx.end_table();
        ctx.end_window();
        ctx.end_frame();
        let lists = ctx.render_lists();
        out.push_str(&format!("frame {frame} lists {}\n", lists.len()));
        for (i, (name, list)) in lists.iter().enumerate() {
            out.push_str(&format!("list {i} {name}\n"));
            let body = dump("tables_freeze", list);
            for line in body.lines().skip(2) {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The other direction: a golden file with no scenario behind it would never be compared, and
    /// would sit there looking like coverage. Only `.txt` counts, so `.gitattributes` is ignored.
    #[test]
    fn every_golden_has_a_scenario() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");
        let mut orphans = Vec::new();
        for entry in std::fs::read_dir(dir).expect("golden dir") {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("txt") {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .expect("golden stem");
            if !SCENARIOS.contains(&name) {
                orphans.push(name.to_string());
            }
        }
        assert!(
            orphans.is_empty(),
            "goldens without a scenario: {orphans:?}"
        );
    }

    #[test]
    fn every_scenario_has_a_dump() {
        for name in SCENARIOS {
            assert!(dump_for(name).is_some(), "{name}");
        }
        for name in ["prim_rect_uv", "prim_rect", "rect_filled", "line_h"] {
            let text = dump_for(name).expect(name);
            assert!(text.contains("vtx_count 4"), "{name}");
            assert!(text.contains("idx_count 6"), "{name}");
        }
        assert!(
            dump_for("window_layout")
                .expect("core")
                .contains("w0 item1 max")
        );
    }

    #[test]
    fn the_white_uv_is_the_pinned_reference_value() {
        let list = scene("prim_rect").expect("scenario");
        assert_eq!(list.white_uv, WHITE_UV);
        // 1/512 and 1/256 as f32, the values the driver prints.
        assert_eq!(WHITE_UV.x.to_bits(), 0x3a80_0000);
        assert_eq!(WHITE_UV.y.to_bits(), 0x3b80_0000);
    }

    #[test]
    fn unknown_scenario_is_none() {
        assert!(scene("nope").is_none());
    }
}
