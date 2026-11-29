//! `imstb_truetype.h`: `stbtt__rasterize`'s edge builder, the step between a flattened outline and the
//! scanline walk.
//!
//! A flattened contour is a closed polygon; the builder turns each of its sides into an `Edge`, skipping
//! the horizontal ones (they cover no area between two scanlines) and orienting the rest so the walk can
//! treat them uniformly. That orientation is what the reference records in the edge's `invert` flag, and
//! it is why a hand-written edge list with the wrong flags fills the complement of the shape instead of
//! the shape: the flag is not a property of the glyph, it is what the builder derives from the order the
//! contour's points come in.

use crate::raster_coverage::Edge;
use crate::rasterize::rasterize;
use crate::truetype_curves::FlattenedCurves;

/// What `stbtt__rasterize` takes besides the outline: the scale, the shift and the sampling.
#[derive(Clone, Copy, Debug)]
pub struct RasterParams {
    /// Horizontal scale from outline units to pixels.
    pub scale_x: f32,
    /// Vertical scale from outline units to pixels.
    pub scale_y: f32,
    /// Horizontal shift in pixels, applied after the scale.
    pub shift_x: f32,
    /// Vertical shift in pixels, applied after the scale.
    pub shift_y: f32,
    /// `vsubsample`: how many scanlines each pixel row is sampled with. The reference's version two
    /// rasterizer always uses one; higher values belong to the oversampled approach.
    pub vsubsample: f32,
    /// `invert`: whether the outline's y axis points the other way, which flips the vertical scale.
    pub invert: bool,
}

impl Default for RasterParams {
    /// The parameters a glyph bitmap uses: no scaling, no shift, one sample per row.
    fn default() -> Self {
        Self {
            scale_x: 1.0,
            scale_y: 1.0,
            shift_x: 0.0,
            shift_y: 0.0,
            vsubsample: 1.0,
            invert: false,
        }
    }
}

/// `stbtt__rasterize`'s edge list: every closed side of every contour, oriented and scaled.
///
/// `invert` here is the parameter the caller passes to `stbtt__rasterize` (zero for glyphs), not the
/// per-edge flag the builder derives from the contour's order; the two share a name in the reference and
/// keeping the distinction explicit is the point of this signature.
pub fn edges_from_curves(curves: &FlattenedCurves, params: &RasterParams) -> Vec<Edge> {
    let y_scale = if params.invert {
        -params.scale_y
    } else {
        params.scale_y
    };
    let mut edges = Vec::new();
    let mut start = 0usize;
    for &count in &curves.contour_lengths {
        let points = &curves.points[start..start + count];
        start += count;
        if points.len() < 2 {
            continue;
        }
        // `j` starts at the last point so the closing side is emitted too.
        let mut previous = points.len() - 1;
        for current in 0..points.len() {
            let (from, to) = (previous, current);
            previous = current;
            if points[to].y == points[from].y {
                // A horizontal side covers nothing between two scanlines.
                continue;
            }
            // The orientation is decided on the **transformed** y, not the outline's: a negative vertical
            // scale reverses the order, and an edge whose start is below its end never activates in the
            // scanline walk. Comparing after the scale keeps `y0 <= y1` in the space the rasterizer works
            // in, whichever way the outline points.
            let y_from = points[from].y * y_scale + params.shift_y;
            let y_to = points[to].y * y_scale + params.shift_y;
            let mut invert = false;
            let (a, b) = if y_from < y_to {
                invert = true;
                (from, to)
            } else {
                (to, from)
            };
            edges.push(Edge {
                x0: points[a].x * params.scale_x + params.shift_x,
                y0: (points[a].y * y_scale + params.shift_y) * params.vsubsample,
                x1: points[b].x * params.scale_x + params.shift_x,
                y1: (points[b].y * y_scale + params.shift_y) * params.vsubsample,
                invert,
            });
        }
    }
    edges
}

