//! The `printf` format parser the input widgets use (`imgui_widgets.cpp`): finding the conversion inside a
//! decorated format, trimming the decorations, sanitizing the format for printing and for scanning, and
//! reading the display precision back.

/// `ImParseFormatFindStart`: the start of the first conversion, or `fmt.len()` when there is none. A `%%`
/// is skipped as a literal percent.
pub fn find_start(fmt: &[u8]) -> usize {
    let mut i = 0;
    while i < fmt.len() {
        let c = fmt[i];
        if c == b'%' && fmt.get(i + 1) != Some(&b'%') {
            return i;
        } else if c == b'%' {
            i += 1;
        }
        i += 1;
    }
    i
}

/// `ImParseFormatFindEnd`: the end of the conversion starting at `start`, which is the byte after the
/// type letter. The length modifiers `I`, `L`, `h`, `j`, `l`, `t`, `w` and `z` do not end it.
pub fn find_end(fmt: &[u8], start: usize) -> usize {
    if fmt.get(start) != Some(&b'%') {
        return start;
    }
    let ignored_uppercase = (1u32 << (b'I' - b'A')) | (1u32 << (b'L' - b'A'));
    let ignored_lowercase = (1u32 << (b'h' - b'a'))
        | (1u32 << (b'j' - b'a'))
        | (1u32 << (b'l' - b'a'))
        | (1u32 << (b't' - b'a'))
        | (1u32 << (b'w' - b'a'))
        | (1u32 << (b'z' - b'a'));
    let mut i = start;
    while i < fmt.len() {
        let c = fmt[i];
        if c.is_ascii_uppercase() && (1u32 << (c - b'A')) & ignored_uppercase == 0 {
            return i + 1;
        }
        if c.is_ascii_lowercase() && (1u32 << (c - b'a')) & ignored_lowercase == 0 {
            return i + 1;
        }
        i += 1;
    }
    fmt.len()
}

/// `ImParseFormatTrimDecorations`: the conversion without the text around it, or an empty slice when the
/// format has no conversion.
pub fn trim_decorations(fmt: &[u8]) -> &[u8] {
    let start = find_start(fmt);
    if fmt.get(start) != Some(&b'%') {
        return &fmt[fmt.len()..];
    }
    let end = find_end(fmt, start);
    &fmt[start..end]
}

/// `ImParseFormatSanitizeForPrinting`: drops the custom flags `stb_sprintf` accepts (`'`, `$` and `_`), so
/// the result can be handed to `atof` and friends.
pub fn sanitize_for_printing(fmt: &[u8]) -> Vec<u8> {
    // The reference calls `FindEnd` on the start of the whole string, not on the conversion, so a decorated
    // format (`"hello %.2f"`) yields nothing here. That quirk is kept.
    let start = 0;
    let end = find_end(fmt, start);
    fmt[start..end]
        .iter()
        .copied()
        .filter(|c| *c != b'\'' && *c != b'$' && *c != b'_')
        .collect()
}

/// `ImParseFormatSanitizeForScanning`: also strips the width, the precision and the flags, but only before
/// the type letter, so `%07I64d` keeps its `I64`.
pub fn sanitize_for_scanning(fmt: &[u8]) -> Vec<u8> {
    // Same quirk as `sanitize_for_printing`: the end comes from the start of the string.
    let start = 0;
    let end = find_end(fmt, start);
    let mut out = Vec::new();
    let mut has_type = false;
    for &c in &fmt[start..end] {
        if !has_type && (c.is_ascii_digit() || c == b'.' || c == b'+' || c == b'#') {
            continue;
        }
        has_type |= c.is_ascii_alphabetic();
        if c != b'\'' && c != b'$' && c != b'_' {
            out.push(c);
        }
    }
    out
}

/// `ImAtoi`: reads an optionally signed integer. Returns the value and where it stopped.
fn atoi(src: &[u8], mut i: usize) -> (i32, usize) {
    let mut negative = false;
    if src.get(i) == Some(&b'-') {
        negative = true;
        i += 1;
    }
    if src.get(i) == Some(&b'+') {
        i += 1;
    }
    let mut value: i32 = 0;
    while i < src.len() && src[i].is_ascii_digit() {
        value = value * 10 + (src[i] - b'0') as i32;
        i += 1;
    }
    (if negative { -value } else { value }, i)
}

/// `ImParseFormatPrecision`: the precision the format asks for, `-1` for scientific notation and `g`, and
/// `default_precision` when the format says nothing.
pub fn precision(fmt: &[u8], default_precision: i32) -> i32 {
    let start = find_start(fmt);
    if fmt.get(start) != Some(&b'%') {
        return default_precision;
    }
    let mut i = start + 1;
    while i < fmt.len() && fmt[i].is_ascii_digit() {
        i += 1;
    }
    let mut value = i32::MAX;
    if fmt.get(i) == Some(&b'.') {
        let (parsed, next) = atoi(fmt, i + 1);
        value = parsed;
        i = next;
        if !(0..=99).contains(&value) {
            value = default_precision;
        }
    }
    if fmt.get(i) == Some(&b'e') || fmt.get(i) == Some(&b'E') {
        value = -1;
    }
    if (fmt.get(i) == Some(&b'g') || fmt.get(i) == Some(&b'G')) && value == i32::MAX {
        value = -1;
    }
    if value == i32::MAX {
        default_precision
    } else {
        value
    }
}
