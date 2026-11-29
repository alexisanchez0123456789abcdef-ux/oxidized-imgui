//! The codepoint ranges `ImFontAtlas::GetGlyphRanges*` hands the atlas, as the pair lists the reference
//! keeps (`imgui_draw.cpp`). Every list ends in the `0` terminator.

/// `GetGlyphRangesDefault`: Basic Latin plus Latin Supplement.
pub const DEFAULT: &[u32] = &[0x0020, 0x00FF, 0];

/// `GetGlyphRangesCyrillic`.
pub const CYRILLIC: &[u32] = &[
    0x0020, 0x00FF, // Basic Latin plus Latin Supplement
    0x0400, 0x052F, // Cyrillic plus Cyrillic Supplement
    0x2DE0, 0x2DFF, // Cyrillic Extended-A
    0xA640, 0xA69F, // Cyrillic Extended-B
    0,
];

/// `GetGlyphRangesThai`.
pub const THAI: &[u32] = &[
    0x0020, 0x00FF, // Basic Latin
    0x2010, 0x205E, // Punctuations
    0x0E00, 0x0E7F, // Thai
    0,
];

/// `GetGlyphRangesVietnamese`.
pub const VIETNAMESE: &[u32] = &[
    0x0020, 0x00FF, // Basic Latin
    0x0102, 0x0103, 0x0110, 0x0111, 0x0128, 0x0129, 0x0168, 0x0169, 0x01A0, 0x01A1, 0x01AF, 0x01B0,
    0x1EA0, 0x1EF9, 0,
];

/// `GetGlyphRangesKorean`.
pub const KOREAN: &[u32] = &[
    0x0020, 0x00FF, // Basic Latin plus Latin Supplement
    0x3131, 0x3163, // Korean alphabets
    0xAC00, 0xD7A3, // Korean characters
    0xFFFD, 0xFFFD, // Invalid
    0,
];

/// `GetGlyphRangesGreek`.
pub const GREEK: &[u32] = &[
    0x0020, 0x00FF, // Basic Latin plus Latin Supplement
    0x0370, 0x03FF, // Greek and Coptic
    0,
];

/// The list of every public range builder, by the name the reference uses.
pub const ALL: &[(&str, &[u32])] = &[
    ("default", DEFAULT),
    ("cyrillic", CYRILLIC),
    ("thai", THAI),
    ("vietnamese", VIETNAMESE),
    ("korean", KOREAN),
    ("greek", GREEK),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_match_the_reference() {
        let mut port = String::new();
        for (name, ranges) in ALL {
            port.push_str(name);
            // The reference prints the pairs only; the `0` that terminates the list is not a pair.
            let pairs: Vec<u32> = ranges.iter().copied().filter(|c| *c != 0).collect();
            for pair in pairs.chunks(2) {
                match pair {
                    [first, last] => port.push_str(&format!(" {first} {last}")),
                    [first] => port.push_str(&format!(" {first}")),
                    _ => {}
                }
            }
            port.push('\n');
        }
        let golden = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/glyph_range_tables.txt"
        ))
        .expect("range tables golden");
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(port, golden, "the range tables must match the reference");
    }
}
