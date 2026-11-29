//! The rasterizer, judged by the pixels it writes rather than by the draw list it is given.
//!
//! Every other test compares geometry; this one compares the result. A triangle covers the pixels its
//! edges contain and no others, a full cover writes the vertex colour exactly, and a clip really clips.

use oxidized_imgui::draw_list::{DrawVert, Vec2};
use oxidized_imgui::render_cpu::{self, Image, Texture};

const SIZE: usize = 32;
const OPAQUE_RED: u32 = 0xFF00_00FF;
const RED_PIXEL: Option<[u8; 4]> = Some([0xFF, 0x00, 0x00, 0xFF]);
const BACKGROUND: [u8; 4] = [0, 0, 0, 255];
const FULL_CLIP: (f32, f32, f32, f32) = (0.0, 0.0, SIZE as f32, SIZE as f32);

fn vertex(x: f32, y: f32, col: u32) -> DrawVert {
    DrawVert {
        pos: Vec2 { x, y },
        uv: Vec2 { x: 0.0, y: 0.0 },
        col,
    }
}

fn image() -> Image {
    let mut image = Image::new(SIZE, SIZE);
    for y in 0..SIZE {
        for x in 0..SIZE {
            image.set(x, y, BACKGROUND);
        }
    }
    image
}

fn draw(image: &mut Image, clip: (f32, f32, f32, f32), points: [(f32, f32); 3]) {
    let a = vertex(points[0].0, points[0].1, OPAQUE_RED);
    let b = vertex(points[1].0, points[1].1, OPAQUE_RED);
    let c = vertex(points[2].0, points[2].1, OPAQUE_RED);
    render_cpu::triangle(image, clip, [&a, &b, &c], None::<&Texture<'_>>);
}

/// A right triangle with its right angle at the origin: (0,0), (16,0), (0,16).
const CORNER: [(f32, f32); 3] = [(0.0, 0.0), (16.0, 0.0), (0.0, 16.0)];

#[test]
fn a_full_cover_writes_the_vertex_colour() {
    let mut canvas = image();
    draw(&mut canvas, FULL_CLIP, CORNER);
    assert_eq!(
        canvas.pixel(2, 2),
        RED_PIXEL,
        "the inside of the triangle is the vertex colour"
    );
}

#[test]
fn nothing_outside_the_triangle_is_touched() {
    let mut canvas = image();
    draw(&mut canvas, FULL_CLIP, CORNER);
    assert_eq!(canvas.pixel(30, 30), Some(BACKGROUND), "the far corner");
    assert_eq!(
        canvas.pixel(15, 15),
        Some(BACKGROUND),
        "beyond the hypotenuse"
    );
    assert_ne!(
        canvas.pixel(1, 14),
        Some(BACKGROUND),
        "just inside the hypotenuse"
    );
}

#[test]
fn the_clip_rect_decides_what_is_written() {
    let mut canvas = image();
    draw(&mut canvas, (0.0, 0.0, 4.0, 4.0), CORNER);
    assert_eq!(
        canvas.pixel(1, 1),
        RED_PIXEL,
        "inside both the triangle and the clip"
    );
    assert_eq!(
        canvas.pixel(6, 1),
        Some(BACKGROUND),
        "inside the triangle, outside the clip"
    );
}

#[test]
fn a_degenerate_triangle_covers_nothing() {
    let mut canvas = image();
    draw(
        &mut canvas,
        FULL_CLIP,
        [(4.0, 4.0), (8.0, 4.0), (12.0, 4.0)],
    );
    assert_eq!(
        canvas.pixel(8, 4),
        Some(BACKGROUND),
        "a flat triangle has no area"
    );
}
