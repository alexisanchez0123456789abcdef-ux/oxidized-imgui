//! A whole frame, from an empty context to a PNG on disk.
//!
//! This is the smallest thing that exercises the port end to end: a `Context` lays a window out,
//! widgets push geometry onto its draw list, the software rasterizer fills an image, and the image is
//! written as a PNG that can be looked at. The text is real: the atlas is built from the outlines in
//! the ProggyClean the repository ships, so "Hello" is drawn from the font file and not from a
//! stand-in.
//!
//! Run it with `cargo run -p oxidized-imgui --example gallery`, and read `target/gallery.png`.

use oxidized_imgui::draw_list::Vec2;
use oxidized_imgui::font_atlas::build_atlas;
use oxidized_imgui::render_cpu::{Image, Texture};
use oxidized_imgui::render_png::write_png;
use oxidized_imgui::render_walk::{RenderStats, render_list};
use oxidized_imgui::{Context, Font, WindowFlags};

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
    // The whole printable range: the labels below are free to say what they like.
    let codepoints: Vec<u32> = (32u32..127).collect();
    let Some(atlas) = build_atlas(&ttf, &codepoints, FONT_SIZE, 512, 512, 1) else {
        eprintln!("the atlas build produced nothing");
        return std::process::ExitCode::from(2);
    };
    let atlas_image = Image::from_atlas_coverage(&atlas.texture);
    // The atlas itself, written next to the frame: the glyphs are only legible if the rasterizer and
    // the packer agree, and this is the file that shows it.
    // Composited over the same grey as the frame: the atlas is white with the coverage in the alpha, so
    // written as it comes it is invisible against a white viewer background.
    let mut atlas_visible = Image::new(atlas_image.width(), atlas_image.height());
    for y in 0..atlas_image.height() {
        for x in 0..atlas_image.width() {
            let src = atlas_image.pixel(x, y).unwrap_or([255, 255, 255, 0]);
            let a = src[3] as u32;
            let mix = |f: u8, b: u8| ((f as u32 * a + b as u32 * (255 - a)) / 255) as u8;
            atlas_visible.set(
                x,
                y,
                [
                    mix(src[0], BACKGROUND[0]),
                    mix(src[1], BACKGROUND[1]),
                    mix(src[2], BACKGROUND[2]),
                    255,
                ],
            );
        }
    }
    let atlas_path = std::path::Path::new("target").join("gallery-atlas.png");
    if let Err(error) = write_png(&atlas_path, &atlas_visible) {
        eprintln!("cannot write {}: {error}", atlas_path.display());
        return std::process::ExitCode::from(2);
    }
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
            Some(Vec2 { x: 8.0, y: 8.0 }),
            Some(Vec2 { x: 384.0, y: 284.0 }),
            true,
        );
        // Every widget family the port has verified, paired per line so the whole sheet fits in one
        // 400x300 sheet, which is the size everybody looks at.
        ctx.text("Widgets");
        ctx.checkbox("Off", &mut false);
        ctx.same_line();
        ctx.checkbox("On", &mut true);
        ctx.radio_button("One", false);
        ctx.same_line();
        ctx.radio_button("Two", true);
        let mut amount = 0.5f32;
        ctx.slider_float("##float", &mut amount, 0.0, 1.0, 150.0);
        ctx.same_line();
        let mut count = 42i32;
        ctx.slider_int("##int", &mut count, 0, 100, 150.0);
        ctx.progress_bar(0.6, None, None);
        let values = [0.2, 0.9, 0.4, 0.7, 0.1];
        ctx.plot_lines(
            "##lines",
            &values,
            0,
            0.0,
            1.0,
            Some(Vec2 { x: 150.0, y: 24.0 }),
        );
        ctx.same_line();
        ctx.plot_histogram(
            "##bars",
            &values,
            0,
            0.0,
            1.0,
            Some(Vec2 { x: 150.0, y: 24.0 }),
        );
        ctx.color_button(
            "##swatch",
            [0.20, 0.60, 0.40, 1.0],
            Some(Vec2 { x: 24.0, y: 18.0 }),
        );
        ctx.same_line();
        ctx.image(
            Vec2 { x: 32.0, y: 20.0 },
            Vec2 { x: 0.60, y: 0.02 },
            Vec2 { x: 0.72, y: 0.06 },
        );
        ctx.same_line();
        ctx.image_button(
            "##ib",
            Vec2 { x: 32.0, y: 20.0 },
            Vec2 { x: 0.60, y: 0.02 },
            Vec2 { x: 0.72, y: 0.06 },
        );
        ctx.separator();
        ctx.selectable("Pick me", false);
        // The list box draws into a child list of its own, and this example renders the host list only,
        // so its rows do not reach the image; the widget itself is verified by the list_box golden.
        if ctx.begin_list_box("##lb", Some(Vec2 { x: 150.0, y: 46.0 })) {
            ctx.selectable("A", false);
            ctx.selectable("B", true);
            ctx.end_list_box();
        }
        ctx.end_window();
        ctx.end_frame();
    }

    let mut image = Image::new(WIDTH, HEIGHT);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            image.set(x, y, BACKGROUND);
        }
    }
    // Every list in display order, the window and its children, which is what a real backend walks.
    let mut stats = RenderStats::default();
    for (_, list) in ctx.render_lists() {
        let walked = render_list(
            &list,
            &mut image,
            Some(&Texture {
                image: &atlas_image,
            }),
        );
        stats.triangles += walked.triangles;
        stats.callbacks += walked.callbacks;
    }
    let path = std::path::PathBuf::from("target/gallery.png");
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
