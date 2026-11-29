//! `imstb_truetype.h`: the coverage primitives the subpixel rasterizer accumulates with.
//!
//! The reference rasterizer walks a scanline with a list of active edges and, for every edge, adds its
//! contribution to a float coverage buffer; the buffer is converted to alpha after the walk. The
//! arithmetic that decides *how much* of a pixel an edge covers is what this module ports, one function
//! at a time, because it is the part where a sign or a divisor turns a glyph into noise:
//!
//! * `stbtt__handle_clipped_edge`: the coverage an edge segment adds to pixel `x`, clipped to the
//!   edge's own vertical span;
//! * `stbtt__sized_trapezoid_area`, `stbtt__position_trapezoid_area`, `stbtt__sized_triangle_area`: the
//!   areas the reference computes while it splits an edge across the pixels it crosses.
//!
//! What is not here, and is the next step: `stbtt__fill_active_edges_new`, which walks the scanline and
//! calls these, and the edge sorting that feeds it.

/// `stbtt__active_edge`: one edge of the outline, active while the scanline is between `sy` and `ey`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveEdge {
    /// `fx`: the x where the edge crosses the scanline's top, i.e. the edge's x at `y_top`.
    pub fx: f32,
    /// `fdx`: how much x changes per one unit of y.
    pub fdx: f32,
    /// `fdy`: how much y changes per one unit of x, zero for a vertical edge.
    pub fdy: f32,
    /// `sy`: where the edge starts vertically.
    pub sy: f32,
    /// `ey`: where the edge ends vertically.
    pub ey: f32,
    /// `direction`: plus one or minus one, the winding the edge contributes.
    pub direction: i32,
}

/// `stbtt__handle_clipped_edge`: what one edge segment adds to `scanline[x]`.
///
/// The segment is clipped to the edge's own span first, and then the pixel is classified: a segment
/// entirely to the left of the pixel covers all of it, a segment entirely to the right covers none, and
/// a segment that crosses the pixel covers `1 - average x position`, which is the reference's
/// approximation of the area left of the edge inside that pixel.
pub fn handle_clipped_edge(
    scanline: &mut [f32],
    x: usize,
    edge: &ActiveEdge,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
) {
    if y0 == y1 {
        return;
    }
    if y0 > edge.ey {
        return;
    }
    if y1 < edge.sy {
        return;
    }
    let mut x0 = x0;
    let mut y0 = y0;
    let mut x1 = x1;
    let mut y1 = y1;
    if y0 < edge.sy {
        x0 += (x1 - x0) * (edge.sy - y0) / (y1 - y0);
        y0 = edge.sy;
    }
    if y1 > edge.ey {
        x1 += (x1 - x0) * (edge.ey - y1) / (y1 - y0);
        y1 = edge.ey;
    }
    let px = x as f32;
    let direction = edge.direction as f32;
    if x0 <= px && x1 <= px {
        scanline[x] += direction * (y1 - y0);
    } else if x0 >= px + 1.0 && x1 >= px + 1.0 {
        // Entirely to the right of the pixel: nothing to add.
    } else {
        // `coverage = 1 - average x position` inside the pixel, the reference's approximation.
        scanline[x] += direction * (y1 - y0) * (1.0 - ((x0 - px) + (x1 - px)) / 2.0);
    }
}

/// `stbtt__sized_trapezoid_area`: a trapezoid's area from its height and both widths.
pub fn sized_trapezoid_area(height: f32, top_width: f32, bottom_width: f32) -> f32 {
    (top_width + bottom_width) / 2.0 * height
}

/// `stbtt__position_trapezoid_area`: the same, from the two x spans.
pub fn position_trapezoid_area(height: f32, tx0: f32, tx1: f32, bx0: f32, bx1: f32) -> f32 {
    sized_trapezoid_area(height, tx1 - tx0, bx1 - bx0)
}

/// `stbtt__sized_triangle_area`: a triangle's area from its height and width.
pub fn sized_triangle_area(height: f32, width: f32) -> f32 {
    height * width / 2.0
}

/// `stbtt__edge`: an edge of the flattened outline, before it becomes active.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// Start of the edge.
    pub x0: f32,
    /// Start of the edge.
    pub y0: f32,
    /// End of the edge.
    pub x1: f32,
    /// End of the edge.
    pub y1: f32,
    /// `invert`: whether the edge counts as going the other way, which flips its winding.
    pub invert: bool,
}

/// `STBTT__COMPARE`: edges are ordered by their starting y, which is what the scanline walk needs so
/// it can insert every edge that starts before the bottom of the current row.
fn compare(a: &Edge, b: &Edge) -> bool {
    a.y0 < b.y0
}

/// `stbtt__sort_edges_ins_sort`: the insertion sort the reference uses for small outlines.
///
/// The reference switches to a heapsort above twelve edges; both sorts use the same comparison and the
/// insertion sort is what runs for the handful of edges a glyph row needs, so this keeps that path and
/// documents the other. The sort is stable for equal `y0`, like the insertion sort it ports.
pub fn sort_edges(edges: &mut [Edge]) {
    for index in 1..edges.len() {
        let candidate = edges[index];
        let mut slot = index;
        while slot > 0 && compare(&candidate, &edges[slot - 1]) {
            edges[slot] = edges[slot - 1];
            slot -= 1;
        }
        if slot != index {
            edges[slot] = candidate;
        }
    }
}

#[cfg(test)]
mod edge_sort_tests {
    use super::*;

    fn edge(x0: f32, y0: f32, x1: f32, y1: f32) -> Edge {
        Edge {
            x0,
            y0,
            x1,
            y1,
            invert: false,
        }
    }

