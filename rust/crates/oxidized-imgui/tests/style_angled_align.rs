//! `ImGuiStyle::TableAngledHeadersTextAlign` is in, with the reference's default, because the angled
//! header row reads it and the crate's `Style` did not have the field.

use oxidized_imgui::{Context, Vec2};

#[test]
fn the_angled_header_alignment_starts_where_the_reference_puts_it() {
    let ctx = Context::new();
    // `imgui.cpp`: TableAngledHeadersTextAlign = ImVec2(0.5f, 0.0f).
    assert_eq!(
        ctx.style().table_angled_headers_text_align,
        Vec2 { x: 0.5, y: 0.0 }
    );
    let mut ctx = ctx;
    ctx.style_mut().table_angled_headers_text_align = Vec2 { x: 0.0, y: 1.0 };
    assert_eq!(
        ctx.style().table_angled_headers_text_align,
        Vec2 { x: 0.0, y: 1.0 }
    );
}
