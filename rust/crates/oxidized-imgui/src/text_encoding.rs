//! The UTF-8 text helpers (`imgui.cpp`): converting between the reference's 16 bit `ImWchar` strings and
//! UTF-8 bytes, counting characters and bytes, and stepping back to the previous codepoint.
//!
//! They all go through `ImTextCharFromUtf8`, so a malformed sequence becomes the replacement character
//! with the reference's own byte count.

use crate::glyph_ranges::text_char_from_utf8;

/// `ImTextStrFromUtf8`: decodes into `ImWchar`s, leaving room for the terminator.
pub fn text_str_from_utf8(buf: &mut [u16], text: &[u8]) -> usize {
    let mut count = 0;
    let mut i = 0;
    // `buf_out < buf_end - 1`: one slot stays for the zero.
    while count + 1 < buf.len() && i < text.len() && text[i] != 0 {
        let (c, len) = text_char_from_utf8(&text[i..]);
        buf[count] = c as u16;
        count += 1;
        i += len.max(1);
    }
    if count < buf.len() {
        buf[count] = 0;
    }
    count
}

/// `ImTextCountCharsFromUtf8`.
pub fn text_count_chars_from_utf8(text: &[u8]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < text.len() && text[i] != 0 {
        let (_, len) = text_char_from_utf8(&text[i..]);
        count += 1;
        i += len.max(1);
    }
    count
}

/// `ImTextCharToUtf8`: encodes one codepoint; returns how many bytes it wrote, zero when the codepoint
/// is not valid Unicode.
pub fn text_char_to_utf8(buf: &mut [u8], c: u32) -> usize {
    let needed = if c < 0x80 {
        1
    } else if c < 0x800 {
        2
    } else if c < 0x10000 {
        3
    } else if c <= 0x10FFFF {
        4
    } else {
        return 0;
    };
    if buf.len() < needed {
        return 0;
    }
    match needed {
        1 => buf[0] = c as u8,
        2 => {
            buf[0] = 0xC0 + (c >> 6) as u8;
            buf[1] = 0x80 + (c & 0x3f) as u8;
        }
        3 => {
            buf[0] = 0xE0 + (c >> 12) as u8;
            buf[1] = 0x80 + ((c >> 6) & 0x3f) as u8;
            buf[2] = 0x80 + (c & 0x3f) as u8;
        }
        _ => {
            buf[0] = 0xF0 + (c >> 18) as u8;
            buf[1] = 0x80 + ((c >> 12) & 0x3f) as u8;
            buf[2] = 0x80 + ((c >> 6) & 0x3f) as u8;
            buf[3] = 0x80 + (c & 0x3f) as u8;
        }
    }
    needed
}

/// `ImTextCountUtf8BytesFromChar` for one codepoint. Invalid codepoints report three bytes, like the
/// reference's last branch.
pub fn text_count_utf8_bytes_from_codepoint(c: u32) -> usize {
    if c < 0x80 {
        1
    } else if c < 0x800 {
        2
    } else if c < 0x10000 {
        3
    } else if c <= 0x10FFFF {
        4
    } else {
        3
    }
}

/// `ImTextCountUtf8BytesFromChar` for the character at the start of a UTF-8 sequence, which is the
/// decoder's own byte count.
pub fn text_count_utf8_bytes_from_char(bytes: &[u8]) -> usize {
    text_char_from_utf8(bytes).1
}

/// `ImTextStrToUtf8`: encodes `ImWchar`s into UTF-8 bytes, leaving room for the terminator.
pub fn text_str_to_utf8(buf: &mut [u8], text: &[u16]) -> usize {
    let mut written = 0;
    for &c in text {
        if c == 0 || written + 1 >= buf.len() {
            break;
        }
        let c = c as u32;
        if c < 0x80 {
            buf[written] = c as u8;
            written += 1;
        } else {
            let room = buf.len() - written - 1;
            let n = text_char_to_utf8(&mut buf[written..], c);
            if n == 0 || n > room {
                break;
            }
            written += n;
        }
    }
    if written < buf.len() {
        buf[written] = 0;
    }
    written
}

/// `ImTextCountUtf8BytesFromStr`.
pub fn text_count_utf8_bytes_from_str(text: &[u16]) -> usize {
    let mut count = 0;
    for &c in text {
        if c == 0 {
            break;
        }
        let c = c as u32;
        count += if c < 0x80 {
            1
        } else {
            text_count_utf8_bytes_from_codepoint(c)
        };
    }
    count
}

/// `ImTextFindPreviousUtf8Codepoint`: steps back to the start of the previous codepoint.
pub fn text_find_previous_utf8_codepoint(text: &[u8], from: usize) -> usize {
    let mut p = from.min(text.len());
    while p > 0 {
        p -= 1;
        if text[p] & 0xC0 != 0x80 {
            return p;
        }
    }
    0
}
