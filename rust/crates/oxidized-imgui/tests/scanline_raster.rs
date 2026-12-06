//! The scanline rasterizer against the reference's own `stbtt__rasterize`.
//!
//! `scanline_raster.txt` is the output of `rust/tools/ranges/stb_scanline_probe.cpp`, which includes
//! `imstb_truetype.h` and rasterizes a handful of synthetic shapes with the reference's rasterizer.
//! This test builds the same shapes, turns them into edges the same way the atlas does, and compares
//! the bitmaps byte for byte.
//!
//! It exists because a glyph's finished bitmap was the only thing compared before, and when it did not
//! match there was nothing smaller to point at: the outline, the edges, the box and the scale all
//! agreed with the reference and the pixels still did not.

use oxidized_imgui::raster_glyph::{RasterParams, edges_from_curves};
use oxidized_imgui::rasterize::rasterize;
use oxidized_imgui::truetype_curves::{FlattenedCurves, Point};

/// What the reference printed.
const GOLDEN: &str = include_str!("scanline_raster.txt");

/// A shape: the points of one or more closed contours, in pixels.
struct Shape {
    name: &'static str,
    width: usize,
    height: usize,
    contours: &'static [&'static [(f32, f32)]],
}

const SHAPES: &[Shape] = &[
    // A one pixel wide vertical bar: the fill of a vertical edge on both sides.
    Shape {
        name: "bar",
        width: 4,
        height: 8,
        contours: &[&[(1.0, 0.0), (1.0, 8.0), (2.0, 8.0), (2.0, 0.0)]],
    },
    // A two pixel wide bar and a bar that starts away from the edge, to see where the fill lands.
    Shape {
        name: "bar2",
        width: 6,
        height: 8,
        contours: &[&[(1.0, 0.0), (1.0, 8.0), (3.0, 8.0), (3.0, 0.0)]],
    },
    Shape {
        name: "bar3",
        width: 6,
        height: 8,
        contours: &[&[(2.0, 0.0), (2.0, 8.0), (3.0, 8.0), (3.0, 0.0)]],
    },
    // A one pixel tall horizontal bar.
    Shape {
        name: "hbar",
        width: 8,
        height: 4,
        contours: &[&[(0.0, 1.0), (8.0, 1.0), (8.0, 2.0), (0.0, 2.0)]],
    },
    // A diagonal edge crossing several pixels.
    Shape {
        name: "diag",
        width: 6,
        height: 6,
        contours: &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]],
    },
    // A square with a hole: two contours, which is the winding the zero's dots rely on.
    Shape {
        name: "hole",
        width: 8,
        height: 8,
        contours: &[
            &[(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)],
            &[(2.0, 2.0), (2.0, 6.0), (6.0, 6.0), (6.0, 2.0)],
        ],
    },
    // The same two contours in the other orientation, which must give the same picture.
    Shape {
        name: "hole_flipped",
        width: 8,
        height: 8,
        contours: &[
            &[(0.0, 0.0), (0.0, 8.0), (8.0, 8.0), (8.0, 0.0)],
            &[(2.0, 2.0), (6.0, 2.0), (6.0, 6.0), (2.0, 6.0)],
        ],
    },
    // A small triangle with a fractional edge.
    Shape {
        name: "tri",
        width: 6,
        height: 6,
        contours: &[&[(1.0, 1.0), (4.0, 1.0), (1.0, 4.0)]],
    },
];

fn run() -> String {
    let mut out = String::new();
    for shape in SHAPES {
        let mut points = Vec::new();
        let mut contour_lengths = Vec::new();
        for contour in shape.contours {
            contour_lengths.push(contour.len());
            for (x, y) in *contour {
                points.push(Point { x: *x, y: *y });
            }
        }
        let curves = FlattenedCurves {
            points,
            contour_lengths,
        };
        // The reference is called with a scale of one and no shift, which is what these parameters say.
        let params = RasterParams {
            scale_x: 1.0,
            scale_y: 1.0,
            shift_x: 0.0,
            shift_y: 0.0,
            vsubsample: 1.0,
            invert: false,
        };
        let edges = edges_from_curves(&curves, &params);
        let bitmap = rasterize(&edges, shape.width, shape.height, 0.0, 0.0);
        out.push_str(&format!(
            "shape {} {} {}\n",
            shape.name, shape.width, shape.height
        ));
        for y in 0..shape.height {
            for x in 0..shape.width {
                out.push_str(&format!("{:02x}", bitmap[y * shape.width + x]));
            }
            out.push('\n');
        }
    }
    out
}

#[test]
fn the_scanline_rasterizer_matches_the_reference() {
    let produced = run();
    let expected = GOLDEN.replace("\r\n", "\n");
    if produced != expected {
        let produced_lines: Vec<&str> = produced.lines().collect();
        let expected_lines: Vec<&str> = expected.lines().collect();
        for (index, (mine, reference)) in
            produced_lines.iter().zip(expected_lines.iter()).enumerate()
        {
            if mine != reference {
                panic!("line {index} differs\n  port      {mine}\n  reference {reference}");
            }
        }
        panic!(
            "the dumps have different lengths: port {}, reference {}",
            produced_lines.len(),
            expected_lines.len()
        );
    }
}
