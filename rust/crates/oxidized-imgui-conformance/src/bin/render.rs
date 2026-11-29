//! Renders one or more scenarios to PNG files, so the port can be looked at.
//!
//! The dump binary prints the draw list; this one draws it. It walks the list with the software
//! rasterizer and writes the image next to the build output, which is the only way to notice the things
//! a draw-list comparison does not show: a shape in the wrong place, a clip that cuts the wrong half, a
//! colour that is the wrong way round.
//!
//! The image starts **opaque** grey rather than transparent. A draw list leaves most of its texture
//! unwritten, and a PNG with alpha is composited over white by every viewer, which hides a near-white
//! widget completely; the background is what makes the picture reviewable by eye.

use std::process::ExitCode;

use oxidized_imgui::render_cpu::{Image, Texture};
use oxidized_imgui::render_png::write_png;
use oxidized_imgui::render_walk::render_list;
use oxidized_imgui_conformance::{SCENARIOS, scene};

/// The size every scenario is rendered at. The draw lists are built for a 1920 by 1080 virtual window;
/// this crops the top left corner, which is where the scenarios put their content.
const WIDTH: usize = 640;
const HEIGHT: usize = 480;

/// The background the render is composited over: dark enough that a near-white widget reads against it.
const BACKGROUND: [u8; 4] = [40, 40, 40, 255];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let names: Vec<String> = if args.is_empty() {
        SCENARIOS.iter().map(|name| name.to_string()).collect()
    } else {
        args
    };
    let out_dir = std::path::Path::new("target").join("render");
    if let Err(error) = std::fs::create_dir_all(&out_dir) {
        eprintln!("cannot create {}: {error}", out_dir.display());
        return ExitCode::from(2);
    }
    let mut written = 0usize;
    for name in names {
        let Some(list) = scene(&name) else {
            eprintln!("unknown scenario: {name}");
            return ExitCode::from(2);
        };
        let mut image = Image::new(WIDTH, HEIGHT);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                image.set(x, y, BACKGROUND);
            }
        }
        // No texture: every triangle samples white, so what shows is the geometry and the vertex
        // colours. Text comes out as solid blocks and that is stated rather than hidden.
        let stats = render_list(&list, &mut image, None::<&Texture<'_>>);
        let path = out_dir.join(format!("{name}.png"));
        match write_png(&path, &image) {
            Ok(()) => {
                println!(
                    "{}: {} triangles, {} callbacks skipped -> {}",
                    name,
                    stats.triangles,
                    stats.callbacks,
                    path.display()
                );
                written += 1;
            }
            Err(error) => {
                eprintln!("cannot write {}: {error}", path.display());
                return ExitCode::from(2);
            }
        }
    }
    println!("{written} image(s) in {}", out_dir.display());
    ExitCode::SUCCESS
}
