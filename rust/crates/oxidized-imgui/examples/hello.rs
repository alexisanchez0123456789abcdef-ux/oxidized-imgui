//! A whole frame, from an empty context to a PNG on disk.
//!
//! This is the smallest thing that exercises the port end to end: a `Context` lays a window out,
//! widgets push geometry onto its draw list, the software rasterizer fills an image, and the image is
//! written as a PNG that can be looked at. The text is real: the atlas is built from the outlines in
//! the ProggyClean the repository ships, so "Hello" is drawn from the font file and not from a
//! stand-in.
//!
//! Run it with `cargo run -p oxidized-imgui --example hello`, and read `target/hello.png`.

use oxidized_imgui::draw_list::Vec2;
use oxidized_imgui::font_atlas::build_atlas;
use oxidized_imgui::render_cpu::{Image, Texture};
use oxidized_imgui::render_png::write_png;
use oxidized_imgui::render_walk::render_list;
use oxidized_imgui::{Context, Font, WindowFlags, table_flags};

const WIDTH: usize = 400;
const HEIGHT: usize = 300;
/// Opaque, so a near-white shape is judged against a known background rather than the viewer's.
const BACKGROUND: [u8; 4] = [40, 40, 40, 255];
/// The size the glyphs are rasterized at, and the metrics the layout uses for them.
const FONT_SIZE: f32 = 13.0;
const FONT_ASCENT: f32 = 10.0;
const FONT_DESCENT: f32 = -4.0;

fn main() -> std::process::ExitCode {
    // A real font: the repo ships ProggyClean, and the atlas is built from its outlines, so the
    // glyphs in the image are the ones in the file rather than a stand-in.
    let font_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../misc/fonts/ProggyClean.ttf"
    );
    let ttf = match std::fs::read(font_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("cannot read the font: {error}");
            return std::process::ExitCode::from(2);
        }
    };
    let text = "Hello";
    let codepoints: Vec<u32> = text.chars().map(u32::from).collect();
    let Some(atlas) = build_atlas(&ttf, &codepoints, FONT_SIZE, 256, 256, 1) else {
        eprintln!("the atlas build produced nothing");
        return std::process::ExitCode::from(2);
    };
    let atlas_image = Image::from_atlas_coverage(&atlas.texture);
    let font = Font::from_atlas(&atlas, FONT_ASCENT, FONT_DESCENT);

    let mut ctx = Context::new();
    ctx.set_font_for_drawing(font);
    // The check mark is an anti-aliased polyline: without the line table any stroked primitive
    // panics. `[[0.0, 1.0, 0.0, 1.0]; 64]` is the flat stand-in a caller without an atlas uses.
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    // Two frames: the first lays the window out, and the second one is what gets drawn.
    for _ in 0..2 {
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window_ex(
            "Hello",
            Some(Vec2 { x: 20.0, y: 20.0 }),
            Some(Vec2 { x: 320.0, y: 220.0 }),
            true,
        );
        ctx.text("Hello");
        ctx.checkbox("##off", &mut false);
        ctx.checkbox("##on", &mut true);
        ctx.radio_button("##r1", false);
        ctx.radio_button("##r2", true);
        ctx.progress_bar(0.6, None, None);
        // A table: borders and alternating row backgrounds, cells left empty so no font is needed.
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
            ctx.dummy(Vec2 { x: 20.0, y: 14.0 });
            ctx.table_next_column();
            ctx.dummy(Vec2 { x: 20.0, y: 14.0 });
            ctx.table_next_row();
            ctx.table_next_column();
            ctx.dummy(Vec2 { x: 20.0, y: 14.0 });
            ctx.table_next_column();
            ctx.dummy(Vec2 { x: 20.0, y: 14.0 });
            ctx.end_table();
        }
        // A plot: the polyline every segment of, which is where the anti-aliased line table shows.
        let values = [0.2, 0.9, 0.4, 0.7, 0.1];
        ctx.plot_lines(
            "##plot",
            &values,
            0,
            0.0,
            1.0,
            Some(Vec2 { x: 160.0, y: 40.0 }),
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
    let stats = render_list(
        ctx.draw_list(),
        &mut image,
        Some(&Texture {
            image: &atlas_image,
        }),
    );

    let path = std::path::Path::new("target").join("hello.png");
    if let Some(parent) = path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            eprintln!("cannot create {}: {error}", parent.display());
            return std::process::ExitCode::from(2);
        }
    }
    if let Err(error) = write_png(&path, &image) {
        eprintln!("cannot write {}: {error}", path.display());
        return std::process::ExitCode::from(2);
    }
    println!(
        "{}: {} triangles, {} skipped callbacks",
        path.display(),
        stats.triangles,
        stats.callbacks
    );
    std::process::ExitCode::SUCCESS
}
