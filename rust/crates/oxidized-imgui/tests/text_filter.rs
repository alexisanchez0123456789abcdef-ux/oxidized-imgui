//! `ImGuiTextFilter` against the reference dump.

use oxidized_imgui::text_filter::TextFilter;

#[test]
fn text_filter_matches_the_reference() {
    let cases = [
        ("abc", "abc"),
        ("abc", "xabcx"),
        ("abc", "ab"),
        ("ABC", "xxabcxx"),
        ("abc def", "abc def"),
        ("abc def", "abc x"),
        ("abc -def", "abc"),
        ("abc -def", "abc def"),
        ("-def", "anything"),
        ("-def", "definitely"),
        ("abc,def", "def"),
        ("abc,def", "defghi"),
        ("abc def,ghi", "ghi"),
        ("abc def,ghi", "abc"),
        ("\"abc def\"", "xx abc def yy"),
        ("\"abc def\"", "abc"),
        ("", "anything"),
        ("   ", "anything"),
        ("abc,", "abc"),
        ("a b,c", "a b"),
        ("a b,c", "c"),
    ];
    let mut port = String::new();
    for (filter, text) in cases {
        let f = TextFilter::with_filter(filter);
        let pass = if f.pass_filter(text) { 1 } else { 0 };
        port.push_str(&format!("{filter} | {text} -> {pass}\n"));
    }
    let golden = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/text_filter.txt"
    ))
    .expect("text filter golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(port, golden, "the text filter must match the reference");
}
