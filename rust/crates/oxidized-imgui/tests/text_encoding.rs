//! The UTF-8 text helpers against the reference dump.

use oxidized_imgui::text_encoding::{
    text_count_chars_from_utf8, text_count_utf8_bytes_from_str, text_find_previous_utf8_codepoint,
    text_str_from_utf8, text_str_to_utf8,
};

fn dump(label: &str, bytes: &[u8]) -> String {
    let mut buf = [0u16; 64];
    let count = text_str_from_utf8(&mut buf, bytes);
    let mut out = format!(
        "{label} chars {count} count {} encbytes {} back",
        text_count_chars_from_utf8(bytes),
        text_count_utf8_bytes_from_str(&buf[..count])
    );
    for c in &buf[..count] {
        out.push_str(&format!(" {c}"));
    }
    out.push_str(&format!(
        " prev {}\n",
        text_find_previous_utf8_codepoint(bytes, bytes.len())
    ));
    out
}

#[test]
fn text_encoding_matches_the_reference() {
    let mut port = String::new();
    port.push_str(&dump("ascii", b"Hello"));
    port.push_str(&dump("accented", &[0xC3, 0xB1, b'a']));
    port.push_str(&dump("invalid", &[0xC3]));
    port.push_str(&dump("mixed", b"a\xE2\x82\xACz"));

    let text = [0x41u16, 0xF1, 0x20AC];
    let mut out = [0u8; 16];
    let n = text_str_to_utf8(&mut out, &text);
    port.push_str(&format!("to_utf8 {n}"));
    for byte in &out[..n] {
        port.push_str(&format!(" {byte}"));
    }
    port.push('\n');

    let golden = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/text_encoding.txt"
    ))
    .expect("text encoding golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(port, golden, "the text helpers must match the reference");
}
