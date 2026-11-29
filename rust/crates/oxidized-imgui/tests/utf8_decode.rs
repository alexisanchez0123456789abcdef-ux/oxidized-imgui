//! How the ranges builder decodes malformed UTF-8: the reference has its own error arithmetic, so these
//! cases are compared with a dump of the reference rather than with an expectation.

use oxidized_imgui::glyph_ranges::GlyphRangesBuilder;

#[test]
fn malformed_utf8_decodes_like_the_reference() {
    let cases: [(&str, &[u8]); 7] = [
        ("continuation", &[0x80]),
        ("truncated2", &[0xC3]),
        ("truncated3", &[0xE2, 0x82]),
        ("fourbyte", &[0xF0, 0x9F, 0x98, 0x80]),
        ("mixed", &[0xC3, 0xB1, 0xFF]),
        ("overlong", &[0xC1, 0x81]),
        ("badcont", &[0xE2, 0x28, 0xA1]),
    ];
    let mut port = String::new();
    for (label, bytes) in cases {
        let mut builder = GlyphRangesBuilder::new();
        builder.add_text_bytes(bytes);
        let ranges = builder.build_ranges();
        port.push_str(label);
        for value in ranges {
            port.push_str(&format!(" {value}"));
        }
        port.push('\n');
    }
    let golden = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/utf8_decode.txt"
    ))
    .expect("utf8 decode golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(
        port, golden,
        "malformed UTF-8 must decode like the reference"
    );
}
