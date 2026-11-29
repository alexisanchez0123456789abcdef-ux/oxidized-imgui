//! The renderer's own goldens: a rendered scenario, fingerprinted.
//!
//! The text goldens compare draw lists against the reference's output. These compare **pixels** against
//! the port's own previous output, which is a different promise and worth stating: they do not say the
//! port matches the reference, they say the port draws today what it drew when the golden was taken. That
//! is what catches a regression in the rasterizer, the walk or the atlas — the three pieces the text
//! goldens cannot see.
//!
//! The reference's own rendering is the better oracle and is out of reach for now: the scenario draw
//! lists carry texture coordinates from the reference's atlas layout, and the port's atlas packs the same
//! glyphs to a different layout (measured: the reference puts `H` at u 0.9707, the port at 0.4336), so
//! sampling the port's texture with the reference's coordinates draws the wrong glyph. Until that packing
//! is replicated, a port-owned golden is the honest way to pin the pixels.
//!
//! Run with `RENDER_GOLDEN=write` to regenerate the file.

use std::collections::BTreeMap;
use std::path::PathBuf;

use oxidized_imgui::render_cpu::Image;
use oxidized_imgui::render_walk::render_list;
use oxidized_imgui_conformance::scene;
use oxidized_imgui_conformance::sha256::hex_digest;

const WIDTH: usize = 320;
const HEIGHT: usize = 240;

fn scenario_names() -> Vec<&'static str> {
    // The primitives are the shapes the rasterizer and the walk have to get right.
    vec![
        "rect_filled",
        "aa_line",
        "rect_stroke",
        "aa_bevel",
        "aa_border",
        "aa_polyline",
    ]
}

fn golden_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("render_golden.txt")
}

/// Render a scenario over the same opaque background the renderer's binary uses and return its digest.
fn render_digest(name: &str) -> Option<(String, usize)> {
    let list = scene(name)?;
    let mut image = Image::new(WIDTH, HEIGHT);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            image.set(x, y, [40, 40, 40, 255]);
        }
    }
    let stats = render_list(&list, &mut image, None);
    Some((hex_digest(image.pixels()), stats.triangles))
}

fn read_golden() -> BTreeMap<String, (String, usize)> {
    let Ok(text) = std::fs::read_to_string(golden_path()) else {
        return BTreeMap::new();
    };
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(name), Some(triangles), Some(digest)) =
            (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if let Ok(triangles) = triangles.parse::<usize>() {
            out.insert(name.to_string(), (digest.to_string(), triangles));
        }
    }
    out
}

/// Every scenario renders to the digest and triangle count the golden records.
#[test]
fn the_rendered_scenarios_match_their_goldens() {
    let write = std::env::var("RENDER_GOLDEN").as_deref() == Ok("write");
    let goldens = read_golden();
    let mut lines = Vec::new();
    let mut compared = 0usize;
    for name in scenario_names() {
        let Some((digest, triangles)) = render_digest(name) else {
            panic!("the scenario {name} exists in the dump binary and must render");
        };
        lines.push(format!("{name} {triangles} {digest}"));
        if write {
            continue;
        }
        let Some((expected, expected_triangles)) = goldens.get(name) else {
            panic!("no golden for {name}; run with RENDER_GOLDEN=write");
        };
        assert_eq!(
            &triangles, expected_triangles,
            "{name} draws a different number of triangles than its golden records"
        );
        assert_eq!(
            &digest, expected,
            "{name} renders different pixels than its golden records"
        );
        compared += 1;
    }
    if write {
        let mut text = String::from(
            "# A rendered scenario's fingerprint: name, triangles, SHA-256 of the RGBA pixels.\n\
             # These pin the port's own output, not the reference's: see the module comment.\n\
             # Regenerate with RENDER_GOLDEN=write cargo test -p oxidized-imgui-conformance --test render_golden\n",
        );
        for line in &lines {
            text.push_str(line);
            text.push('\n');
        }
        std::fs::write(golden_path(), text).expect("write the golden file");
        println!("wrote {} goldens", lines.len());
    } else {
        assert_eq!(compared, scenario_names().len(), "every scenario compared");
    }
}

/// The golden file is not stale: every scenario it records is still rendered here, so a scenario cannot be
/// dropped from the test and leave its line behind.
#[test]
fn the_golden_file_has_no_extra_scenarios() {
    if std::env::var("RENDER_GOLDEN").as_deref() == Ok("write") {
        return;
    }
    let goldens = read_golden();
    for name in goldens.keys() {
        assert!(
            scenario_names().contains(&name.as_str()),
            "the golden records {name}, which the test no longer renders"
        );
    }
}
