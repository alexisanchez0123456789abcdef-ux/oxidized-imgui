//! A font built from an atlas publishes that atlas' opaque white texel, and installing it tells the draw
//! list where to sample for every untextured fill. Without that the fills take whatever texel the default
//! happens to point at, which in a hand-built atlas can be a glyph's pixel.

use oxidized_imgui::font_atlas::build_atlas;
use oxidized_imgui::{Context, Font};

#[test]
fn a_font_from_an_atlas_moves_the_draw_lists_white_texel() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../misc/fonts/ProggyClean.ttf"
    );
    let Ok(ttf) = std::fs::read(path) else {
        return; // the font ships with the repository; without it there is nothing to check
    };
    let codepoints: Vec<u32> = (32u32..127).collect();
    let Some(atlas) = build_atlas(&ttf, &codepoints, 13.0, 512, 512, 1) else {
        return;
    };
    let font = Font::from_atlas(&atlas, 13.0, -2.0);
    let published = font.white_uv.expect("the atlas knows its white texel");
    assert!(
        (published.x - atlas.white_uv[0]).abs() < 1e-6
            && (published.y - atlas.white_uv[1]).abs() < 1e-6
    );

    let mut ctx = Context::new();
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    let before = ctx.draw_list_mut().white_uv;
    ctx.set_font_for_drawing(font);
    let after = ctx.draw_list_mut().white_uv;
    assert_eq!((after.x, after.y), (published.x, published.y));
    assert_ne!(
        (before.x, before.y),
        (after.x, after.y),
        "the default was already right, so this test proves nothing"
    );
}
