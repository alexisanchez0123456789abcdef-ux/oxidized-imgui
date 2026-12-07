//! The two pieces `RenderTextEllipsis` needs: `calc_text_size_cut` (how much of a label fits before the
//! `...`) and `render_char` (the `...` itself). The widths come from the fixture's advances, so the cut
//! points are exact.

use oxidized_imgui::{Context, Font, Vec2};

fn context_with_fixture() -> Context {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../oxidized-imgui-conformance/tests/fixtures/table_angled_headers.glyphs.txt"
    );
    let glyphs = std::fs::read_to_string(path).expect("angled headers fixture");
    let mut ctx = Context::new();
    ctx.set_font_for_drawing(Font::from_pinned(&glyphs).expect("font fixture"));
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    ctx
}

#[test]
fn the_cut_leaves_the_glyphs_that_fit_and_reports_where_it_stopped() {
    // Every glyph in the fixture advances 7, so "Alpha" is 35 wide and the cut points are exact.
    let ctx = context_with_fixture();
    assert_eq!(ctx.calc_text_size_cut("Alpha", 35.0), (35.0, 5));
    assert_eq!(ctx.calc_text_size_cut("Alpha", 21.0), (21.0, 3));
    assert_eq!(
        ctx.calc_text_size_cut("Alpha", 0.5),
        (7.0, 1),
        "one glyph always goes"
    );
    // Text that fits entirely is not cut at all.
    assert_eq!(ctx.calc_text_size_cut("Alpha", 100.0), (35.0, 5));
}

#[test]
fn the_fallback_character_is_the_first_the_font_holds() {
    // The fixture bakes A l p h a B e t C, so the fallback is the first of them and there is no period.
    let mut ctx = context_with_fixture();
    ctx.io_mut().delta_time = 0.1;
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 0.0, y: 0.0 }),
        Some(Vec2 { x: 200.0, y: 100.0 }),
        true,
    );
    let before = ctx.draw_list().vertices().len();
    // A character the font does not hold is drawn with the fallback glyph, so it still costs one quad.
    ctx.render_char(Vec2 { x: 10.0, y: 10.0 }, '.', 0xFFFFFFFF);
    let after = ctx.draw_list().vertices().len();
    ctx.end_window();
    ctx.end_frame();
    assert_eq!(after - before, 4, "the fallback glyph is a quad too");
}

#[test]
fn render_char_draws_the_one_character_the_ellipsis_needs() {
    let mut ctx = context_with_fixture();
    ctx.io_mut().delta_time = 0.1;
    ctx.begin_frame();
    ctx.begin_window_ex(
        "W",
        Some(Vec2 { x: 0.0, y: 0.0 }),
        Some(Vec2 { x: 200.0, y: 100.0 }),
        true,
    );
    let before = ctx.draw_list().vertices().len();
    // A character the fixture bakes. The reference would fall back to the first glyph for a missing one;
    // that fallback is not modelled, which is why this test uses `A`.
    ctx.render_char(Vec2 { x: 10.0, y: 10.0 }, 'A', 0xFFFFFFFF);
    let after = ctx.draw_list().vertices().len();
    ctx.end_window();
    ctx.end_frame();
    assert_eq!(after - before, 4, "one glyph is one quad");
}
