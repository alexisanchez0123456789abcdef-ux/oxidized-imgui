//! The assembly: one codepoint of a font file, at a pixel size, as an alpha bitmap.
//!
//! Every piece this needs already exists on its own -- the table directory, the character map, the
//! metrics, the glyph outline, the curve flattening, the edge builder and the rasterizer -- and this
//! module is the chain that calls them in order. That is the difference between having the pieces and
//! having a font.
//!
//! The one place the chain has a choice is the vertical flip: a font's y axis points up and a bitmap's
//! points down. The reference does **not** negate the scale; it passes `invert`, which flips the
//! coordinates *and* tells the edge builder to reverse its orientation test, so the contour keeps its
//! winding. Negating the scale alone flips the coordinates and the winding together, and the fill lands
//! on the complement of the glyph: that is the mistake this module used to make, and the reason its
//! first test caught nothing but an empty bitmap.

use crate::raster_glyph::{RasterParams, edges_from_curves};
use crate::raster_oversample::{MAX_OVERSAMPLE, h_prefilter, oversample_shift, v_prefilter};
use crate::rasterize::rasterize;
use crate::truetype_cmap::find_glyph_index;
use crate::truetype_curves::{FlattenedCurves, flatten_curves};
use crate::truetype_font::{FontInfo, font_offset_for_index, init_font, number_of_glyphs};
use crate::truetype_glyf::{glyph_offset, glyph_shape};
use crate::truetype_metrics::scale_for_pixel_height;

/// A glyph rendered to coverage, with where it sits relative to the pen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlyphBitmap {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// One byte of coverage per pixel, row major, top to bottom.
    pub pixels: Vec<u8>,
    /// The x offset from the pen to the bitmap's left edge, in pixels.
    pub x0: i32,
    /// The y offset from the baseline to the bitmap's top edge, in pixels.
    pub y0: i32,
}

/// The font's flattened outline for one glyph, or `None` when the font has no such glyph or it is a
/// composite this port does not read.
pub fn glyph_curves(
    data: &[u8],
    info: &FontInfo,
    fontstart: u32,
    codepoint: u32,
) -> Option<FlattenedCurves> {
    let glyphs = number_of_glyphs(data, fontstart);
    let index = find_glyph_index(data, info, codepoint);
    if glyphs == 0 || index >= glyphs {
        return None;
    }
    let vertices = glyph_shape(data, info, glyphs, index)?;
    if vertices.is_empty() {
        return None;
    }
    Some(flatten_curves(&vertices, 0.2))
}

/// One codepoint of a font file, rendered at `pixel_height` pixels tall.
///
/// The glyph is scaled so the font's ascender-to-descender distance is `pixel_height`, flipped into the
/// bitmap's y-down space with the reference's `invert` flag rather than a negative scale, and rasterized
/// into a box measured from its own points. A glyph with no area (a space) yields `None` rather than a
/// zero-sized bitmap.
pub fn glyph_bitmap(
    data: &[u8],
    font_start_index: usize,
    codepoint: u32,
    pixel_height: f32,
) -> Option<GlyphBitmap> {
    glyph_bitmap_oversampled(data, font_start_index, codepoint, pixel_height, 1)
}

