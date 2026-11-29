//! End to end: an outline becomes edges, a bitmap, and pixels inside an atlas.
//!
//! The font modules are unit tested one by one; this walks the whole chain once, because a piece can be
//! right on its own and still not compose: the outline is flattened, the edges are built, the rasterizer
//! produces alpha, the atlas packer reserves a rectangle, and the bitmap is copied into the atlas at
//! that rectangle. If any of those disagree about coordinates or orientation, the atlas ends up empty or
//! shifted, and this test says so.

use oxidized_imgui::atlas_pack::AtlasPacker;
use oxidized_imgui::raster_glyph::{RasterParams, rasterize_outline};
use oxidized_imgui::truetype_curves::{Vertex, flatten_curves};

/// A square outline in outline units, the shape a stem of a glyph has.
fn square(size: f32) -> oxidized_imgui::truetype_curves::FlattenedCurves {
    let outline = [
        Vertex::mv(0.0, 0.0),
        Vertex::line(size, 0.0),
        Vertex::line(size, size),
        Vertex::line(0.0, size),
    ];
    flatten_curves(&outline, 1.0)
}

/// The whole chain: outline to atlas pixels.
#[test]
fn an_outline_reaches_the_atlas_pixels() {
    // The bitmap is larger than the outline on purpose: a square from the origin covers its own first
    // pixel, so the "outside" check needs a margin around it.
    let size = 8usize;
    let bitmap = rasterize_outline(&square(6.0), size, size, 0.0, 0.0, &RasterParams::default());
    assert_eq!(bitmap.len(), size * size);
    assert_eq!(bitmap[3 * size + 3], 255, "the middle of the square");
    assert_eq!(bitmap[0], 255, "the square starts at the origin");
    assert_eq!(bitmap[7 * size + 7], 0, "the far corner is outside it");

    // An atlas big enough for a few glyphs, with the padding the reference uses by default.
    let mut packer = AtlasPacker::new(64, 64, 1);
    let rect = packer.add_rect(size as u32, size as u32).expect("room");
    assert_eq!((rect.w, rect.h), (size as u32, size as u32));

    // Copy the bitmap into the atlas at the packed position, the way the atlas build does.
    let mut atlas = vec![0u8; 64 * 64];
    for y in 0..size {
        for x in 0..size {
            let atlas_x = rect.x as usize + x;
            let atlas_y = rect.y as usize + y;
            atlas[atlas_y * 64 + atlas_x] = bitmap[y * size + x];
        }
    }
    let middle = (rect.y as usize + 3) * 64 + rect.x as usize + 3;
    assert_eq!(atlas[middle], 255, "the glyph landed in the atlas");
    assert_eq!(atlas[63 * 64 + 63], 0, "the atlas is empty around it");
}

/// Two glyphs packed into one atlas do not overwrite each other, which is the property the whole packing
/// layer exists for.
#[test]
fn two_glyphs_share_the_atlas_without_overwriting() {
    let mut packer = AtlasPacker::new(32, 32, 1);
    let first = packer.add_rect(5, 5).expect("room");
    let second = packer.add_rect(5, 5).expect("room");
    let apart = first.x + first.w <= second.x
        || second.x + second.w <= first.x
        || first.y + first.h <= second.y
        || second.y + second.h <= first.y;
    assert!(apart, "{first:?} and {second:?} must not overlap");
    let mut atlas = vec![0u8; 32 * 32];
    atlas[(first.y as usize) * 32 + first.x as usize] = 255;
    atlas[(second.y as usize) * 32 + second.x as usize] = 128;
    assert_eq!(atlas[first.y as usize * 32 + first.x as usize], 255);
    assert_eq!(atlas[second.y as usize * 32 + second.x as usize], 128);
}

/// The rasterizer and the atlas agree on the shape of the data: one byte per pixel, row major, which is
/// what the atlas texture stores.
#[test]
fn the_bitmap_layout_matches_the_atlas_layout() {
    let width = 6usize;
    let bitmap = rasterize_outline(
        &square(4.0),
        width,
        width,
        0.0,
        0.0,
        &RasterParams::default(),
    );
    assert_eq!(bitmap.len(), width * width);
    // The square spans the first four pixels of each axis, so the last row's first pixel is inside it
    // and the last row's last pixel is outside: that is only true if the rows run top to bottom.
    assert_eq!(bitmap[0], 255, "the outline starts at the origin");
    assert_eq!(bitmap[3 * width], 255, "still inside on the fourth row");
    assert_eq!(
        bitmap[(width - 1) * width + width - 1],
        0,
        "the far corner is outside"
    );
}
