//! Oxidized ImGui: an implementation of ImGui in Rust, compatible with Dear ImGui.
//!
//! # Status
//!
//! Pre-alpha. What exists today is the smallest slice that can be checked against the reference:
//!
//! - [`id`] — `ImHashStr`/`ImHashData`, bit-identical to `imgui.cpp` (CRC32c, `###` resets the
//!   seed). Verified against values printed by the C++ reference.
//! - [`draw_list`] — `ImDrawVert`/`ImDrawCmd`/`TexRef` with the same layout the C++ compiler
//!   produces (sizes and offsets pinned by tests).
//! - [`context`] — frame counting and the identifier stack (`get_id`, `push_id`, `pop_id`).
//!
//! Geometry generation is provisional; matching the reference's draw lists is roadmap M1.
//!
//! # Compatibility contract
//!
//! The C++ tree in this repository is the specification. A piece of this crate is "compatible"
//! only when a test proves it against that tree: `rust/tools/oracle` builds the reference and
//! prints what it does, and the tests here assert against those numbers.

#![forbid(unsafe_op_in_unsafe_fn)]
#![warn(missing_debug_implementations)]

pub mod atlas;
pub mod atlas_pack;
pub mod compat;
pub mod context;
pub mod debug_log;
pub mod draw_list;
pub mod draw_list_splitter;
pub mod font;
pub mod font_atlas;
pub mod font_defaults;
pub mod glyph_bitmap;
pub mod glyph_range_tables;
pub mod glyph_range_tables_big;
pub mod glyph_ranges;
pub mod id;
pub mod input_text;
pub mod io;
pub mod io_events;
pub mod key_names;
pub mod key_owner;
pub mod list_clipper;
pub mod menu_columns;
pub mod mouse_cursors;
pub mod raster_coverage;
pub mod raster_glyph;
pub mod raster_oversample;
pub mod raster_scanline;
pub mod rasterize;
pub mod rect_ops;
pub mod rect_pack;
pub mod render_cpu;
pub mod render_data;
pub mod render_png;
pub mod render_walk;
pub mod storage;
pub mod style;
pub mod style_colors;
pub mod tables;
pub mod text_encoding;
pub mod text_filter;
pub mod text_format;
pub mod text_index;
pub mod truetype_cmap;
pub mod truetype_curves;
pub mod truetype_font;
pub mod truetype_glyf;
pub mod truetype_metrics;

/// Matches `IMGUI_VERSION` in `imgui.h` of the reference this crate is checked against.
pub const IMGUI_VERSION: &str = "1.93.1";

/// Matches `IMGUI_VERSION_NUM`.
pub const IMGUI_VERSION_NUM: u32 = 19310;

pub use context::{Context, Window, WindowFlags};
pub use draw_list::{
    DrawCmd, DrawList, DrawVert, ImDrawIdx, TexRef, Vec2, draw_flags, path_bezier_cubic_to,
};
pub use font::{Font, Glyph};
pub use id::{ImGuiID, hash_data, hash_str, hash_str_utf8};
pub use input_text::InputTextState;
pub use io::{Io, Key, KeyData};
pub use menu_columns::MenuColumns;
pub use style::{Col, Style};
pub use tables::{Table, TableColumn, column_flags, table_flags};
