//! Font metrics, text measurement and glyph quads.
//!
//! **The atlas is not built here.** The reference (1.93) bakes glyphs per size on demand and
//! rasterises through a loader hook; porting that is roadmap F4. The glyph table below is **pinned
//! data** taken from the reference's default font at size 13 (`tools/conformance`, scenario
//! `text_draw`), in the same spirit as the white-pixel UV: the data is an input, the code that
//! consumes it is what the tests check.

use crate::draw_list::Vec2;

/// A baked glyph: advance, atlas UVs and offsets, as `ImFontGlyph` carries them.
#[derive(Copy, Clone, Debug)]
pub struct Glyph {
    pub advance_x: f32,
    pub uv: [f32; 4],
    pub offset: [f32; 4],
}

/// `ImFontConfig::Name` of the font `AddFontDefault` builds, which is what `GetDebugName` reports.
pub const DEFAULT_FONT_NAME: &str = "ProggyClean.ttf";

/// A font's metrics at its reference size, plus the glyphs that were pinned.
/// `ImFont::EllipsisChar`: the character a clipped label ends with.
pub const ELLIPSIS_CHAR: char = '.';

#[derive(Clone, Debug)]
pub struct Font {
    /// `ImFontAtlas::TexUvWhitePixel` of the atlas this font was built from: the texel every untextured
    /// draw samples. A hand-made font has none, and the draw list keeps its default.
    pub white_uv: Option<Vec2>,
    /// `ImFontBaked::Size`.
    pub size: f32,
    /// `ImFontBaked::Ascent`.
    pub ascent: f32,
    /// `ImFontBaked::Descent` (negative).
    pub descent: f32,
    glyphs: Vec<(char, Glyph)>,
    fallback_advance: f32,
    /// `ImFontConfig::Name`, which `ImFont::GetDebugName` hands out. The reference's `AddFontDefault`
    /// names its font after the file it embeds, and every font the crate builds models that one.
    name: String,
}

fn bits(value: u32) -> f32 {
    f32::from_bits(value)
}

fn glyph(advance: u32, uv: [u32; 4], offset: [u32; 4]) -> Glyph {
    Glyph {
        advance_x: bits(advance),
        uv: [bits(uv[0]), bits(uv[1]), bits(uv[2]), bits(uv[3])],
        offset: [
            bits(offset[0]),
            bits(offset[1]),
            bits(offset[2]),
            bits(offset[3]),
        ],
    }
}

impl Font {
    /// `ImFont::GetDebugName`: the name its source configuration carries, empty for the built-in font
    /// the way the reference's default font is empty.
    pub fn debug_name(&self) -> &str {
        &self.name
    }

    /// The reference's default font at size 13: scale 1, every advance 7 px, metrics and UVs taken
    /// from `tools/conformance`. The `u32` arguments are the raw floats the reference printed.
    pub fn reference_default() -> Self {
        Self {
            size: 13.0,
            ascent: bits(0x4120_0000),
            descent: bits(0xC080_0000),
            glyphs: vec![
                // advance, UV0 UV1, offset X0 Y0 X1 Y1
                (
                    'H',
                    glyph(
                        0x40E0_0000,
                        [0x3F78_8000, 0x0000_0000, 0x3F7B_8000, 0x3D80_0000],
                        [0x3F80_0000, 0x4040_0000, 0x40E0_0000, 0x4130_0000],
                    ),
                ),
                (
                    'i',
                    glyph(
                        0x40E0_0000,
                        [0x3F7C_0000, 0x0000_0000, 0x3F7D_0000, 0x3D90_0000],
                        [0x4000_0000, 0x4000_0000, 0x4080_0000, 0x4130_0000],
                    ),
                ),
                (
                    'e',
                    glyph(
                        0x40E0_0000,
                        [0x3F7B_8000, 0x3E68_0000, 0x3F7E_0000, 0x3E8C_0000],
                        [0x3F80_0000, 0x40A0_0000, 0x40C0_0000, 0x4130_0000],
                    ),
                ),
                (
                    'l',
                    glyph(
                        0x40E0_0000,
                        [0x3F71_8000, 0x3E84_0000, 0x3F72_8000, 0x3EA8_0000],
                        [0x4000_0000, 0x4000_0000, 0x4080_0000, 0x4130_0000],
                    ),
                ),
                (
                    'o',
                    glyph(
                        0x40E0_0000,
                        [0x3ED3_0000, 0x3E8C_0000, 0x3ED8_0000, 0x3EA4_0000],
                        [0x3F80_0000, 0x40A0_0000, 0x40C0_0000, 0x4130_0000],
                    ),
                ),
            ],
            fallback_advance: 7.0,
            name: DEFAULT_FONT_NAME.to_string(),
            white_uv: None,
        }
    }

