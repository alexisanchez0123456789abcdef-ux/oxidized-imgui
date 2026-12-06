//! Glyph bitmaps against the reference's own rasterizer.
//!
//! `glyph_bitmaps.txt` is the output of `rust/tools/ranges/stb_glyph_probe.cpp`: the bitmaps
//! `stbtt_MakeGlyphBitmapSubpixel` produces for a handful of glyphs of `ProggyClean.ttf` at
//! `stbtt_ScaleForPixelHeight(13)`, baked into the box `stbtt_GetGlyphBitmapBoxSubpixel` reports.
//!
//! This is the test that was missing when the running window showed a zero that read as an eight: every
//! glyph came out about a pixel bolder than the reference's, and comparing finished bitmaps is how that
//! was eventually pinned down to the scanline walk.

use oxidized_imgui::glyph_bitmap::glyph_bitmap;

/// The default font, as the repository ships it.
const PROGGY_CLEAN: &[u8] = include_bytes!("../../../../misc/fonts/ProggyClean.ttf");

/// What the reference printed.
const GOLDEN: &str = include_str!("glyph_bitmaps.txt");

fn run() -> String {
    let mut out = String::new();
    for line in GOLDEN.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.first() != Some(&"glyph") {
            continue;
        }
        let ch = parts[1].chars().next().expect("a glyph");
        let bitmap = glyph_bitmap(PROGGY_CLEAN, 0, ch as u32, 13.0).expect("a bitmap");
        out.push_str(&format!("glyph {ch} {} {}\n", bitmap.width, bitmap.height));
        for y in 0..bitmap.height {
            for x in 0..bitmap.width {
                out.push_str(&format!("{:02x}", bitmap.pixels[y * bitmap.width + x]));
            }
            out.push('\n');
        }
    }
    out
}

#[test]
fn the_glyph_bitmaps_match_the_reference() {
    let produced = run();
    let expected = GOLDEN.replace("\r\n", "\n");
    if produced != expected {
        let produced_lines: Vec<&str> = produced.lines().collect();
        let expected_lines: Vec<&str> = expected.lines().collect();
        for (index, (mine, reference)) in
            produced_lines.iter().zip(expected_lines.iter()).enumerate()
        {
            if mine != reference {
                panic!("line {index} differs\n  port      {mine}\n  reference {reference}");
            }
        }
        panic!(
            "the dumps have different lengths: port {}, reference {}",
            produced_lines.len(),
            expected_lines.len()
        );
    }
}
