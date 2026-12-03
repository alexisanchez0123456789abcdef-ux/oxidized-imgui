//! The whole path a caller takes: a `Context` lays out a window, the draw list it leaves behind is
//! rasterized, and the image is written as a PNG. The example `hello` is the human version of this;
//! this test is the one that fails when any link of the chain breaks.

use oxidized_imgui::draw_list::Vec2;
use oxidized_imgui::font_atlas::build_atlas;
use oxidized_imgui::render_cpu::{Image, Texture};
use oxidized_imgui::render_png::write_png;
use oxidized_imgui::render_walk::render_list;
use oxidized_imgui::{Context, Font, WindowFlags, table_flags};

const WIDTH: usize = 200;
const HEIGHT: usize = 150;
const BACKGROUND: [u8; 4] = [40, 40, 40, 255];

fn build_frame() -> (Context, Image) {
    let font_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../misc/fonts/ProggyClean.ttf"
    );
    let ttf = std::fs::read(font_path).expect("the shipped font");
    let codepoints: Vec<u32> = (32u32..127).collect();
    let atlas = build_atlas(&ttf, &codepoints, 13.0, 512, 512, 1).expect("an atlas");
    // The chain that matters is invisible in a draw list: the outlines have to reach the texture.
    let covered = atlas.texture.pixels().iter().filter(|&&p| p > 0).count();
    assert!(covered > 500, "the atlas has only {covered} covered pixels");
    let font = Font::from_atlas(&atlas, 10.0, -4.0);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    // A stroked primitive needs the line table, exactly as in the widgets_basic scenario.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    for _ in 0..2 {
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window_ex(
            "Hello",
            Some(Vec2 { x: 10.0, y: 10.0 }),
            Some(Vec2 { x: 160.0, y: 110.0 }),
            true,
        );
        ctx.text("Hello");
        ctx.checkbox("##off", &mut false);
        ctx.checkbox("##on", &mut true);
        ctx.radio_button("##r1", false);
        ctx.radio_button("##r2", true);
        ctx.progress_bar(0.6, None, None);
        if ctx.begin_table(
            "T",
            2,
            table_flags::ROW_BG | table_flags::BORDERS_INNER_V,
            Vec2 { x: 0.0, y: 0.0 },
        ) {
            ctx.table_setup_column("a", 0, 0.0);
            ctx.table_setup_column("b", 0, 0.0);
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.text("A");
            ctx.table_next_column();
            ctx.text("A");
            ctx.end_table();
        }
        let values = [0.2, 0.9, 0.4, 0.7, 0.1];
        ctx.plot_lines(
            "##plot",
            &values,
            0,
            0.0,
            1.0,
            Some(Vec2 { x: 120.0, y: 30.0 }),
        );
        ctx.end_window();
        ctx.end_frame();
    }
    let mut image = Image::new(WIDTH, HEIGHT);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            image.set(x, y, BACKGROUND);
        }
    }
    (ctx, image)
}

#[test]
fn a_frame_rasterizes_to_an_image_with_content() {
    let (ctx, mut image) = build_frame();
    let stats = render_list(ctx.draw_list(), &mut image, None::<&Texture<'_>>);
    assert!(stats.triangles > 0, "the draw list produced no triangles");
    let painted = (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .filter(|&(x, y)| image.pixel(x, y) != Some(BACKGROUND))
        .count();
    assert!(
        painted > 2000,
        "only {painted} pixels differ from the background"
    );
}

#[test]
fn the_image_is_written_as_a_png() {
    let (ctx, mut image) = build_frame();
    let _ = render_list(ctx.draw_list(), &mut image, None::<&Texture<'_>>);
    // The build directory rather than the machine's temporary one: a test that writes outside the
    // tree fails under a sandbox or a restricted account for reasons unrelated to the code.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-output");
    std::fs::create_dir_all(&dir).expect("output dir");
    let path = dir.join("hello.png");
    write_png(&path, &image).expect("write_png");
    let bytes = std::fs::read(&path).expect("read back");
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A],
        "not a PNG signature"
    );
    assert!(bytes.len() > 100, "the PNG is {} bytes", bytes.len());
}
