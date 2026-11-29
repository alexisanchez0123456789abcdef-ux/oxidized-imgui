//! `ImFontAtlasGetMouseCursorTexData`: the cursor sprites the atlas carries and the UVs that point at
//! them (`imgui_draw.cpp`). The table is the reference's, one entry per `ImGuiMouseCursor`.
//!
//! Each entry keeps three pairs: where the sprite starts inside the cursor block, its size, and the
//! hotspot offset the application applies.

/// `ImGuiMouseCursor_COUNT`: the number of cursors the table covers.
pub const CURSOR_COUNT: usize = 11;

/// One entry of the cursor sprite table: where the sprite starts, its size and the hotspot offset.
pub type CursorEntry = ((i32, i32), (i32, i32), (i32, i32));

/// `(position, size, offset)` for each cursor, in `ImGuiMouseCursor` order.
pub const CURSOR_DATA: [CursorEntry; CURSOR_COUNT] = [
    ((0, 3), (12, 19), (0, 0)),    // Arrow
    ((13, 0), (7, 16), (1, 8)),    // TextInput
    ((31, 0), (23, 23), (11, 11)), // ResizeAll
    ((21, 0), (9, 23), (4, 11)),   // ResizeNS
    ((55, 18), (23, 9), (11, 4)),  // ResizeEW
    ((73, 0), (17, 17), (8, 8)),   // ResizeNESW
    ((55, 0), (17, 17), (8, 8)),   // ResizeNWSE
    ((91, 0), (17, 22), (5, 0)),   // Hand
    ((0, 3), (12, 19), (0, 0)),    // Wait: the arrow, drawn specially
    ((0, 3), (12, 19), (0, 0)),    // Progress: the arrow, drawn specially
    ((109, 0), (13, 15), (6, 7)),  // NotAllowed
];

/// `FONT_ATLAS_DEFAULT_TEX_DATA_W`: how wide the cursor block is, which is what separates the border
/// sprite from the fill sprite of the same cursor.
pub const DEFAULT_TEX_DATA_W: i32 = 128;

/// What `ImFontAtlasGetMouseCursorTexData` returns for one cursor.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MouseCursorTexData {
    pub size: (f32, f32),
    pub offset: (f32, f32),
    pub uv_border: [(f32, f32); 2],
    pub uv_fill: [(f32, f32); 2],
}

/// `ImFontAtlasGetMouseCursorTexData`: the UVs of the border and fill sprites of one cursor, given the
/// block origin (`x`, `y`) where the atlas packed it and the atlas' UV scale.
pub fn mouse_cursor_tex_data(
    cursor: usize,
    rect_origin: (f32, f32),
    uv_scale: (f32, f32),
) -> Option<MouseCursorTexData> {
    if cursor == 0 || cursor >= CURSOR_COUNT {
        return None;
    }
    let (pos, size, offset) = CURSOR_DATA[cursor];
    let mut pos = (rect_origin.0 + pos.0 as f32, rect_origin.1 + pos.1 as f32);
    let size = (size.0 as f32, size.1 as f32);
    let uv_border = [
        (pos.0 * uv_scale.0, pos.1 * uv_scale.1),
        ((pos.0 + size.0) * uv_scale.0, (pos.1 + size.1) * uv_scale.1),
    ];
    // The fill sprite of the same cursor sits one block to the right.
    pos.0 += DEFAULT_TEX_DATA_W as f32 + 1.0;
    let uv_fill = [
        (pos.0 * uv_scale.0, pos.1 * uv_scale.1),
        ((pos.0 + size.0) * uv_scale.0, (pos.1 + size.1) * uv_scale.1),
    ];
    Some(MouseCursorTexData {
        size,
        offset: (offset.0 as f32, offset.1 as f32),
        uv_border,
        uv_fill,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_uvs_match_the_reference() {
        let mut port = String::new();
        for (n, (pos, size, offset)) in CURSOR_DATA.iter().enumerate() {
            port.push_str(&format!(
                "cursor {n} pos {} {} size {} {} offset {} {}\n",
                pos.0, pos.1, size.0, size.1, offset.0, offset.1
            ));
        }
        // The UVs for a block packed at (10, 20) in a 256x256 atlas.
        let scale = (1.0 / 256.0, 1.0 / 256.0);
        for n in 1..CURSOR_COUNT {
            let data = mouse_cursor_tex_data(n, (10.0, 20.0), scale).expect("cursor");
            port.push_str(&format!(
                "uv {n} border {:.4} {:.4} {:.4} {:.4} fill {:.4} {:.4} {:.4} {:.4}\n",
                data.uv_border[0].0,
                data.uv_border[0].1,
                data.uv_border[1].0,
                data.uv_border[1].1,
                data.uv_fill[0].0,
                data.uv_fill[0].1,
                data.uv_fill[1].0,
                data.uv_fill[1].1
            ));
        }
        let golden = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/mouse_cursors.txt"
        ))
        .expect("mouse cursor golden");
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(
            port, golden,
            "the cursor table and its UVs must match the reference"
        );
    }
}
