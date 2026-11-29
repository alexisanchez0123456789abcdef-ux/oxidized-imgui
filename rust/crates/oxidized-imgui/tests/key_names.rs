//! The key names and chord spelling against the reference dump.

use oxidized_imgui::key_names::{NAMED_KEY_BEGIN, NAMED_KEY_END, key_chord_name, key_name};

#[test]
fn key_names_match_the_reference() {
    let mut port = String::new();
    for key in NAMED_KEY_BEGIN..NAMED_KEY_END {
        port.push_str(&format!("{key}={}\n", key_name(key)));
    }
    port.push_str(&format!("chord {}\n", key_chord_name(0x1000 | 546)));
    port.push_str(&format!(
        "chord {}\n",
        key_chord_name(0x2000 | 0x4000 | 575)
    ));
    port.push_str(&format!("chord {}\n", key_chord_name(0x1000)));
    port.push_str(&format!("chord {}\n", key_chord_name(524)));
    port.push_str(&format!(
        "chord {}\n",
        key_chord_name(0x1000 | 0x2000 | 0x4000 | 0x8000 | 525)
    ));

    let golden =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/key_names.txt"))
            .expect("key names golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(port, golden, "the key names must match the reference");
}
