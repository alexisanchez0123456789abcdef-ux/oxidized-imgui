//! A real font file, end to end: `misc/fonts/ProggyClean.ttf`, the font ImGui's default comes from.
//!
//! The unit tests build synthetic fonts because a fixture has to be readable; this one uses the actual
//! file, which is what makes the claim "a font becomes an atlas" mean something. It also closes the
//! loop with the pinned table: the table in `font` was transcribed from the reference's own output, and
//! it says `H` advances seven pixels at size thirteen. If the atlas built from this file at that size
//! says the same thing, then the port's numbers and the reference's numbers agree on a real font.

use oxidized_imgui::font::Font;
use oxidized_imgui::font_atlas::build_atlas;

/// The default font, as the repository ships it.
const PROGGY_CLEAN: &[u8] = include_bytes!("../../../../misc/fonts/ProggyClean.ttf");

/// The atlas built from the real font agrees with the pinned table on the advance of `H` at 13 pixels.
#[test]
fn the_real_font_reproduces_the_pinned_advance() {
    let atlas = build_atlas(PROGGY_CLEAN, &['H' as u32], 13.0, 256, 256, 1)
        .expect("an atlas from ProggyClean.ttf");
    let glyph = atlas.glyph('H' as u32).expect("the H glyph");
    assert!(glyph.rect.w > 0 && glyph.rect.h > 0, "{glyph:?}");
    assert!(
        atlas.texture.pixels().iter().any(|&pixel| pixel > 0),
        "the glyph left ink in the texture"
    );

    let built = Font::from_atlas(&atlas, 13.0, -3.0);
    let pinned = Font::reference_default();
    let from_atlas = built.advance_of('H', 13.0);
    let from_table = pinned.advance_of('H', 13.0);
    assert!(
        (from_atlas - from_table).abs() < 1e-6,
        "a real font must reproduce the pinned advance: atlas {from_atlas}, table {from_table}"
    );
    assert!(
        (from_atlas - 7.0).abs() < 1e-6,
        "and the reference's own number is seven: {from_atlas}"
    );
}

/// The same font at twice the size advances twice as far, which is the scaling rule holding on real
/// data and not only on a fixture.
#[test]
fn the_real_font_scales() {
    let small = build_atlas(PROGGY_CLEAN, &['H' as u32], 13.0, 256, 256, 1).expect("atlas");
    let large = build_atlas(PROGGY_CLEAN, &['H' as u32], 26.0, 256, 256, 1).expect("atlas");
    let small_font = Font::from_atlas(&small, 13.0, -3.0);
    let large_font = Font::from_atlas(&large, 26.0, -6.0);
    let small_advance = small_font.advance_of('H', 13.0);
    let large_advance = large_font.advance_of('H', 26.0);
    assert!(
        (large_advance - small_advance * 2.0).abs() < 0.5,
        "twice the size, twice the advance: {small_advance} against {large_advance}"
    );
    assert!(
        large.glyphs[0].rect.h > small.glyphs[0].rect.h,
        "and a taller bitmap"
    );
}

/// Several characters of the real font pack into one texture without touching each other, and each one
/// keeps its own advance.
#[test]
fn several_real_glyphs_share_the_atlas() {
    let codepoints: Vec<u32> = "Hello, world!".chars().map(|c| c as u32).collect();
    let atlas = build_atlas(PROGGY_CLEAN, &codepoints, 13.0, 512, 512, 1).expect("an atlas");
    assert!(
        atlas.glyphs.len() >= 10,
        "most of the string made it: {}",
        atlas.glyphs.len()
    );
    for (index, a) in atlas.glyphs.iter().enumerate() {
        for b in atlas.glyphs.iter().skip(index + 1) {
            if a.codepoint == b.codepoint {
                continue;
            }
            let apart = a.rect.x + a.rect.w <= b.rect.x
                || b.rect.x + b.rect.w <= a.rect.x
                || a.rect.y + a.rect.h <= b.rect.y
                || b.rect.y + b.rect.h <= a.rect.y;
            assert!(apart, "{:?} overlaps {:?}", a.rect, b.rect);
        }
        assert!(a.advance_x > 0.0, "every glyph advances: {a:?}");
    }
}