/// `stbtt_Rasterize` for a flattened outline: edges, then the scanline walk, in one call.
pub fn rasterize_outline(
    curves: &FlattenedCurves,
    width: usize,
    height: usize,
    off_x: f32,
    off_y: f32,
    params: &RasterParams,
) -> Vec<u8> {
    let edges = edges_from_curves(curves, params);
    rasterize(&edges, width, height, off_x, off_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::truetype_curves::{Vertex, flatten_curves};

    fn square_outline() -> FlattenedCurves {
        // A square from (2,2) to (6,2) to (6,6) to (2,6), flattened: no curves, so it is the contour
        // itself.
        let outline = [
            Vertex::mv(2.0, 2.0),
            Vertex::line(6.0, 2.0),
            Vertex::line(6.0, 6.0),
            Vertex::line(2.0, 6.0),
        ];
        flatten_curves(&outline, 1.0)
    }

    fn triangle_outline() -> FlattenedCurves {
        let outline = [
            Vertex::mv(1.0, 1.0),
            Vertex::line(8.0, 8.0),
            Vertex::line(1.0, 8.0),
        ];
        flatten_curves(&outline, 1.0)
    }

    /// A closed square contour gives four non-horizontal edges (one side of a square is horizontal and
    /// is skipped on each of the two rows), each oriented downward.
    #[test]
    fn a_square_builds_its_four_vertical_sides() {
        let edges = edges_from_curves(&square_outline(), &RasterParams::default());
        assert_eq!(edges.len(), 2, "the two horizontal sides are skipped");
        for edge in &edges {
            assert!(edge.y0 < edge.y1, "every edge points downward: {edge:?}");
        }
        let xs: Vec<f32> = edges.iter().map(|e| e.x0).collect();
        assert!(xs.contains(&2.0) && xs.contains(&6.0), "{xs:?}");
    }

    /// The builder's output rasterizes to a filled block, which is the whole point: the flags and the
    /// orientation it derives make the scanline walk fill the shape and not its complement.
    #[test]
    fn the_built_edges_fill_the_shape() {
        let bitmap = rasterize_outline(&square_outline(), 8, 8, 0.0, 0.0, &RasterParams::default());
        assert_eq!(bitmap[4 * 8 + 4], 255, "inside the square");
        assert_eq!(bitmap[0], 0, "outside the square");
    }

    /// A triangle is wider at its base than at its tip, which the hand-written edge list could not get
    /// right because it guessed the orientation; the builder derives it.
    #[test]
    fn a_triangle_is_wider_at_its_base() {
        let bitmap = rasterize_outline(
            &triangle_outline(),
            10,
            10,
            0.0,
            0.0,
            &RasterParams::default(),
        );
        let tip: u32 = bitmap[2 * 10..3 * 10].iter().map(|&v| v as u32).sum();
        let base: u32 = bitmap[6 * 10..7 * 10].iter().map(|&v| v as u32).sum();
        assert!(
            base > tip,
            "the base covers more than the tip: tip {tip}, base {base}"
        );
    }

    /// Scaling and shifting move the outline in the bitmap, which is how a glyph lands at its position
    /// inside the atlas.
    #[test]
    fn the_parameters_place_the_outline() {
        let params = RasterParams {
            shift_x: 2.0,
            shift_y: 2.0,
            ..RasterParams::default()
        };
        let bitmap = rasterize_outline(&square_outline(), 10, 10, 0.0, 0.0, &params);
        assert_eq!(bitmap[0], 0, "the top left is empty");
        assert_eq!(bitmap[5 * 10 + 5], 255, "the square moved into the middle");
    }

    /// An outline with no curves produces no edges and a transparent bitmap.
    #[test]
    fn an_empty_outline_has_no_edges() {
        let empty = FlattenedCurves::default();
        assert!(edges_from_curves(&empty, &RasterParams::default()).is_empty());
        assert_eq!(
            rasterize_outline(&empty, 4, 4, 0.0, 0.0, &RasterParams::default()),
            vec![0u8; 16]
        );
    }

    /// A negative vertical scale -- which is how a font's y-up outline becomes a y-down bitmap -- must
    /// still leave every edge pointing downward, and the shape must still fill.
    ///
    /// This is the regression test for a real bug: the orientation used to be decided on the
    /// untransformed y, so a negative scale reversed the order, every edge started below its own end,
    /// and the scanline walk never activated one of them. The bitmap came out empty at the right size
    /// and none of the tests above noticed, because all of them scale vertically by a positive amount.
    /// Verified against the old code: it fails with an edge whose start is below its end.
    #[test]
    fn a_negative_vertical_scale_still_fills_the_shape() {
        let params = RasterParams {
            scale_y: -1.0,
            shift_y: 8.0,
            ..RasterParams::default()
        };
        let edges = edges_from_curves(&square_outline(), &params);
        assert!(!edges.is_empty());
        for edge in &edges {
            assert!(
                edge.y0 <= edge.y1,
                "an edge must point downward in bitmap space, whatever the sign of the scale: {edge:?}"
            );
        }
        // Flipped, the square still spans two to six on both axes, so it fills the same block.
        let bitmap = rasterize_outline(&square_outline(), 8, 8, 0.0, 0.0, &params);
        assert_eq!(bitmap[4 * 8 + 4], 255, "the middle is covered");
        assert_eq!(bitmap[0], 0, "the corner is not");
    }
}
