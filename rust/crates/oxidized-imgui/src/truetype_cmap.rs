//! `imstb_truetype.h`: `stbtt_FindGlyphIndex`, the step from a codepoint to a glyph.
//!
//! A font stores a character map: one of several encodings of "this codepoint is that glyph". This module
//! reads the two that matter -- format 4, the segmented mapping every Windows `.ttf` carries for the basic
//! plane, and format 12, the grouped mapping large Unicode fonts use -- plus the two small ones the
//! reference also handles, format 0 and format 6.
//!
//! Zero means "no such glyph", the same value the reference returns, and it is also a real glyph in most
//! fonts (the `.notdef` box), which is why the reference never distinguishes them and neither does this.

use crate::truetype_font::FontInfo;

/// A big endian sixteen bit value at `at`, or zero when the buffer is too short.
fn u16_at(data: &[u8], at: usize) -> u16 {
    data.get(at..at + 2)
        .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
        .unwrap_or(0)
}

/// A big endian sixteen bit signed value at `at`.
fn i16_at(data: &[u8], at: usize) -> i16 {
    u16_at(data, at) as i16
}

/// A big endian thirty two bit value at `at`, or zero when the buffer is too short.
fn u32_at(data: &[u8], at: usize) -> u32 {
    data.get(at..at + 4)
        .map(|bytes| u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        .unwrap_or(0)
}

/// The offset of the character map subtable the font should use, given the `cmap` table's offset.
///
/// A `cmap` table lists several subtables for different encodings; the reference picks the one it can
/// read, preferring a Unicode full-range subtable and falling back to the basic plane. A subtable it
/// cannot read leaves `index_map` at zero, which [`find_glyph_index`] then reports as "no glyph".
pub fn index_map(data: &[u8], cmap: u32) -> u32 {
    let map_count = u16_at(data, cmap as usize + 2) as usize;
    let mut best = 0u32;
    for index in 0..map_count {
        let record = cmap as usize + 4 + index * 8;
        let platform = u16_at(data, record);
        let encoding = u16_at(data, record + 2);
        let offset = u32_at(data, record + 4);
        if offset == 0 {
            continue;
        }
        let format = u16_at(data, cmap as usize + offset as usize);
        // The reference's preference: a full Unicode range beats the basic plane, and an unsupported
        // format is skipped rather than used.
        let usable = matches!(format, 0 | 4 | 6 | 12 | 13);
        if !usable {
            continue;
        }
        let unicode_full = platform == 3 && encoding == 10 || platform == 0 && encoding >= 4;
        let unicode_basic = platform == 3 && encoding == 1 || platform == 0;
        if unicode_full {
            return cmap + offset;
        }
        if unicode_basic && best == 0 {
            best = cmap + offset;
        }
    }
    best
}

/// `stbtt_FindGlyphIndex`: the glyph a codepoint maps to, or zero when the font has no glyph for it.
pub fn find_glyph_index(data: &[u8], info: &FontInfo, unicode_codepoint: u32) -> u16 {
    let map = index_map(data, info.cmap);
    find_in_subtable(data, map, unicode_codepoint)
}

/// The lookup inside one character map subtable.
pub fn find_in_subtable(data: &[u8], index_map: u32, unicode_codepoint: u32) -> u16 {
    // A subtable at offset zero is legitimate (the table can start at the beginning of the buffer), so
    // there is no "no map" case here: an unreadable one simply reads a zero format and yields no glyph.
    let map = index_map as usize;
    match u16_at(data, map) {
        0 => {
            // Apple byte encoding: a byte per codepoint after the header.
            let bytes = u16_at(data, map + 2) as usize;
            if (unicode_codepoint as usize) < bytes.saturating_sub(6) {
                data.get(map + 6 + unicode_codepoint as usize)
                    .copied()
                    .unwrap_or(0) as u16
            } else {
                0
            }
        }
        6 => {
            let first = u16_at(data, map + 6) as u32;
            let count = u16_at(data, map + 8) as u32;
            if unicode_codepoint >= first && unicode_codepoint < first + count {
                u16_at(data, map + 10 + (unicode_codepoint - first) as usize * 2)
            } else {
                0
            }
        }
        4 => find_in_format_4(data, map, unicode_codepoint),
        12 | 13 => find_in_format_12(data, map, unicode_codepoint),
        // Formats the reference does not read: a high-byte mapping it asserts on, and anything newer.
        _ => 0,
    }
}

/// Format 4: the segmented mapping, with a binary search over the segment ends and the two rules the
/// specification gives for turning a codepoint into a glyph.
fn find_in_format_4(data: &[u8], map: usize, unicode_codepoint: u32) -> u16 {
    if unicode_codepoint > 0xffff {
        return 0;
    }
    let segcount = (u16_at(data, map + 6) >> 1) as usize;
    let mut search_range = (u16_at(data, map + 8) >> 1) as usize;
    let mut entry_selector = u16_at(data, map + 10);
    let range_shift = (u16_at(data, map + 12) >> 1) as usize;
    let end_count = map + 14;
    let mut search = end_count;
    if unicode_codepoint >= u16_at(data, search + range_shift * 2) as u32 {
        search += range_shift * 2;
    }
    // The reference decrements before the loop so the bias lands on the smallest segment that ends at or
    // after the codepoint.
    search -= 2;
    while entry_selector > 0 {
        search_range >>= 1;
        let end = u16_at(data, search + search_range * 2) as u32;
        if unicode_codepoint > end {
            search += search_range * 2;
        }
        entry_selector -= 1;
    }
    search += 2;
    let item = (search - end_count) / 2;
    let start = u16_at(data, map + 14 + segcount * 2 + 2 + 2 * item) as u32;
    let last = u16_at(data, end_count + 2 * item) as u32;
    if unicode_codepoint < start || unicode_codepoint > last {
        return 0;
    }
    let offset = u16_at(data, map + 14 + segcount * 6 + 2 + 2 * item) as usize;
    let delta = i16_at(data, map + 14 + segcount * 4 + 2 + 2 * item);
    if offset == 0 {
        // "if idRangeOffset is 0, the idDelta value is added directly to the character code"
        return (unicode_codepoint as i32 + delta as i32) as u16;
    }
    // Otherwise the glyph address is relative to the idRangeOffset slot itself.
    let address =
        map + 14 + segcount * 6 + 2 + 2 * item + offset + (unicode_codepoint - start) as usize * 2;
    let index = u16_at(data, address);
    if index != 0 {
        (index as i32 + delta as i32) as u16
    } else {
        0
    }
}

/// Format 12 (a start glyph plus the distance) and format 13 (one glyph for the whole group): a binary
/// search over groups.
fn find_in_format_12(data: &[u8], map: usize, unicode_codepoint: u32) -> u16 {
    let format = u16_at(data, map);
    let groups = u32_at(data, map + 12) as usize;
    let mut low = 0usize;
    let mut high = groups;
    while low < high {
        let mid = low + ((high - low) >> 1);
        let start = u32_at(data, map + 16 + mid * 12);
        let end = u32_at(data, map + 16 + mid * 12 + 4);
        if unicode_codepoint < start {
            high = mid;
        } else if unicode_codepoint > end {
            low = mid + 1;
        } else {
            let start_glyph = u32_at(data, map + 16 + mid * 12 + 8);
            let glyph = if format == 12 {
                start_glyph + (unicode_codepoint - start)
            } else {
                start_glyph
            };
            return glyph as u16;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A format 6 subtable: `first` and `count` followed by one glyph per codepoint.
    fn format_6(first: u16, glyphs: &[u16]) -> Vec<u8> {
        let mut table = vec![0u8; 10 + glyphs.len() * 2];
        table[0..2].copy_from_slice(&6u16.to_be_bytes());
        table[2..4].copy_from_slice(&((10 + glyphs.len() * 2) as u16).to_be_bytes());
        table[6..8].copy_from_slice(&first.to_be_bytes());
        table[8..10].copy_from_slice(&(glyphs.len() as u16).to_be_bytes());
        for (index, glyph) in glyphs.iter().enumerate() {
            table[10 + index * 2..12 + index * 2].copy_from_slice(&glyph.to_be_bytes());
        }
        table
    }

    /// A format 4 subtable with two segments: `A`..`C` mapped by delta and `x`..`z` mapped by a glyph
    /// array, which exercises the two rules of the specification.
    fn format_4() -> Vec<u8> {
        let segcount = 2usize;
        let mut table = vec![0u8; 16 + segcount * 8 + 2 + 2 + 8];
        table[0..2].copy_from_slice(&4u16.to_be_bytes());
        let length = table.len() as u16;
        table[2..4].copy_from_slice(&length.to_be_bytes());
        table[6..8].copy_from_slice(&((segcount * 2) as u16).to_be_bytes());
        table[8..10].copy_from_slice(&4u16.to_be_bytes());
        table[10..12].copy_from_slice(&1u16.to_be_bytes());
        table[12..14].copy_from_slice(&0u16.to_be_bytes());
        // The segment ends: A..C ends at C, x..z ends at z.
        let ends = 14;
        table[ends..ends + 2].copy_from_slice(&('C' as u16).to_be_bytes());
        table[ends + 2..ends + 4].copy_from_slice(&('z' as u16).to_be_bytes());
        table[ends + 4..ends + 6].copy_from_slice(&0u16.to_be_bytes());
        // The segment starts.
        let starts = ends + segcount * 2 + 2;
        table[starts..starts + 2].copy_from_slice(&('A' as u16).to_be_bytes());
        table[starts + 2..starts + 4].copy_from_slice(&('x' as u16).to_be_bytes());
        // The deltas: A maps to glyph 1, so the delta is 1 - 'A'.
        let deltas = starts + segcount * 2;
        let delta = 1i32 - 'A' as i32;
        table[deltas..deltas + 2].copy_from_slice(&(delta as i16).to_be_bytes());
        table[deltas + 2..deltas + 4].copy_from_slice(&0i16.to_be_bytes());
        // The offsets: the first segment adds the delta, the second points at its glyph array.
        let offsets = deltas + segcount * 2;
        // The offset is measured from the slot itself, and the glyph array starts right after the two
        // offset words, so it is two bytes from the second slot.
        let second_offset = 2u16;
        table[offsets..offsets + 2].copy_from_slice(&0u16.to_be_bytes());
        table[offsets + 2..offsets + 4].copy_from_slice(&second_offset.to_be_bytes());
        // The glyph array for x..z: glyphs 7 and 9, with 8 skipped by a zero.
        let array = offsets + 4;
        table[array..array + 2].copy_from_slice(&7u16.to_be_bytes());
        table[array + 2..array + 4].copy_from_slice(&0u16.to_be_bytes());
        table[array + 4..array + 6].copy_from_slice(&9u16.to_be_bytes());
        table
    }

    /// Format 6 maps a contiguous run and nothing outside it.
    #[test]
    fn format_six_maps_a_run() {
        let table = format_6(0x41, &[11, 12, 13]);
        assert_eq!(find_in_subtable(&table, 0, 0x41), 11);
        assert_eq!(find_in_subtable(&table, 0, 0x43), 13);
        assert_eq!(find_in_subtable(&table, 0, 0x40), 0, "before the run");
        assert_eq!(find_in_subtable(&table, 0, 0x44), 0, "after the run");
    }

    /// Format 4's two rules: a segment with a zero offset adds the delta, and a segment with an offset
    /// reads its glyph from the array, with a zero meaning the missing glyph.
    #[test]
    fn format_four_handles_both_rules() {
        let table = format_4();
        assert_eq!(find_in_subtable(&table, 0, 'A' as u32), 1);
        assert_eq!(find_in_subtable(&table, 0, 'B' as u32), 2);
        assert_eq!(find_in_subtable(&table, 0, 'C' as u32), 3);
        assert_eq!(find_in_subtable(&table, 0, 'x' as u32), 7);
        assert_eq!(
            find_in_subtable(&table, 0, 'y' as u32),
            0,
            "zero is missing"
        );
        assert_eq!(find_in_subtable(&table, 0, 'z' as u32), 9);
        assert_eq!(
            find_in_subtable(&table, 0, 'D' as u32),
            0,
            "past the segments"
        );
        assert_eq!(
            find_in_subtable(&table, 0, 0x1_0000),
            0,
            "outside the plane"
        );
    }

    /// A missing or unreadable map yields no glyph rather than reading past the buffer.
    #[test]
    fn a_missing_map_yields_no_glyph() {
        assert_eq!(find_in_subtable(&[], 0, 'A' as u32), 0);
        assert_eq!(find_in_subtable(&[0u8; 4], 0, 'A' as u32), 0);
        // An unknown format is skipped.
        let mut unknown = vec![0u8; 16];
        unknown[0..2].copy_from_slice(&99u16.to_be_bytes());
        assert_eq!(find_in_subtable(&unknown, 0, 'A' as u32), 0);
    }
}
