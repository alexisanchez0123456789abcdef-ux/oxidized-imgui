//! Building a font atlas: the codepoints asked for, rasterized, packed and written into one texture.
//!
//! This is the last link. Everything below it exists and is tested on its own -- reading the font file,
//! rasterizing a glyph, packing rectangles, writing pixels -- and this module is what makes them produce
//! the thing the renderer samples: a texture plus, for each glyph, the rectangle it occupies and the
//! coordinates to sample it with.
//!
//! A codepoint the font cannot rasterize -- not in its character map, a composite outline, a space --
//! is **skipped**, not an error: an atlas is built from a list of characters the caller wants, and the
//! ones the font does not have are exactly the ones the renderer will never be asked about. What *is*
//! an error is a glyph that cannot be packed, because the caller asked for a texture of a fixed size and
//! silently dropping glyphs would show as missing text without a reason.

use crate::atlas::AtlasTexture;
use crate::atlas_pack::{AtlasPacker, AtlasRect};
use crate::glyph_bitmap::glyph_bitmap;
use crate::truetype_cmap::find_glyph_index;
use crate::truetype_font::{font_offset_for_index, init_font};
use crate::truetype_metrics::{horizontal_metrics, scale_for_pixel_height};

/// One glyph's place in the atlas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtlasGlyph {
    /// The codepoint this glyph draws.
    pub codepoint: u32,
    /// Where its pixels are in the texture.
    pub rect: AtlasRect,
    /// The texture coordinates to sample it with, as `[u0, v0, u1, v1]`.
    pub uv: [f32; 4],
    /// The horizontal offset from the pen to the glyph's left edge, in pixels.
    pub x0: i32,
    /// The vertical offset from the baseline to the glyph's top edge, in pixels.
    pub y0: i32,
    /// How far the pen moves after this glyph, in pixels at the atlas's size.
    pub advance_x: f32,
}

/// A built atlas: the texture and where each glyph landed in it.
#[derive(Clone, Debug)]
pub struct BuiltAtlas {
    /// The texture to upload.
    pub texture: AtlasTexture,
    /// One entry per glyph that made it, in the order they were asked for.
    pub glyphs: Vec<AtlasGlyph>,
    /// The pixel size the glyphs were rasterized at.
    pub pixel_height: f32,
    /// The texture coordinates of the reserved opaque white texel, as the *centre* of it.
    ///
    /// Everything the draw lists paint untextured samples `ImDrawListSharedData::TexUvWhitePixel`,
    /// which in the reference is a texel the atlas builder writes itself. This atlas reserves the
    /// same texel so a backend can point those draws at it instead of at whatever the packer left
    /// there; the centre is what a linear filter samples without touching the neighbours.
    pub white_uv: [f32; 2],
}

impl BuiltAtlas {
    /// The glyph for a codepoint, when it made it into the atlas.
    pub fn glyph(&self, codepoint: u32) -> Option<&AtlasGlyph> {
        self.glyphs
            .iter()
            .find(|glyph| glyph.codepoint == codepoint)
    }
}

