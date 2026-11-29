//! `ImFontGlyphRangesBuilder`: the codepoint collector the atlas builds glyph ranges with
//! (`imgui_draw.cpp`). It keeps one bit per codepoint and turns the used ones into `(first, last)`
//! pairs, which is what `BuildRanges` returns.

/// `IM_UNICODE_CODEPOINT_MAX`.
pub const MAX_CODEPOINT: u32 = 0x10FFFF;

#[derive(Default, Clone, Debug)]
pub struct GlyphRangesBuilder {
    /// One bit per codepoint, `0..=MAX_CODEPOINT`.
    used: Vec<u32>,
}

impl GlyphRangesBuilder {
    pub fn new() -> Self {
        Self {
            used: vec![0; (MAX_CODEPOINT as usize / 32) + 1],
        }
    }

    fn set_bit(&mut self, n: u32) {
        self.used[(n / 32) as usize] |= 1 << (n % 32);
    }

    fn get_bit(&self, n: u32) -> bool {
        self.used[(n / 32) as usize] & (1 << (n % 32)) != 0
    }

    /// `AddChar`: codepoints past the Unicode maximum are ignored, like the reference does.
    pub fn add_char(&mut self, c: u32) {
        // The reference takes an `ImWchar`, so a codepoint past the 16 bit range is stored truncated.
        let c = c & 0xFFFF;
        if c <= MAX_CODEPOINT {
            self.set_bit(c);
        }
    }

    /// `AddText`: decodes UTF-8 and adds every codepoint of it.
    pub fn add_text(&mut self, text: &str) {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let (c, len) = text_char_from_utf8(&bytes[i..]);
            self.add_char(c);
            i += len.max(1);
        }
    }

    /// `AddRanges`: a `0`-terminated list of `(first, last)` pairs.
    pub fn add_ranges(&mut self, ranges: &[u32]) {
        let mut n = 0;
        while n + 1 < ranges.len() && ranges[n] != 0 {
            let first = ranges[n];
            let last = ranges[n + 1].min(MAX_CODEPOINT);
            let mut c = first;
            while c <= last {
                self.set_bit(c);
                c += 1;
            }
            n += 2;
        }
    }

    /// `BuildRanges`: the used codepoints collapsed into pairs, terminated by a zero.
    pub fn build_ranges(&self) -> Vec<u32> {
        let mut out = Vec::new();
        let mut n = 0;
        while n <= MAX_CODEPOINT {
            if self.get_bit(n) {
                out.push(n);
                while n < MAX_CODEPOINT && self.get_bit(n + 1) {
                    n += 1;
                }
                out.push(n);
            }
            n += 1;
        }
        out.push(0);
        out
    }

    /// `Clear`.
    pub fn clear(&mut self) {
        self.used.fill(0);
    }
}

/// `ImTextCharFromUtf8`: returns the codepoint and how many bytes it took. Malformed input consumes one
/// byte and yields `0xFFFD`, which is what the reference does.
pub fn text_char_from_utf8(bytes: &[u8]) -> (u32, usize) {
    let Some(&first) = bytes.first() else {
        return (0, 0);
    };
    if first < 0x80 {
        return (first as u32, 1);
    }
    let (len, mut c) = if first & 0xE0 == 0xC0 {
        (2, (first & 0x1F) as u32)
    } else if first & 0xF0 == 0xE0 {
        (3, (first & 0x0F) as u32)
    } else if first & 0xF8 == 0xF0 {
        (4, (first & 0x07) as u32)
    } else {
        return (0xFFFD, 1);
    };
    if bytes.len() < len {
        return (0xFFFD, 1);
    }
    for &byte in &bytes[1..len] {
        if byte & 0xC0 != 0x80 {
            return (0xFFFD, 1);
        }
        c = (c << 6) | (byte & 0x3F) as u32;
    }
    (c, len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dump(builder: &GlyphRangesBuilder, label: &str) -> String {
        let out = builder.build_ranges();
        let mut text = format!("{label} count {}\n", out.len());
        for c in &out {
            text.push_str(&format!("{c} "));
        }
        text.push('\n');
        text
    }

    #[test]
    fn builds_the_ranges_the_reference_builds() {
        let mut ascii = GlyphRangesBuilder::new();
        ascii.add_text("Hello, world!");

        let mut plain = GlyphRangesBuilder::new();
        plain.add_text("nabcdeiou");

        let mut latin = GlyphRangesBuilder::new();
        latin.add_text("ñáéíóú");

        let mut mixed = GlyphRangesBuilder::new();
        mixed.add_char('A' as u32);
        mixed.add_char(0x4E2D);
        mixed.add_char(0x6587);
        mixed.add_char(0x1F600);

        let mut ranges = GlyphRangesBuilder::new();
        ranges.add_ranges(&[0x30, 0x39, 0x41, 0x5A, 0]);
        ranges.add_ranges(&[0x20, 0xFF, 0]);

        let mut port = String::new();
        port.push_str(&dump(&ascii, "ascii"));
        port.push_str(&dump(&plain, "plain"));
        port.push_str(&dump(&latin, "latin"));
        port.push_str(&dump(&mixed, "mixed"));
        port.push_str(&dump(&ranges, "ranges"));
        let golden = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/ranges_golden.txt"
        ))
        .expect("ranges golden");
        // The golden is captured through a shell redirection, so it carries CRLF.
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(port, golden, "the ranges builder must match the reference");
    }
}
