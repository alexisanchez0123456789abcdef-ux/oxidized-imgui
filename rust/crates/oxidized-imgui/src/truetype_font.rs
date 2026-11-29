//! `imstb_truetype.h`: reading a font file's table directory, `stbtt_InitFont`.
//!
//! A TrueType file is a header followed by a directory of tables, each one named by a four byte tag and
//! located by an offset. Everything the rasterizer needs -- where the glyph outlines, the glyph
//! locations, the horizontal metrics and the character map live -- is an offset found here. This module
//! is that lookup and nothing more: it validates the sizes, reads the tags and reports the offsets, so a
//! bad file is refused instead of read out of bounds later.
//!
//! Scope, stated: only TrueType outlines are supported. The reference also reads CFF outlines out of an
//! `OTTO` file, which it flags as a different branch, and the atlas for a `.ttf` never takes it.

/// The four bytes of a table tag, as the reference reads them with `stbtt_tag`.
fn tag_at(data: &[u8], at: usize) -> Option<[u8; 4]> {
    let bytes = data.get(at..at + 4)?;
    Some([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// `stbtt_uint16` in the file's big endian order.
fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at + 2)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

/// `stbtt_uint32` in the file's big endian order.
fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at + 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// `stbtt__isfont`: whether the buffer starts with one of the signatures a font file uses.
pub fn is_font(data: &[u8]) -> bool {
    let Some(tag) = tag_at(data, 0) else {
        return false;
    };
    // TrueType 1.0, and OpenType 1.0, which differs only in the leading zero.
    matches!(tag, [0x00, 0x01, 0x00, 0x00] | [0x00, 0x00, 0x01, 0x00])
        || matches!(&tag, b"typ1" | b"OTTO" | b"true")
}

/// `stbtt__find_table`: the offset of the table named `tag`, or zero when the file has no such table.
///
/// Zero is the reference's "not found" because a table can never start at the beginning of the file: the
/// header does.
pub fn find_table(data: &[u8], fontstart: u32, tag: &[u8; 4]) -> u32 {
    let Some(num_tables) = u16_at(data, fontstart as usize + 4) else {
        return 0;
    };
    let directory = fontstart as usize + 12;
    for index in 0..num_tables as usize {
        let record = directory + 16 * index;
        let Some(record_tag) = tag_at(data, record) else {
            return 0;
        };
        if &record_tag == tag {
            return u32_at(data, record + 8).unwrap_or(0);
        }
    }
    0
}

/// `stbtt_GetFontOffsetForIndex`: where font `index` starts inside a file.
///
/// A plain font holds one font at offset zero; a collection (`ttcf`) holds several, with their offsets
/// listed after a version word. Anything else, or an index past the list, has no offset.
pub fn font_offset_for_index(data: &[u8], index: usize) -> Option<u32> {
    if is_font(data) {
        return if index == 0 { Some(0) } else { None };
    }
    if tag_at(data, 0)? != *b"ttcf" {
        return None;
    }
    let version = u32_at(data, 4)?;
    if version != 0x0001_0000 && version != 0x0002_0000 {
        return None;
    }
    let count = u32_at(data, 8)? as usize;
    if index >= count {
        return None;
    }
    u32_at(data, 12 + index * 4)
}

/// `stbtt_GetNumberOfFonts`: how many fonts the file holds, which is one for a plain font.
pub fn number_of_fonts(data: &[u8]) -> usize {
    if is_font(data) {
        return 1;
    }
    let Some(tag) = tag_at(data, 0) else {
        return 0;
    };
    if &tag != b"ttcf" {
        return 0;
    }
    let version = u32_at(data, 4).unwrap_or(0);
    if version != 0x0001_0000 && version != 0x0002_0000 {
        return 0;
    }
    u32_at(data, 8).unwrap_or(0) as usize
}

/// The number of glyphs a font holds, from `maxp`, which is what bounds a glyph index.
pub fn number_of_glyphs(data: &[u8], fontstart: u32) -> u16 {
    let maxp = find_table(data, fontstart, b"maxp");
    if maxp == 0 {
        return 0;
    }
    u16_at(data, maxp as usize + 4).unwrap_or(0)
}

/// `stbtt_fontinfo`'s table offsets: everything the rasterizer needs, found once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontInfo {
    /// Where this font starts inside the file.
    pub fontstart: u32,
    /// The character map, which turns bytes into glyph indices.
    pub cmap: u32,
    /// Where each glyph's outline is, indexed by glyph index.
    pub loca: u32,
    /// The font header: units per em and the location format.
    pub head: u32,
    /// The glyph outlines.
    pub glyf: u32,
    /// The horizontal header: the number of metrics and the ascender.
    pub hhea: u32,
    /// The horizontal metrics, per glyph.
    pub hmtx: u32,
    /// The vertical header, when the font has one.
    pub vhea: u32,
    /// The vertical metrics, when the font has one.
    pub vmtx: u32,
    /// The legacy kerning table, when the font has one.
    pub kern: u32,
    /// The OpenType kerning table, when the font has one.
    pub gpos: u32,
}

/// `stbtt_InitFont`: read the directory and report where each table is, or refuse the file.
///
/// The required set is the character map, the header, the horizontal header and the metrics; a font
/// with outlines also needs the glyph locations, which is the pair `glyf` and `loca`. Anything missing
/// means the file is not a complete TrueType font and the caller gets `None` rather than offsets it
/// would read out of bounds later.
pub fn init_font(data: &[u8], fontstart: u32) -> Option<FontInfo> {
    let cmap = find_table(data, fontstart, b"cmap");
    let loca = find_table(data, fontstart, b"loca");
    let head = find_table(data, fontstart, b"head");
    let glyf = find_table(data, fontstart, b"glyf");
    let hhea = find_table(data, fontstart, b"hhea");
    let hmtx = find_table(data, fontstart, b"hmtx");
    let vhea = find_table(data, fontstart, b"vhea");
    let vmtx = find_table(data, fontstart, b"vmtx");
    let kern = find_table(data, fontstart, b"kern");
    let gpos = find_table(data, fontstart, b"GPOS");
    if cmap == 0 || head == 0 || hhea == 0 || hmtx == 0 {
        return None;
    }
    if glyf != 0 && loca == 0 {
        return None;
    }
    if glyf == 0 {
        // CFF outlines, which this port does not read.
        return None;
    }
    Some(FontInfo {
        fontstart,
        cmap,
        loca,
        head,
        glyf,
        hhea,
        hmtx,
        vhea,
        vmtx,
        kern,
        gpos,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal TrueType file: the header, a directory with the given tables, and their offsets.
    ///
    /// The tables hold no content beyond a marker byte, because this test is about the directory and not
    /// about what the tables mean.
    fn synthetic_font(tables: &[&[u8; 4]]) -> (Vec<u8>, Vec<u32>) {
        let header = 12 + 16 * tables.len();
        let mut data = vec![0u8; header + tables.len()];
        data[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        data[4..6].copy_from_slice(&(tables.len() as u16).to_be_bytes());
        let mut offsets = Vec::new();
        for (index, tag) in tables.iter().enumerate() {
            let record = 12 + 16 * index;
            data[record..record + 4].copy_from_slice(*tag);
            let offset = (header + index) as u32;
            data[record + 8..record + 12].copy_from_slice(&offset.to_be_bytes());
            data[record + 12..record + 16].copy_from_slice(&1u32.to_be_bytes());
            offsets.push(offset);
        }
        (data, offsets)
    }

    /// The signatures: a TrueType file and an OpenType file are recognised, garbage is not.
    #[test]
    fn the_signatures_are_recognised() {
        assert!(is_font(&[0x00, 0x01, 0x00, 0x00]));
        assert!(is_font(&[0x00, 0x00, 0x01, 0x00]));
        assert!(is_font(b"true"));
        assert!(is_font(b"OTTO"));
        assert!(!is_font(b"nope"));
        assert!(!is_font(&[]), "an empty buffer is not a font");
    }

    /// Every table the directory lists is found at the offset the record gives, and a tag the file does
    /// not have reports zero.
    #[test]
    fn the_directory_locates_its_tables() {
        let (data, offsets) = synthetic_font(&[b"head", b"cmap", b"hhea"]);
        assert_eq!(find_table(&data, 0, b"head"), offsets[0]);
        assert_eq!(find_table(&data, 0, b"cmap"), offsets[1]);
        assert_eq!(find_table(&data, 0, b"hhea"), offsets[2]);
        assert_eq!(find_table(&data, 0, b"hmtx"), 0, "not listed, so not found");
    }

    /// A complete font initialises with every required table located; one missing the metrics or the
    /// glyph locations is refused rather than half read.
    #[test]
    fn a_complete_font_initialises_and_an_incomplete_one_does_not() {
        let (complete, offsets) =
            synthetic_font(&[b"head", b"hhea", b"hmtx", b"cmap", b"loca", b"glyf"]);
        let info = init_font(&complete, 0).expect("a complete TrueType font");
        assert_eq!(info.head, offsets[0]);
        assert_eq!(info.glyf, offsets[5]);
        assert_eq!(info.fontstart, 0);
        assert_eq!(info.vhea, 0, "the optional tables are absent, not an error");

        let (no_metrics, _) = synthetic_font(&[b"head", b"hhea", b"cmap", b"loca", b"glyf"]);
        assert!(init_font(&no_metrics, 0).is_none(), "hmtx is required");
        let (no_loca, _) = synthetic_font(&[b"head", b"hhea", b"hmtx", b"cmap", b"glyf"]);
        assert!(
            init_font(&no_loca, 0).is_none(),
            "loca is required with glyf"
        );
        let (no_glyf, _) = synthetic_font(&[b"head", b"hhea", b"hmtx", b"cmap"]);
        assert!(
            init_font(&no_glyf, 0).is_none(),
            "CFF outlines are out of scope"
        );
    }

    /// A plain font holds exactly one font at offset zero; a collection lists its fonts and refuses an
    /// index past the list.
    #[test]
    fn the_font_offset_handles_a_collection() {
        let (plain, _) = synthetic_font(&[b"head"]);
        assert_eq!(font_offset_for_index(&plain, 0), Some(0));
        assert_eq!(font_offset_for_index(&plain, 1), None);
        assert_eq!(number_of_fonts(&plain), 1);

        let mut collection = vec![0u8; 20];
        collection[0..4].copy_from_slice(b"ttcf");
        collection[4..8].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        collection[8..12].copy_from_slice(&2u32.to_be_bytes());
        collection[12..16].copy_from_slice(&64u32.to_be_bytes());
        collection[16..20].copy_from_slice(&128u32.to_be_bytes());
        assert_eq!(font_offset_for_index(&collection, 0), Some(64));
        assert_eq!(font_offset_for_index(&collection, 1), Some(128));
        assert_eq!(font_offset_for_index(&collection, 2), None);
        assert_eq!(number_of_fonts(&collection), 2);

        assert_eq!(number_of_fonts(&[0u8; 4]), 0, "garbage holds no fonts");
    }
}
