//! The `.ini` round trip: the same text the reference parses and writes back, loaded by the port's parser
//! and written by the port's writer.

use oxidized_imgui::Context;

const INI: &str = "[Window][Alpha]\nPos=10,20\nSize=300,200\nCollapsed=0\n\n[Window][Beta]\nPos=40,50\nSize=120,80\nCollapsed=1\n\n[Table][Alpha/Table 0]\nColumnOrder=0\nRefScale=13\n\n";

#[test]
fn loading_and_saving_round_trips_like_the_reference() {
    let mut ctx = Context::new();
    ctx.load_ini_settings(INI);
    let port = ctx.save_ini_settings();
    let golden = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/ini_roundtrip.txt"
    ))
    .expect("ini round trip golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(port, golden, "the ini round trip must match the reference");
}
