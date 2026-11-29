//! `imstb_truetype.h`: the font's numbers, `stbtt_GetFontVMetrics`, `stbtt_GetGlyphHMetrics` and the scale.
//!
//! Three small tables hold everything that turns a glyph outline into placed text: `head` says how many
//! units make an em and how the glyph locations are stored, `hhea` says how tall the font is above and
//! below the baseline, and `hmtx` says how far the pen moves after each glyph. The reference reads them
//! at fixed offsets, and so does this; the offsets are the format, not an implementation detail.
//!
//! The one rule worth stating: `hmtx` stores a full pair for the first `number_of_h_metrics` glyphs and
//! only a side bearing for the rest, which is why a glyph past that count borrows the last advance.

use crate::truetype_font::FontInfo;

/// A big endian sixteen bit value, signed, at `at`.
fn i16_at(data: &[u8], at: usize) -> i16 {
    data.get(at..at + 2)
        .map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]]))
        .unwrap_or(0)
}

/// A big endian sixteen bit value, unsigned, at `at`.
fn u16_at(data: &[u8], at: usize) -> u16 {
    data.get(at..at + 2)
        .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
        .unwrap_or(0)
}

// The offsets the reference uses, named so the arithmetic below reads as the format does.
const HEAD_INDEX_TO_LOC_FORMAT: usize = 50;
const HEAD_UNITS_PER_EM: usize = 18;
const HHEA_ASCENDER: usize = 4;
const HHEA_DESCENDER: usize = 6;
const HHEA_LINE_GAP: usize = 8;
const HHEA_NUMBER_OF_H_METRICS: usize = 34;

/// `head::indexToLocFormat`: how `loca` stores a glyph's offset, short or long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocationFormat {
    /// Offsets are stored as half their value, in sixteen bits.
    Short,
    /// Offsets are stored directly, in thirty two bits.
    Long,
}

impl LocationFormat {
    /// Reads the format from its `head` field; anything but zero is the long form, as the reference does.
    pub fn from_head(data: &[u8], info: &FontInfo) -> Self {
        match u16_at(data, info.head as usize + HEAD_INDEX_TO_LOC_FORMAT) {
            0 => Self::Short,
            _ => Self::Long,
        }
    }
}

/// The font's vertical metrics, in font units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerticalMetrics {
    /// How far above the baseline the font reaches.
    pub ascent: i16,
    /// How far below it, usually negative.
    pub descent: i16,
    /// The gap between one line's descent and the next line's ascent.
    pub line_gap: i16,
}

impl VerticalMetrics {
    /// The distance from the highest ascender to the lowest descender, which is what a pixel height is
    /// measured against.
    pub fn height(&self) -> i32 {
        self.ascent as i32 - self.descent as i32
    }
}

/// The font's horizontal metrics for one glyph, in font units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HorizontalMetrics {
    /// How far the pen moves after drawing the glyph.
    pub advance_width: i16,
    /// The offset from the pen to the glyph's left edge.
    pub left_side_bearing: i16,
}

/// `stbtt_GetFontVMetrics`: the ascender, descender and line gap from `hhea`.
pub fn vertical_metrics(data: &[u8], info: &FontInfo) -> VerticalMetrics {
    let hhea = info.hhea as usize;
    VerticalMetrics {
        ascent: i16_at(data, hhea + HHEA_ASCENDER),
        descent: i16_at(data, hhea + HHEA_DESCENDER),
        line_gap: i16_at(data, hhea + HHEA_LINE_GAP),
    }
}

/// `head::unitsPerEm`: how many font units make an em, which is what scales the outline to pixels.
pub fn units_per_em(data: &[u8], info: &FontInfo) -> u16 {
    u16_at(data, info.head as usize + HEAD_UNITS_PER_EM)
}

/// `stbtt_ScaleForPixelHeight`: the scale that makes the font's ascender-to-descender distance `pixels`
/// tall. A font with no height yields zero rather than an infinity.
pub fn scale_for_pixel_height(data: &[u8], info: &FontInfo, pixels: f32) -> f32 {
    let height = vertical_metrics(data, info).height();
    if height == 0 {
        return 0.0;
    }
    pixels / height as f32
}

/// `stbtt_ScaleForMappingEmToPixels`: the scale that makes one em `pixels` tall, which is the scale a
/// font size normally means. A font with no `unitsPerEm` yields zero.
pub fn scale_for_mapping_em_to_pixels(data: &[u8], info: &FontInfo, pixels: f32) -> f32 {
    let em = units_per_em(data, info);
    if em == 0 {
        return 0.0;
    }
    pixels / em as f32
}