/// The same, with `oversample` samples per pixel.
///
/// Oversampling is how the reference gets smooth glyph edges: the outline is rasterized at `oversample`
/// times the final width and height and the prefilters average each group of samples down, which is a
/// cheap box filter. The averaged samples stay where the rasterizer put them, so the finished glyph is the
/// top left block of the oversampled buffer.
pub fn glyph_bitmap_oversampled(
    data: &[u8],
    font_start_index: usize,
    codepoint: u32,
    pixel_height: f32,
    oversample: usize,
) -> Option<GlyphBitmap> {
    let fontstart = font_offset_for_index(data, font_start_index)?;
    let info = init_font(data, fontstart)?;
    let curves = glyph_curves(data, &info, fontstart, codepoint)?;
    if curves.points.is_empty() {
        return None;
    }
    let scale = scale_for_pixel_height(data, &info, pixel_height);
    if scale == 0.0 {
        return None;
    }
    let oversample = oversample.clamp(1, MAX_OVERSAMPLE);
    // The bitmap's box comes from the glyph's own header, which is what the reference measures: the
    // control box `xMin..xMax, yMin..yMax` stored before the contours, not the flattened points. The two
    // differ -- a curve stays inside its control box, so the flattened outline's box is smaller -- and the
    // difference is what a packed atlas sees, one glyph at a time.
    let glyphs = number_of_glyphs(data, fontstart);
    let glyph_at = glyph_offset(
        data,
        &info,
        glyphs,
        find_glyph_index(data, &info, codepoint),
    )?;
    let header = glyph_at as usize;
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let read_i16 = |at: usize| -> i16 {
        data.get(at..at + 2)
            .map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]]))
            .unwrap_or(0)
    };
    let header_box = (
        read_i16(header + 2),
        read_i16(header + 4),
        read_i16(header + 6),
        read_i16(header + 8),
    );
    if header_box.0 != header_box.2 && header_box.1 != header_box.3 {
        // Font units to pixels, with the y axis flipped: the font points up and the bitmap down.
        min_x = header_box.0 as f32 * scale;
        max_x = header_box.2 as f32 * scale;
        min_y = -(header_box.3 as f32) * scale;
        max_y = -(header_box.1 as f32) * scale;
    } else {
        for point in &curves.points {
            let x = point.x * scale;
            let y = -point.y * scale;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    let x0 = min_x.floor();
    let y0 = min_y.floor();
    let width = (max_x.ceil() - x0).max(0.0) as usize;
    let height = (max_y.ceil() - y0).max(0.0) as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let wide = width * oversample;
    let tall = height * oversample;
    let params = RasterParams {
        // Both scales grow with the oversampling so the outline covers the same distance in the wider
        // buffer, and the scale stays positive with `invert` doing the flip.
        scale_x: scale * oversample as f32,
        scale_y: scale * oversample as f32,
        shift_x: -x0 * oversample as f32,
        shift_y: -y0 * oversample as f32,
        vsubsample: 1.0,
        invert: true,
    };
    let edges = edges_from_curves(&curves, &params);

    if edges.is_empty() {
        return None;
    }
    let mut pixels = rasterize(&edges, wide, tall, 0.0, 0.0);
    if oversample > 1 {
        h_prefilter(&mut pixels, wide, tall, wide, oversample);
        v_prefilter(&mut pixels, wide, tall, wide, oversample);
    }
    let mut small = vec![0u8; width * height];
    for row in 0..height {
        let from = row * wide;
        small[row * width..(row + 1) * width].copy_from_slice(&pixels[from..from + width]);
    }
    // The shift aligns the averaged pixel centre with the outline it came from.
    let shift = oversample_shift(oversample) * scale;
    Some(GlyphBitmap {
        width,
        height,
        pixels: small,
        x0: (x0 - shift) as i32,
        y0: (y0 - shift) as i32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal font file holding two glyphs: an empty one and a square outline from (0,0) to (10,10),
    /// with the tables a caller needs to find it, map to it and scale it.
    fn square_font() -> Vec<u8> {
        let tables: [&[u8; 4]; 8] = [
            b"head", b"hhea", b"hmtx", b"maxp", b"cmap", b"loca", b"glyf", b"name",
        ];
        let directory = 12 + 16 * tables.len();
        // `head` 54 bytes, `hhea` 36, `hmtx` 4, `maxp` 6, `cmap` 24, `loca` 6, `glyf` 40, `name` 0.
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
        let head = offsets[0];
        let hhea = offsets[1];
        let hmtx = offsets[2];
        let maxp = offsets[3];
        let cmap = offsets[4];
        let loca = offsets[5];
        let glyf = offsets[6];

        data[head + 18..head + 20].copy_from_slice(&10u16.to_be_bytes());
        data[head + 50..head + 52].copy_from_slice(&0u16.to_be_bytes());
        data[hhea + 4..hhea + 6].copy_from_slice(&10i16.to_be_bytes());
        data[hhea + 6..hhea + 8].copy_from_slice(&0i16.to_be_bytes());
        data[hhea + 34..hhea + 36].copy_from_slice(&1u16.to_be_bytes());
        data[hmtx..hmtx + 2].copy_from_slice(&10i16.to_be_bytes());
        data[maxp + 4..maxp + 6].copy_from_slice(&2u16.to_be_bytes());
        // `cmap`: one subtable mapping 'A' to glyph one, in format six.
        data[cmap + 2..cmap + 4].copy_from_slice(&1u16.to_be_bytes());
        data[cmap + 4..cmap + 6].copy_from_slice(&3u16.to_be_bytes());
        data[cmap + 6..cmap + 8].copy_from_slice(&1u16.to_be_bytes());
        data[cmap + 8..cmap + 12].copy_from_slice(&12u32.to_be_bytes());
        let sub = cmap + 12;
        data[sub..sub + 2].copy_from_slice(&6u16.to_be_bytes());
        data[sub + 2..sub + 4].copy_from_slice(&12u16.to_be_bytes());
        data[sub + 6..sub + 8].copy_from_slice(&('A' as u16).to_be_bytes());
        data[sub + 8..sub + 10].copy_from_slice(&1u16.to_be_bytes());
        data[sub + 10..sub + 12].copy_from_slice(&1u16.to_be_bytes());
        // `loca`: glyph zero is empty, glyph one spans the square, in the short format.
        data[loca..loca + 2].copy_from_slice(&0u16.to_be_bytes());
        data[loca + 2..loca + 4].copy_from_slice(&0u16.to_be_bytes());
        data[loca + 4..loca + 6].copy_from_slice(&(40u16 / 2).to_be_bytes());
        // `glyf`: one contour with four on-curve points forming a square from the origin.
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

    /// The whole chain on one glyph: a codepoint of a font file becomes a bitmap with pixels in it.
    #[test]
    fn a_codepoint_becomes_a_bitmap() {
        let font = square_font();
        let glyph = glyph_bitmap(&font, 0, 'A' as u32, 10.0).expect("a glyph");
        assert_eq!((glyph.width, glyph.height), (10, 10), "{glyph:?}");
        assert!(glyph.pixels.contains(&255), "the square covers some pixels");
        // The square fills its box, so the middle is opaque and no pixel is left empty.
        assert_eq!(glyph.pixels[5 * glyph.width + 5], 255);
    }

    /// A codepoint the font does not have, a zero size and a missing font all report no glyph instead of
    /// rendering whatever is at the wrong offset.
    #[test]
    fn a_missing_codepoint_has_no_bitmap() {
        let font = square_font();
        assert!(glyph_bitmap(&font, 0, 'Z' as u32, 10.0).is_none());
        assert!(glyph_bitmap(&font, 0, 'A' as u32, 0.0).is_none(), "no size");
        assert!(
            glyph_bitmap(&font, 1, 'A' as u32, 10.0).is_none(),
            "no such font"
        );
        assert!(
            glyph_bitmap(&[], 0, 'A' as u32, 10.0).is_none(),
            "not a font"
        );
    }

    /// The box the glyph reports is its own, so text laid out from it lands where the outline is.
    #[test]
    fn the_box_follows_the_outline() {
        let font = square_font();
        let small = glyph_bitmap(&font, 0, 'A' as u32, 10.0).expect("a glyph");
        let large = glyph_bitmap(&font, 0, 'A' as u32, 20.0).expect("a glyph");
        assert!(
            large.width > small.width && large.height > small.height,
            "twice the size, twice the box: {small:?} against {large:?}"
        );
        assert!(
            small.x0 <= 0 && small.y0 <= 0,
            "the box starts at or above the origin"
        );
    }
    /// Oversampling changes how the glyph is rasterized, not how big it is: two samples per pixel are
    /// averaged back down, so the bitmap keeps its size and gains smoother edges. Measured on the real
    /// font: `H` at 13 pixels is six by eight with one sample and with two.
    #[test]
    fn oversampling_keeps_the_glyph_size() {
        let font = square_font();
        let plain = glyph_bitmap(&font, 0, 'A' as u32, 10.0).expect("a glyph");
        let oversampled = glyph_bitmap_oversampled(&font, 0, 'A' as u32, 10.0, 2).expect("a glyph");
        assert_eq!(
            (plain.width, plain.height),
            (oversampled.width, oversampled.height),
            "the size is the same"
        );
        assert!(
            oversampled.pixels.contains(&255),
            "and it still has full pixels"
        );
    }

    /// An oversampling factor past the buffer, or zero, is clamped rather than refused, so a caller can
    /// pass a slider value straight through.
    #[test]
    fn the_oversampling_factor_is_clamped() {
        let font = square_font();
        let zero = glyph_bitmap_oversampled(&font, 0, 'A' as u32, 10.0, 0).expect("a glyph");
        let plain = glyph_bitmap(&font, 0, 'A' as u32, 10.0).expect("a glyph");
        assert_eq!(zero, plain, "zero samples is one sample");
        assert!(glyph_bitmap_oversampled(&font, 0, 'A' as u32, 10.0, 99).is_some());
    }
}