    /// The scanline walk inserts edges as their start passes the row's bottom, so the array has to be
    /// ordered by `y0` and nothing else.
    #[test]
    fn edges_are_sorted_by_their_starting_y() {
        let mut edges = [
            edge(0.0, 3.0, 1.0, 4.0),
            edge(0.0, 1.0, 1.0, 2.0),
            edge(0.0, 2.0, 1.0, 5.0),
        ];
        sort_edges(&mut edges);
        let ys: Vec<f32> = edges.iter().map(|e| e.y0).collect();
        assert_eq!(ys, vec![1.0, 2.0, 3.0]);
    }

    /// Edges that start at the same y keep their order, which the insertion sort gives for free and the
    /// reference relies on when a contour has two edges on one row.
    #[test]
    fn edges_with_the_same_starting_y_keep_their_order() {
        let mut edges = [
            edge(5.0, 1.0, 6.0, 2.0),
            edge(1.0, 1.0, 2.0, 2.0),
            edge(3.0, 1.0, 4.0, 2.0),
        ];
        sort_edges(&mut edges);
        let xs: Vec<f32> = edges.iter().map(|e| e.x0).collect();
        assert_eq!(xs, vec![5.0, 1.0, 3.0], "insertion sort is stable");
    }

    /// An empty or single edge array is already sorted and must not be disturbed.
    #[test]
    fn sorting_a_short_array_is_harmless() {
        let mut empty: [Edge; 0] = [];
        sort_edges(&mut empty);
        let mut one = [edge(0.0, 9.0, 1.0, 9.5)];
        sort_edges(&mut one);
        assert_eq!(one[0].y0, 9.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertical_edge(x: f32, sy: f32, ey: f32, direction: i32) -> ActiveEdge {
        ActiveEdge {
            fx: x,
            fdx: 0.0,
            fdy: 0.0,
            sy,
            ey,
            direction,
        }
    }

    /// A vertical edge down the middle of pixel two covers half of it: the segment covers the pixel's
    /// column fully in height and half of it in width, which is exactly what the formula says.
    #[test]
    fn a_vertical_edge_down_the_middle_covers_half_the_pixel() {
        let edge = vertical_edge(2.5, 0.0, 1.0, 1);
        let mut scanline = [0.0f32; 4];
        handle_clipped_edge(&mut scanline, 2, &edge, 2.5, 0.0, 2.5, 1.0);
        assert!(
            (scanline[2] - 0.5).abs() < 1e-6,
            "half the pixel's height, got {}",
            scanline[2]
        );
        assert_eq!(scanline[1], 0.0);
        assert_eq!(scanline[3], 0.0);
    }

    /// An edge entirely to the left of the pixel covers all of it, and one entirely to the right covers
    /// none, which is the classification the reference relies on to avoid per-pixel splitting.
    #[test]
    fn an_edge_left_of_the_pixel_covers_it_and_one_right_of_it_does_not() {
        let mut scanline = [0.0f32; 4];
        let left = vertical_edge(1.0, 0.0, 1.0, 1);
        handle_clipped_edge(&mut scanline, 2, &left, 1.0, 0.0, 1.0, 1.0);
        assert!((scanline[2] - 1.0).abs() < 1e-6, "fully covered");
        let right = vertical_edge(3.0, 0.0, 1.0, 1);
        handle_clipped_edge(&mut scanline, 2, &right, 3.0, 0.0, 3.0, 1.0);
        assert!(
            (scanline[2] - 1.0).abs() < 1e-6,
            "unchanged by the right edge"
        );
    }

    /// The segment is clipped to the edge's own span before anything else, so a segment that runs past
    /// the edge's end contributes only the part inside it.
    #[test]
    fn the_segment_is_clipped_to_the_edge_span() {
        let edge = vertical_edge(2.5, 0.5, 1.0, 1);
        let mut scanline = [0.0f32; 4];
        handle_clipped_edge(&mut scanline, 2, &edge, 2.5, 0.0, 2.5, 1.0);
        // Only the lower half of the segment lies inside the edge, so half of the previous coverage.
        assert!(
            (scanline[2] - 0.25).abs() < 1e-6,
            "a quarter of the pixel, got {}",
            scanline[2]
        );
    }

    /// A segment above the edge or below it adds nothing at all.
    #[test]
    fn a_segment_outside_the_edge_span_adds_nothing() {
        let edge = vertical_edge(2.5, 2.0, 3.0, 1);
        let mut scanline = [0.0f32; 4];
        handle_clipped_edge(&mut scanline, 2, &edge, 2.5, 0.0, 2.5, 1.0);
        assert_eq!(scanline[2], 0.0);
    }

    /// The direction flips the sign, which is how a counterclockwise contour cancels the coverage its
    /// clockwise twin added.
    #[test]
    fn the_direction_flips_the_sign() {
        let edge = vertical_edge(2.0, 0.0, 1.0, -1);
        let mut scanline = [0.0f32; 4];
        handle_clipped_edge(&mut scanline, 2, &edge, 2.0, 0.0, 2.0, 1.0);
        assert!((scanline[2] + 1.0).abs() < 1e-6, "fully covered, negative");
    }

    /// The area helpers are the arithmetic the reference uses to split an edge across pixels.
    #[test]
    fn the_area_helpers_match_their_geometry() {
        assert_eq!(sized_trapezoid_area(2.0, 1.0, 3.0), 4.0);
        assert_eq!(position_trapezoid_area(2.0, 0.0, 1.0, 0.0, 3.0), 4.0);
        assert_eq!(sized_triangle_area(2.0, 5.0), 5.0);
        assert_eq!(sized_triangle_area(1.0, 0.0), 0.0);
    }
}