/// `stbtt_GetGlyphHMetrics`: the advance and left side bearing of a glyph.
///
/// `hmtx` holds `number_of_h_metrics` full pairs and then one side bearing per remaining glyph, so a
/// glyph past that count reuses the last advance. Out of range glyphs read the last pair rather than
/// panicking, which is what a caller asking for a glyph index the font does not have will see.
pub fn horizontal_metrics(data: &[u8], info: &FontInfo, glyph_index: u16) -> HorizontalMetrics {
    let count = u16_at(data, info.hhea as usize + HHEA_NUMBER_OF_H_METRICS);
    let hmtx = info.hmtx as usize;
    if count == 0 {
        return HorizontalMetrics {
            advance_width: 0,
            left_side_bearing: 0,
        };
    }
    if glyph_index < count {
        HorizontalMetrics {
            advance_width: i16_at(data, hmtx + 4 * glyph_index as usize),
            left_side_bearing: i16_at(data, hmtx + 4 * glyph_index as usize + 2),
        }
    } else {
        let last = count as usize - 1;
        let bearing_offset = 4 * count as usize + 2 * (glyph_index as usize - count as usize);
        let advance = i16_at(data, hmtx + 4 * last);
        // A missing bearing reads zero: the glyph is past the data the font carries.
        let bearing = data
            .get(hmtx + bearing_offset..hmtx + bearing_offset + 2)
            .map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]]))
            .unwrap_or(0);
        HorizontalMetrics {
            advance_width: advance,
            left_side_bearing: bearing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A font buffer with `head` and `hhea` at zero and their fields where the format puts them, plus
    /// an `hmtx` at the end holding the given pairs.
    fn font(
        units_per_em: u16,
        loc_format: u16,
        ascender: i16,
        descender: i16,
        pairs: &[(i16, i16)],
    ) -> (Vec<u8>, FontInfo) {
        let head = 0usize;
        let hhea = 64usize;
        let hmtx = 128usize;
        let mut data = vec![0u8; hmtx + pairs.len() * 4 + 8];
        data[head + HEAD_UNITS_PER_EM..head + HEAD_UNITS_PER_EM + 2]
            .copy_from_slice(&units_per_em.to_be_bytes());
        data[head + HEAD_INDEX_TO_LOC_FORMAT..head + HEAD_INDEX_TO_LOC_FORMAT + 2]
            .copy_from_slice(&loc_format.to_be_bytes());
        data[hhea + HHEA_ASCENDER..hhea + HHEA_ASCENDER + 2]
            .copy_from_slice(&ascender.to_be_bytes());
        data[hhea + HHEA_DESCENDER..hhea + HHEA_DESCENDER + 2]
            .copy_from_slice(&descender.to_be_bytes());
        data[hhea + HHEA_NUMBER_OF_H_METRICS..hhea + HHEA_NUMBER_OF_H_METRICS + 2]
            .copy_from_slice(&(pairs.len() as u16).to_be_bytes());
        for (index, (advance, bearing)) in pairs.iter().enumerate() {
            let at = hmtx + index * 4;
            data[at..at + 2].copy_from_slice(&advance.to_be_bytes());
            data[at + 2..at + 4].copy_from_slice(&bearing.to_be_bytes());
        }
        let info = FontInfo {
            fontstart: 0,
            cmap: 0,
            loca: 0,
            head: head as u32,
            glyf: 0,
            hhea: hhea as u32,
            hmtx: hmtx as u32,
            vhea: 0,
            vmtx: 0,
            kern: 0,
            gpos: 0,
        };
        (data, info)
    }

    /// The vertical metrics come straight out of `hhea`, and the height the scale divides by is the
    /// ascender minus the descender.
    #[test]
    fn the_vertical_metrics_come_from_hhea() {
        let (data, info) = font(1000, 0, 800, -200, &[(500, 10)]);
        let metrics = vertical_metrics(&data, &info);
        assert_eq!(metrics.ascent, 800);
        assert_eq!(metrics.descent, -200);
        assert_eq!(metrics.line_gap, 0);
        assert_eq!(metrics.height(), 1000);
        // A pixel height of 1000 units is exactly one em tall here.
        assert!((scale_for_pixel_height(&data, &info, 20.0) - 0.02).abs() < 1e-6);
        assert!((scale_for_mapping_em_to_pixels(&data, &info, 20.0) - 0.02).abs() < 1e-6);
    }

    /// A font with no height or no em yields a zero scale instead of an infinity.
    #[test]
    fn a_degenerate_font_scales_to_zero() {
        let (data, info) = font(0, 0, 0, 0, &[]);
        assert_eq!(scale_for_pixel_height(&data, &info, 20.0), 0.0);
        assert_eq!(scale_for_mapping_em_to_pixels(&data, &info, 20.0), 0.0);
        assert_eq!(horizontal_metrics(&data, &info, 3).advance_width, 0);
    }

    /// A glyph inside the long metrics reads its own pair; one past that count reuses the last advance
    /// and reads its own bearing, which is the rule the format has for the tail of the table.
    #[test]
    fn the_metrics_follow_the_long_metric_count() {
        let (data, info) = font(1000, 0, 800, -200, &[(500, 10), (600, 20)]);
        assert_eq!(
            horizontal_metrics(&data, &info, 0),
            HorizontalMetrics {
                advance_width: 500,
                left_side_bearing: 10
            }
        );
        assert_eq!(
            horizontal_metrics(&data, &info, 1),
            HorizontalMetrics {
                advance_width: 600,
                left_side_bearing: 20
            }
        );
        // Glyph 2 is past the two pairs: the advance is glyph 1's, the bearing comes from the tail.
        let past = horizontal_metrics(&data, &info, 2);
        assert_eq!(past.advance_width, 600, "the last advance is reused");
        assert_eq!(past.left_side_bearing, 0, "no tail data in this font");
    }

    /// The location format is a `head` field: zero is the short form and anything else the long one.
    #[test]
    fn the_location_format_is_read_from_head() {
        let (short, info) = font(1000, 0, 800, -200, &[(500, 10)]);
        assert_eq!(
            LocationFormat::from_head(&short, &info),
            LocationFormat::Short
        );
        let (long, info) = font(1000, 1, 800, -200, &[(500, 10)]);
        assert_eq!(
            LocationFormat::from_head(&long, &info),
            LocationFormat::Long
        );
        assert_eq!(units_per_em(&short, &info), 1000);
    }
}
