//! The printf format parser against the reference dump.

use oxidized_imgui::text_format::{
    find_end, find_start, precision, sanitize_for_printing, sanitize_for_scanning, trim_decorations,
};

fn run(fmt: &str) -> String {
    let bytes = fmt.as_bytes();
    let start = find_start(bytes);
    let end = find_end(bytes, start);
    format!(
        "{fmt} start {start} end {end} deco {} printing {} scanning {} precision {}\n",
        std::str::from_utf8(trim_decorations(bytes)).expect("deco"),
        std::str::from_utf8(&sanitize_for_printing(bytes)).expect("printing"),
        std::str::from_utf8(&sanitize_for_scanning(bytes)).expect("scanning"),
        precision(bytes, 3)
    )
}

#[test]
fn format_parsing_matches_the_reference() {
    let formats = [
        "%.3f",
        "hello %.2f world",
        "%d",
        "%%",
        "100%% of %.0f",
        "%+3.7f",
        "%07I64d",
        "%g",
        "%.4e",
        "no format",
        "%.3f tail",
    ];
    let mut port = String::new();
    for fmt in formats {
        port.push_str(&run(fmt));
    }
    let golden = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/text_format.txt"
    ))
    .expect("text format golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(port, golden, "the format parser must match the reference");
}
