//! The style colour names against the reference dump.

use oxidized_imgui::style_colors::{COLOR_NAMES, style_color_name};

#[test]
fn style_color_names_match_the_reference() {
    let mut port = String::new();
    for index in 0..COLOR_NAMES.len() {
        port.push_str(&format!("{index}={}\n", style_color_name(index)));
    }
    port.push_str(&format!("past={}\n", style_color_name(COLOR_NAMES.len())));
    let golden = format!(
        "{}past=Unknown\n",
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/style_colors.txt"
        ))
        .expect("style colour golden")
        .replace("\r\n", "\n")
    );
    assert_eq!(
        port, golden,
        "the style colour names must match the reference"
    );
}