    /// Builds a font from a pinned glyph table (`g <code> <adv> <u0> <v0> <u1> <v1> <x0> <y0> <x1> <y1>`
    /// plus one `font size <b> ascent <b> descent <b>` line, all as raw float bits).
    ///
    /// The table comes from a reference run, because atlas coordinates are only stable inside the
    /// process that baked them.
    pub fn from_pinned(text: &str) -> Option<Self> {
        let hex = |s: &str| u32::from_str_radix(s, 16).ok().map(f32::from_bits);
        let mut size = None;
        let mut ascent = None;
        let mut descent = None;
        let mut glyphs = Vec::new();
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.first() {
                Some(&"font") if parts.len() >= 7 => {
                    size = hex(parts[2]);
                    ascent = hex(parts[4]);
                    descent = hex(parts[6]);
                }
                Some(&"g") if parts.len() >= 11 => {
                    let code: u32 = parts[1].parse().ok()?;
                    let values: Vec<u32> = parts[2..11]
                        .iter()
                        .map(|s| u32::from_str_radix(s, 16).ok())
                        .collect::<Option<Vec<u32>>>()?;
                    let ch = char::from_u32(code)?;
                    glyphs.push((
                        ch,
                        Glyph {
                            advance_x: f32::from_bits(values[0]),
                            uv: [
                                f32::from_bits(values[1]),
                                f32::from_bits(values[2]),
                                f32::from_bits(values[3]),
                                f32::from_bits(values[4]),
                            ],
                            offset: [
                                f32::from_bits(values[5]),
                                f32::from_bits(values[6]),
                                f32::from_bits(values[7]),
                                f32::from_bits(values[8]),
                            ],
                        },
                    ));
                }
                _ => {}
            }
        }
        let fallback_advance = glyphs.first().map(|(_, g)| g.advance_x).unwrap_or(7.0);
        Some(Self {
            size: size?,
            ascent: ascent?,
            descent: descent?,
            glyphs,
            fallback_advance,
            name: DEFAULT_FONT_NAME.to_string(),
            white_uv: None,
        })
    }

    /// The first glyph the font holds, which is what `ImFont::FallbackGlyph` points at: a character with
    /// no glyph of its own is drawn with it.
    pub fn fallback_char(&self) -> char {
        self.glyphs.first().map(|(c, _)| *c).unwrap_or('?')
    }

    pub fn glyph(&self, c: char) -> Option<&Glyph> {
        self.glyphs
            .iter()
            .find(|(known, _)| *known == c)
            .map(|(_, g)| g)
    }

    /// A font backed by a built atlas: the glyphs it holds, with their advances, coordinates and offsets.
    ///
    /// This is the bridge between the rasterizer and the text layout. The atlas knows, per glyph, where
    /// its pixels are (`uv`), how far the pen moves after it (`advance_x`) and where it sits relative to
    /// the pen (`x0`, `y0`); a `Font` needs all of that plus the metrics of the size it was built at.
    /// The offsets are turned into the `X0, Y0, X1, Y1` quad the draw list uses, which is the rectangle's
    /// corners in pen space: the atlas rectangle's size is the glyph's visible box.
    ///
    /// **The two vertical conventions do not match, and this is the one place that bridges them.** The
    /// atlas measures `y0` up from the baseline, so it is negative (`-8` for a glyph whose top sits eight
    /// pixels above it); `Glyph::offset` measures down from the top of the line, which is what the draw
    /// list and the pinned tables use. The line top is `ascent` above the baseline, so a glyph's `Y0` is
    /// `ascent + y0`. Adding `y0` alone draws every string `ascent` pixels too high, which is a whole
    /// line of overlap once it lands on the frame of the widget above.
    pub fn from_atlas(atlas: &crate::font_atlas::BuiltAtlas, ascent: f32, descent: f32) -> Self {
        let glyphs = atlas
            .glyphs
            .iter()
            .filter_map(|built| {
                let c = char::from_u32(built.codepoint)?;
                let x0 = built.x0 as f32;
                // From the baseline up (the atlas) to from the line top down (the draw list).
                let y0 = ascent + built.y0 as f32;
                Some((
                    c,
                    Glyph {
                        advance_x: built.advance_x,
                        uv: built.uv,
                        offset: [x0, y0, x0 + built.rect.w as f32, y0 + built.rect.h as f32],
                    },
                ))
            })
            .collect();
        Self {
            size: atlas.pixel_height,
            ascent,
            descent,
            glyphs,
            // The reference falls back to the first glyph's advance for a character it does not have.
            fallback_advance: atlas
                .glyphs
                .first()
                .map(|glyph| glyph.advance_x)
                .unwrap_or(0.0),
            name: DEFAULT_FONT_NAME.to_string(),
            white_uv: Some(Vec2 {
                x: atlas.white_uv[0],
                y: atlas.white_uv[1],
            }),
        }
    }

    /// The advance of one character at `size`: the glyph's, or the fallback for a character the
    /// pinned table does not have. This is `STB_TEXTEDIT_GETWIDTH` and `GetCharAdvance` in one.
    pub fn advance_of(&self, c: char, size: f32) -> f32 {
        let scale = size / self.size;
        self.glyph(c)
            .map(|g| g.advance_x)
            .unwrap_or(self.fallback_advance)
            * scale
    }

    /// `ImFont::CalcTextSizeA` for an unwrapped text: sum of advances scaled by `size / font_size` and
    /// one line height per line, so a `\n` closes the line and a `\r` is skipped. Unknown characters
    /// use the fallback advance, as the reference; a trailing `\n` does not add a line.
    pub fn calc_text_size(&self, text: &str, size: f32) -> Vec2 {
        let scale = size / self.size;
        let line_height = size;
        let mut line_width = 0.0f32;
        let mut text_size = Vec2::default();
        for c in text.chars() {
            if c == '\n' {
                text_size.x = text_size.x.max(line_width);
                text_size.y += line_height;
                line_width = 0.0;
                continue;
            }
            if c == '\r' {
                continue;
            }
            let advance = self
                .glyph(c)
                .map(|g| g.advance_x)
                .unwrap_or(self.fallback_advance)
                * scale;
            line_width += advance;
        }
        text_size.x = text_size.x.max(line_width);
        if line_width > 0.0 || text_size.y == 0.0 {
            text_size.y += line_height;
        }
        text_size
    }

    /// The advance `ImFontCalcWordWrapPositionEx` works with: unscaled, so the widths it compares are
    /// the ones `ImFontBaked::IndexAdvanceX` holds.
    fn raw_advance(&self, c: char) -> f32 {
        self.glyph(c)
            .map(|g| g.advance_x)
            .unwrap_or(self.fallback_advance)
    }

    /// `ImFontCalcWordWrapPositionEx`: the byte offset in `text` where the line has to break so that it
    /// fits `wrap_width`, or `text.len()` when it all fits. Blanks are not counted at the end of a
    /// span, punctuation ends a break opportunity unless a digit follows, and a word that cannot fit
    /// at all is cut (it returns at least one character).
    pub fn calc_word_wrap_position(&self, text: &str, wrap_width: f32) -> usize {
        #[derive(PartialEq, Clone, Copy)]
        enum Class {
            Other,
            Blank,
            Punct,
        }
        // `g_CharClassifierIsSeparator_0000_007f`: blanks are space and tab, punctuation is the set
        // the reference registers for the ASCII range.
        fn class_of(c: char) -> Class {
            match c {
                ' ' | '\t' => Class::Blank,
                '.' | ',' | ';' | '!' | '?' | '"' => Class::Punct,
                _ => Class::Other,
            }
        }

        let mut line_width = 0.0f32;
        let mut blank_width = 0.0f32;
        let mut prev_type = Class::Other;
        let mut span_end = 0usize;
        let mut span_width = 0.0f32;

        let mut s = 0usize;
        while s < text.len() {
            let rest = &text[s..];
            let c = rest.chars().next().unwrap_or('\0');
            let next_s = s + c.len_utf8();
            if (c as u32) < 32 {
                if c == '\n' {
                    return s;
                }
                if c == '\r' {
                    s = next_s;
                    continue;
                }
            }
            let char_width = self.raw_advance(c);
            let curr_type = class_of(c);
            if curr_type == Class::Blank {
                if prev_type != Class::Blank {
                    span_end = s;
                    line_width += span_width;
                    span_width = 0.0;
                }
                blank_width += char_width;
            } else {
                if prev_type == Class::Punct && curr_type != Class::Punct && !c.is_ascii_digit() {
                    span_end = s;
                    line_width += span_width + blank_width;
                    span_width = 0.0;
                    blank_width = 0.0;
                }
                span_width += char_width;
            }
            if span_width + blank_width + line_width > wrap_width {
                if span_width + blank_width > wrap_width {
                    break;
                }
                return span_end;
            }
            prev_type = curr_type;
            s = next_s;
        }
        if s == 0 && !text.is_empty() {
            return text.chars().next().map(|c| c.len_utf8()).unwrap_or(0);
        }
        s
    }

    /// `ImTextCalcWordWrapNextLineStart`: a wrapped line skips the blanks it broke on, and a newline
    /// is consumed too.
    pub fn word_wrap_next_line_start(text: &str, mut s: usize) -> usize {
        let bytes = text.as_bytes();
        while s < bytes.len() && (bytes[s] == b' ' || bytes[s] == b'\t') {
            s += 1;
        }
        if s < bytes.len() && bytes[s] == b'\n' {
            s += 1;
        }
        s
    }

    /// The wrap branch of `ImFontCalcTextSizeEx`: the widest line and one line height per line.
    pub fn calc_text_size_wrapped(&self, text: &str, size: f32, wrap_width: f32) -> Vec2 {
        let line_height = size;
        let mut text_size = Vec2::default();
        let mut line_width = 0.0f32;
        let mut word_wrap_eol: Option<usize> = None;
        let mut s = 0usize;
        while s < text.len() {
            if wrap_width > 0.0 {
                let eol = match word_wrap_eol {
                    Some(eol) => eol,
                    None => {
                        let eol =
                            s + self.calc_word_wrap_position(&text[s..], wrap_width - line_width);
                        word_wrap_eol = Some(eol);
                        eol
                    }
                };
                if s >= eol {
                    text_size.x = text_size.x.max(line_width);
                    text_size.y += line_height;
                    line_width = 0.0;
                    s = Self::word_wrap_next_line_start(text, s);
                    word_wrap_eol = None;
                    continue;
                }
            }
            let c = text[s..].chars().next().unwrap_or('\0');
            s += c.len_utf8();
            if c == '\n' {
                text_size.x = text_size.x.max(line_width);
                text_size.y += line_height;
                line_width = 0.0;
                continue;
            }
            if c == '\r' {
                continue;
            }
            line_width += self.advance_of(c, size);
        }
        text_size.x = text_size.x.max(line_width);
        if line_width > 0.0 || text_size.y == 0.0 {
            text_size.y += line_height;
        }
        text_size
    }
}