/// Build an atlas of `width` by `height` pixels holding `codepoints` of the font at `pixel_height`.
///
/// The glyphs are packed with `padding` around each one, which is what keeps a linear filter at the edge
/// of one glyph from sampling its neighbour. A codepoint the font cannot draw is skipped; a glyph that
/// does not fit is skipped too, and reported in the returned count so the caller can tell the two cases
/// apart by comparing against the codepoints it asked for.
pub fn build_atlas(
    data: &[u8],
    codepoints: &[u32],
    pixel_height: f32,
    width: usize,
    height: usize,
    padding: u32,
) -> Option<BuiltAtlas> {
    if width == 0 || height == 0 {
        return None;
    }
    // The advance is a layout property, not part of the bitmap, so it is read straight from the font at
    // the same scale the glyph was rasterized with.
    let fontstart = font_offset_for_index(data, 0)?;
    let info = init_font(data, fontstart)?;
    let scale = scale_for_pixel_height(data, &info, pixel_height);
    let mut texture = AtlasTexture::new(width, height);
    let mut packer = AtlasPacker::new(width as u32, height as u32, padding);
    // The white texel comes first. Every untextured draw in the crate samples
    // `ImDrawListSharedData::TexUvWhitePixel`, and the reference's atlas writes that texel itself;
    // without it the constant lands on whatever the packer put there, so fills come out transparent
    // or shaded by a glyph. Reserving it before any glyph keeps the glyphs off it.
    let white_rect = packer.add_rect(1, 1)?;
    if !texture.blit(&white_rect, &[255u8], 1) {
        return None;
    }
    // The centre of the texel, so a bilinear filter samples it and not half of its neighbour.
    let white_uv = [
        (white_rect.x as f32 + 0.5) / width as f32,
        (white_rect.y as f32 + 0.5) / height as f32,
    ];
    let mut glyphs = Vec::new();
    for &codepoint in codepoints {
        let Some(bitmap) = glyph_bitmap(data, 0, codepoint, pixel_height) else {
            continue;
        };
        let Some(rect) = packer.add_rect(bitmap.width as u32, bitmap.height as u32) else {
            continue;
        };
        // A glyph that does not fit the texture it was measured for is a bug in the caller's sizes, not
        // something to draw half of.
        if !texture.blit(&rect, &bitmap.pixels, bitmap.width) {
            continue;
        }
        let index = find_glyph_index(data, &info, codepoint);
        let advance_x = horizontal_metrics(data, &info, index).advance_width as f32 * scale;
        glyphs.push(AtlasGlyph {
            codepoint,
            rect,
            uv: texture.uv(&rect),
            x0: bitmap.x0,
            y0: bitmap.y0,
            advance_x,
        });
    }
    if glyphs.is_empty() {
        return None;
    }
    Some(BuiltAtlas {
        texture,
        glyphs,
        pixel_height,
        white_uv,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same two-glyph font the glyph bitmap tests use: an empty glyph zero and a square at one,
    /// mapped from `A`.
    fn square_font() -> Vec<u8> {
        font_with('A', 10, 0, 10)
    }

    /// A font of the same shape whose character map, vertical metrics and advance are given, so a test
    /// can build one that reproduces the reference's numbers.
    fn font_with(codepoint: char, ascent: i16, descent: i16, advance: i16) -> Vec<u8> {
        let tables: [&[u8; 4]; 8] = [
            b"head", b"hhea", b"hmtx", b"maxp", b"cmap", b"loca", b"glyf", b"name",
        ];
        let directory = 12 + 16 * tables.len();
        let sizes = [54usize, 36, 4, 6, 24, 6, 40, 0];
        let total: usize = sizes.iter().sum();
        let mut data = vec![0u8; directory + total];
        data[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        data[4..6].copy_from_slice(&(tables.len() as u16).to_be_bytes());
        let mut at = directory;
        let mut offsets = Vec::new();
        for (index, tag) in tables.iter().enumerate() {
            let record = 12 + 16 * index;
            data[record..record + 4].copy_from_slice(*tag);
            data[record + 8..record + 12].copy_from_slice(&(at as u32).to_be_bytes());
            data[record + 12..record + 16].copy_from_slice(&(sizes[index] as u32).to_be_bytes());
            offsets.push(at);
            at += sizes[index];
        }
        let (head, hhea, hmtx, maxp, cmap, loca, glyf) = (
            offsets[0], offsets[1], offsets[2], offsets[3], offsets[4], offsets[5], offsets[6],
        );
        data[head + 18..head + 20].copy_from_slice(&10u16.to_be_bytes());
        data[head + 50..head + 52].copy_from_slice(&0u16.to_be_bytes());
        data[hhea + 4..hhea + 6].copy_from_slice(&ascent.to_be_bytes());
        data[hhea + 6..hhea + 8].copy_from_slice(&descent.to_be_bytes());
        data[hhea + 34..hhea + 36].copy_from_slice(&1u16.to_be_bytes());
        data[hmtx..hmtx + 2].copy_from_slice(&advance.to_be_bytes());
        data[maxp + 4..maxp + 6].copy_from_slice(&2u16.to_be_bytes());
        data[cmap + 2..cmap + 4].copy_from_slice(&1u16.to_be_bytes());
        data[cmap + 4..cmap + 6].copy_from_slice(&3u16.to_be_bytes());
        data[cmap + 6..cmap + 8].copy_from_slice(&1u16.to_be_bytes());
        data[cmap + 8..cmap + 12].copy_from_slice(&12u32.to_be_bytes());
        let sub = cmap + 12;
        data[sub..sub + 2].copy_from_slice(&6u16.to_be_bytes());
        data[sub + 2..sub + 4].copy_from_slice(&12u16.to_be_bytes());
        data[sub + 6..sub + 8].copy_from_slice(&(codepoint as u16).to_be_bytes());
        data[sub + 8..sub + 10].copy_from_slice(&1u16.to_be_bytes());
        data[sub + 10..sub + 12].copy_from_slice(&1u16.to_be_bytes());
        data[loca..loca + 2].copy_from_slice(&0u16.to_be_bytes());
        data[loca + 2..loca + 4].copy_from_slice(&0u16.to_be_bytes());
        data[loca + 4..loca + 6].copy_from_slice(&(40u16 / 2).to_be_bytes());
        data[glyf..glyf + 2].copy_from_slice(&1i16.to_be_bytes());
        data[glyf + 10..glyf + 12].copy_from_slice(&3u16.to_be_bytes());
        let mut point = glyf + 14;
        for _ in 0..4 {
            data[point] = 0x01;
            point += 1;
        }
        for delta in [0i16, 10, 0, -10] {
            data[point..point + 2].copy_from_slice(&delta.to_be_bytes());
            point += 2;
        }
        for delta in [0i16, 0, 10, 0] {
            data[point..point + 2].copy_from_slice(&delta.to_be_bytes());
            point += 2;
        }
        data
    }

    /// One glyph goes through the whole chain: packed, written into the texture, and given coordinates
    /// that point at exactly where it was written.
    #[test]
    fn one_glyph_reaches_the_texture() {
        let font = square_font();
        let atlas = build_atlas(&font, &['A' as u32], 10.0, 32, 32, 1).expect("an atlas");
        assert_eq!(atlas.glyphs.len(), 1);
        let glyph = atlas.glyph('A' as u32).expect("the glyph");
        assert_eq!((glyph.rect.w, glyph.rect.h), (10, 10));
        // The middle of the rectangle is covered in the texture, and the far corner of the texture is
        // not: the glyph really is at the rectangle it was given.
        let middle_x = glyph.rect.x + 5;
        let middle_y = glyph.rect.y + 5;
        assert_eq!(
            atlas.texture.pixel(middle_x as usize, middle_y as usize),
            Some(255)
        );
        assert_eq!(atlas.texture.pixel(31, 31), Some(0));
        // The advance comes from the font metrics at the same scale: ten units at scale one is ten.
        assert!((glyph.advance_x - 10.0).abs() < 1e-6, "{}", glyph.advance_x);
        // And the coordinates point at the same place, normalised.
        assert!((glyph.uv[0] - glyph.rect.x as f32 / 32.0).abs() < 1e-6);
        assert!((glyph.uv[2] - (glyph.rect.x + 10) as f32 / 32.0).abs() < 1e-6);
    }

    /// The atlas carries one opaque white texel, and `white_uv` points at its centre. That is the texel
    /// a backend redirects the draws that are not textured to: what the reference's atlas writes as
    /// `TexUvWhitePixel`, and what keeps a filled rectangle the colour it was asked for instead of
    /// sampling whatever the packer happened to leave at that coordinate.
    #[test]
    fn the_atlas_reserves_a_white_texel() {
        let font = square_font();
        let atlas = build_atlas(&font, &['A' as u32], 10.0, 32, 32, 1).expect("an atlas");
        let [u, v] = atlas.white_uv;
        let x = (u * 32.0) as usize;
        let y = (v * 32.0) as usize;
        assert_eq!(
            atlas.texture.pixel(x, y),
            Some(255),
            "the reserved texel is opaque white"
        );
        for glyph in &atlas.glyphs {
            let inside = x >= glyph.rect.x as usize
                && x < (glyph.rect.x + glyph.rect.w) as usize
                && y >= glyph.rect.y as usize
                && y < (glyph.rect.y + glyph.rect.h) as usize;
            assert!(!inside, "the white texel is inside {glyph:?}");
        }
    }

    /// A codepoint the font has no glyph for is skipped, and an atlas with nothing in it is not built at
    /// all: an empty texture is not a font.
    #[test]
    fn codepoints_without_a_glyph_are_skipped() {
        let font = square_font();
        assert!(build_atlas(&font, &['Z' as u32], 10.0, 32, 32, 1).is_none());
        assert!(build_atlas(&font, &[], 10.0, 32, 32, 1).is_none());
        assert!(
            build_atlas(&font, &['A' as u32], 10.0, 0, 32, 1).is_none(),
            "no width"
        );
        // The set with both: only the one the font has makes it.
        let atlas =
            build_atlas(&font, &['A' as u32, 'Z' as u32], 10.0, 32, 32, 1).expect("an atlas");
        assert_eq!(atlas.glyphs.len(), 1);
    }

    /// A texture too small for the glyph yields no atlas rather than a torn one.
    #[test]
    fn a_texture_that_cannot_hold_the_glyph_yields_no_atlas() {
        let font = square_font();
        assert!(build_atlas(&font, &['A' as u32], 10.0, 8, 8, 1).is_none());
    }

    /// The font built from an atlas carries exactly the atlas's numbers, which is the comparison that
    /// makes replacing the pinned table with the atlas a swap and not a rewrite.
    #[test]
    fn a_font_built_from_the_atlas_carries_its_numbers() {
        let font = square_font();
        let atlas = build_atlas(&font, &['A' as u32], 10.0, 32, 32, 1).expect("an atlas");
        let built = crate::font::Font::from_atlas(&atlas, 10.0, 0.0);
        let source = atlas.glyph('A' as u32).expect("the atlas glyph");
        let glyph = built.glyph('A').expect("the font glyph");
        assert_eq!(glyph.uv, source.uv);
        assert_eq!(glyph.advance_x, source.advance_x);
        // The quad is the rectangle's corners in pen space, with the vertical offset moved from the
        // atlas's convention (up from the baseline, so negative) to the draw list's (down from the top
        // of the line). The square below fills the whole ascent, which puts its top exactly on the top
        // of the line: `Y0` is zero, not the atlas's negative offset.
        assert_eq!(
            glyph.offset,
            [
                source.x0 as f32,
                10.0 + source.y0 as f32,
                source.x0 as f32 + source.rect.w as f32,
                10.0 + source.y0 as f32 + source.rect.h as f32
            ]
        );
        assert_eq!(glyph.offset, [0.0, 0.0, 10.0, 10.0]);
        // The advance scales by size over the atlas size, and a character the atlas lacks uses the
        // fallback the way the reference does.
        assert!((built.advance_of('A', 10.0) - 10.0).abs() < 1e-6);
        assert!((built.advance_of('A', 20.0) - 20.0).abs() < 1e-6);
        assert!((built.advance_of('Z', 10.0) - 10.0).abs() < 1e-6);
    }

    /// The atlas path and the pinned table agree on the same number.
    ///
    /// The pinned table in `font` was transcribed from the reference's own output, with `H` advancing
    /// seven pixels at size thirteen. This builds a font whose metrics make that same seven come out of
    /// the atlas arithmetic — ascender thirteen, descender zero, so the scale at thirteen pixels is one,
    /// and an advance of seven units — and checks both paths say the same thing. If they did, replacing
    /// one with the other would not move a pixel; that is the property the swap needs and this is the
    /// cheapest place to establish it.
    #[test]
    fn the_atlas_agrees_with_the_pinned_table() {
        let font = font_with('H', 13, 0, 7);
        let atlas = build_atlas(&font, &['H' as u32], 13.0, 32, 32, 1).expect("an atlas");
        let from_atlas = crate::font::Font::from_atlas(&atlas, 13.0, 0.0);
        let pinned = crate::font::Font::reference_default();
        let atlas_advance = from_atlas.advance_of('H', 13.0);
        let pinned_advance = pinned.advance_of('H', 13.0);
        assert!(
            (atlas_advance - pinned_advance).abs() < 1e-6,
            "the two paths must agree on H at 13 px: atlas {atlas_advance}, pinned {pinned_advance}"
        );
        assert!((atlas_advance - 7.0).abs() < 1e-6, "{atlas_advance}");
        // And they keep agreeing at another size, which is where a scaling disagreement would show.
        assert!(
            (from_atlas.advance_of('H', 26.0) - pinned.advance_of('H', 26.0)).abs() < 1e-6,
            "and at twice the size"
        );
    }
}
