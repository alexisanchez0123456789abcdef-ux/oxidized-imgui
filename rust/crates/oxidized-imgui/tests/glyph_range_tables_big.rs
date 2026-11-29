//! The large glyph ranges, compared with the reference dump.
//!
//! They are data, not something rebuilt: `GetGlyphRangesJapanese` keeps single codepoints as their own
//! pair (19968 19968) instead of collapsing adjacent ones, so feeding them to `BuildRanges` would merge
//! them and change the list. What this test checks is the generated tables against the reference dump.

use oxidized_imgui::glyph_range_tables_big::ALL_BIG;

#[test]
fn big_ranges_match_the_reference() {
    let mut port = String::new();
    for (name, ranges) in ALL_BIG {
        port.push_str(name);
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
        "/tests/glyph_range_tables_big.txt"
    ))
    .expect("big ranges golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(port, golden, "the large ranges must match the reference");
}
