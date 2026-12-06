//! `imstb_truetype.h`: `stbtt__fill_active_edges_new`, the scanline walk of the rasterizer.
//!
//! One call covers one scanline: every active edge adds its coverage to the row's buffer, either with
//! the fast path (both ends inside the row, split across the pixels it crosses) or with the reference's
//! brute-force path (an end outside the row, split at the row's borders). The buffer is a float
//! coverage row; converting it to alpha is the caller's job.
//!
//! The reference keeps two views on one allocation (`scanline` and `scanline_fill = scanline + len`)
//! and calls the coverage primitive with `scanline_fill - 1`, so the right-hand fill of a pixel lands
//! one slot before. [`Coverage`] keeps that single buffer and exposes the two views as accessors, which
//! is the only way the indexing stays honest with the C.

use crate::raster_coverage::{
    ActiveEdge, handle_clipped_edge, position_trapezoid_area, sized_triangle_area,
};

/// The coverage row and its right-hand fill, stored the way the reference stores them: one buffer.
///
/// `scanline(i)` is how much of pixel `i` the edges cover, and `fill(i)` is how much of the row to the
/// right of pixel `i` is filled, which is what the caller uses to close a shape to the right.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coverage {
    len: usize,
    buffer: Vec<f32>,
}

impl Coverage {
    /// A row of `len` pixels with no coverage.
    pub fn new(len: usize) -> Self {
        Self {
            len,
            // `scanline` occupies `0..len` and `scanline_fill - 1` starts at `len - 1`, so the two
            // views together reach `2 * len - 1`.
            buffer: vec![0.0; 2 * len + 1],
        }
    }

    /// How many pixels the row has.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the row has no pixels.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// `scanline[i]`: the coverage of pixel `i`.
    pub fn scanline(&self, index: usize) -> f32 {
        self.buffer[index]
    }

    /// `scanline_fill[i]`: how much of the row right of pixel `i` is filled.
    ///
    /// The reference keeps this band directly after the row and passes `scanline_fill + 1` to the filler,
    /// so a writer that is handed `scanline_fill` itself lands one past the pixel it names. What matters
    /// for the picture is where each *write* ends up: an edge's fill starts at the pixel **after** it,
    /// because everything to its right is what the fill carries.
    pub fn fill(&self, index: usize) -> f32 {
        self.buffer[self.len + index]
    }

    /// The whole coverage row, for the alpha conversion.
    pub fn row(&self) -> &[f32] {
        &self.buffer[..self.len]
    }
}

/// `stbtt__fill_active_edges_new`: accumulate every edge's coverage into `coverage` for the scanline
/// that starts at `y_top` and ends one unit below it.
#[allow(clippy::too_many_lines)]
pub fn fill_active_edges_new(coverage: &mut Coverage, edges: &[ActiveEdge], y_top: f32) {
    let len = coverage.len;
    let y_bottom = y_top + 1.0;
    for edge in edges {
        if edge.fdx == 0.0 {
            // A vertical edge: it covers its column and fills the row to its right.
            let x0 = edge.fx;
            if x0 < len as f32 {
                if x0 >= 0.0 {
                    let x = x0 as usize;
                    handle_clipped_edge(&mut coverage.buffer, x, edge, x0, y_top, x0, y_bottom);
                    // `scanline_fill[x]`: the fill of an edge at `x` starts at the pixel after it.
                    let mut fill_view = coverage.buffer[len..].to_vec();
                    handle_clipped_edge(&mut fill_view, x + 1, edge, x0, y_top, x0, y_bottom);
                    coverage.buffer[len..].copy_from_slice(&fill_view);
                } else {
                    let mut fill_view = coverage.buffer[len..].to_vec();
                    handle_clipped_edge(&mut fill_view, 0, edge, x0, y_top, x0, y_bottom);
                    coverage.buffer[len..].copy_from_slice(&fill_view);
                }
            }
        } else {
            let x0 = edge.fx;
            let dx = edge.fdx;
            let xb = x0 + dx;
            let (mut x_top, mut x_bottom);
            let (mut sy0, mut sy1);
            let mut dy = edge.fdy;
            // The segment's ends, clipped to the scanline.
            if edge.sy > y_top {
                x_top = x0 + dx * (edge.sy - y_top);
                sy0 = edge.sy;
            } else {
                x_top = x0;
                sy0 = y_top;
            }
            if edge.ey < y_bottom {
                x_bottom = x0 + dx * (edge.ey - y_top);
                sy1 = edge.ey;
            } else {
                x_bottom = xb;
                sy1 = y_bottom;
            }

            if x_top >= 0.0 && x_bottom >= 0.0 && x_top < len as f32 && x_bottom < len as f32 {
                let mut x0 = x0;
                let mut xb = xb;
                if x_top as i32 == x_bottom as i32 {
                    // One pixel only: a trapezoid whose height covers the edge's span.
                    let x = x_top as usize;
                    let height = (sy1 - sy0) * edge.direction as f32;
                    let area = position_trapezoid_area(
                        height,
                        x_top,
                        x as f32 + 1.0,
                        x_bottom,
                        x as f32 + 1.0,
                    );
                    coverage.buffer[x] += area;
                    coverage.buffer[len + 1 + x] += height;
                    continue;
                }
                if x_top > x_bottom {
                    // Flip the scanline: the signed area is the same.
                    sy0 = y_bottom - (sy0 - y_top);
                    sy1 = y_bottom - (sy1 - y_top);
                    core::mem::swap(&mut sy0, &mut sy1);
                    core::mem::swap(&mut x_bottom, &mut x_top);
                    dy = -dy;
                    core::mem::swap(&mut x0, &mut xb);
                }
                let x1 = x_top as i32;
                let x2 = x_bottom as i32;
                let mut y_crossing = y_top + dy * (x1 as f32 + 1.0 - x0);
                let mut y_final = y_top + dy * (x2 as f32 - x0);
                if y_crossing > y_bottom {
                    y_crossing = y_bottom;
                }
                let sign = edge.direction as f32;
                let mut area = sign * (y_crossing - sy0);
                coverage.buffer[x1 as usize] += sized_triangle_area(area, x1 as f32 + 1.0 - x_top);
                if y_final > y_bottom {
                    let denom = x2 - (x1 + 1);
                    y_final = y_bottom;
                    if denom != 0 {
                        dy = (y_final - y_crossing) / denom as f32;
                    }
                }
                let step = sign * dy;
                let mut x = x1 + 1;
                while x < x2 {
                    coverage.buffer[x as usize] += area + step / 2.0;
                    area += step;
                    x += 1;
                }
                coverage.buffer[x2 as usize] += area
                    + sign
                        * position_trapezoid_area(
                            sy1 - y_final,
                            x2 as f32,
                            x2 as f32 + 1.0,
                            x_bottom,
                            x2 as f32 + 1.0,
                        );
                coverage.buffer[len + 1 + x2 as usize] += sign * (sy1 - sy0);
            } else {
                // An end lies outside the row: the reference's brute-force split at the row's borders.
                let mut scratch = core::mem::take(&mut coverage.buffer);
                for x in 0..len {
                    let y0 = y_top;
                    let x1 = x as f32;
                    let x2 = x as f32 + 1.0;
                    let x3 = xb;
                    let y3 = y_bottom;
                    let y1 = (x as f32 - x0) / dx + y_top;
                    let y2 = (x as f32 + 1.0 - x0) / dx + y_top;
                    if x0 < x1 && x3 > x2 {
                        handle_clipped_edge(&mut scratch, x, edge, x0, y0, x1, y1);
                        handle_clipped_edge(&mut scratch, x, edge, x1, y1, x2, y2);
                        handle_clipped_edge(&mut scratch, x, edge, x2, y2, x3, y3);
                    } else if x3 < x1 && x0 > x2 {
                        handle_clipped_edge(&mut scratch, x, edge, x0, y0, x2, y2);
                        handle_clipped_edge(&mut scratch, x, edge, x2, y2, x1, y1);
                        handle_clipped_edge(&mut scratch, x, edge, x1, y1, x3, y3);
                    } else if (x0 < x1 && x3 > x1) || (x3 < x1 && x0 > x1) {
                        handle_clipped_edge(&mut scratch, x, edge, x0, y0, x1, y1);
                        handle_clipped_edge(&mut scratch, x, edge, x1, y1, x3, y3);
                    } else if (x0 < x2 && x3 > x2) || (x3 < x2 && x0 > x2) {
                        handle_clipped_edge(&mut scratch, x, edge, x0, y0, x2, y2);
                        handle_clipped_edge(&mut scratch, x, edge, x2, y2, x3, y3);
                    } else {
                        handle_clipped_edge(&mut scratch, x, edge, x0, y0, x3, y3);
                    }
                }
                coverage.buffer = scratch;
            }
        }
    }
}

/// The reference's closing loop: turn one scanline's float coverage into bytes.
///
/// The fill accumulator runs left to right, so a filled pixel pushes everything to its right up; the
/// absolute value is what makes a clockwise and a counterclockwise contribution count the same there,
/// and the half is the rounding the reference applies before clamping to 255.
pub fn alpha_from_scanline(coverage: &Coverage, out: &mut [u8]) {
    let mut sum = 0.0f32;
    for index in 0..coverage.len().min(out.len()) {
        sum += coverage.fill(index);
        let k = coverage.scanline(index) + sum;
        let mut m = (k.abs() * 255.0 + 0.5) as i32;
        if m > 255 {
            m = 255;
        }
        out[index] = m as u8;
    }
}

#[cfg(test)]
mod alpha_tests {
    use super::*;

    /// A pixel with no coverage is transparent, one fully covered is opaque, and half covered rounds to
    /// the middle, which is the whole point of the conversion.
    #[test]
    fn coverage_becomes_alpha() {
        let mut coverage = Coverage::new(3);
        coverage.buffer[0] = 0.0;
        coverage.buffer[1] = 1.0;
        coverage.buffer[2] = 0.5;
        let mut out = [0u8; 3];
        alpha_from_scanline(&coverage, &mut out);
        assert_eq!(out, [0, 255, 128]);
    }

    /// The fill accumulates to the right: a pixel marked as filled pushes every pixel after it up.
    #[test]
    fn the_fill_accumulates_to_the_right() {
        let mut coverage = Coverage::new(3);
        // `fill(0)` is `scanline_fill[0]`, the first slot of the fill view.
        coverage.buffer[3] = 1.0;
        let mut out = [0u8; 3];
        alpha_from_scanline(&coverage, &mut out);
        assert_eq!(out, [255, 255, 255]);
    }

    /// A negative contribution counts the same as a positive one: the reference folds the sign before
    /// clamping, which is how a contour hole subtracts from its outer shape.
    #[test]
    fn the_sign_is_folded() {
        let mut coverage = Coverage::new(1);
        coverage.buffer[0] = -1.0;
        let mut out = [0u8; 1];
        alpha_from_scanline(&coverage, &mut out);
        assert_eq!(out, [255]);
    }

    /// Coverage beyond one is clamped instead of wrapping, and the output never exceeds the buffer.
    #[test]
    fn the_result_is_clamped() {
        let mut coverage = Coverage::new(2);
        coverage.buffer[0] = 4.0;
        coverage.buffer[1] = 0.999;
        let mut out = [0u8; 2];
        alpha_from_scanline(&coverage, &mut out);
        assert_eq!(out[0], 255);
        assert_eq!(out[1], 255, "0.999 rounds up to opaque");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight_edge(x0: f32, y0: f32, x1: f32, y1: f32, direction: i32) -> ActiveEdge {
        let dx = x1 - x0;
        let dy = y1 - y0;
        ActiveEdge {
            fx: x0,
            fdx: if dy == 0.0 { 0.0 } else { dx / dy },
            fdy: if dx == 0.0 { 0.0 } else { dy / dx },
            sy: y0.min(y1),
            ey: y0.max(y1),
            direction,
        }
    }

    /// A vertical edge down the middle of a row covers half of its pixel and fills the row to its
    /// right, which is the shape of the simplest glyph stem.
    #[test]
    fn a_vertical_edge_covers_its_column() {
        let mut coverage = Coverage::new(4);
        let edge = ActiveEdge {
            fx: 2.5,
            fdx: 0.0,
            fdy: 0.0,
            sy: 0.0,
            ey: 1.0,
            direction: 1,
        };
        fill_active_edges_new(&mut coverage, &[edge], 0.0);
        assert!(
            (coverage.scanline(2) - 0.5).abs() < 1e-5,
            "{:?}",
            coverage.row()
        );
        assert_eq!(coverage.scanline(1), 0.0);
        assert_eq!(coverage.scanline(3), 0.0);
        // The band is written one pixel past the edge, which is how the reference stores it: what the
        // fill says is that everything to the *right* of pixel 2 is covered.
        assert!(
            (coverage.fill(3) - 1.0).abs() < 1e-5,
            "everything right of the edge is filled: {:?}",
            (0..4).map(|i| coverage.fill(i)).collect::<Vec<_>>()
        );
        assert_eq!(coverage.fill(2), 0.0);
    }

    /// A diagonal edge that crosses two pixels covers more of the right one than the left one, and the
    /// fill starts at the pixel it ends in.
    #[test]
    fn a_diagonal_edge_fills_two_pixels() {
        let mut coverage = Coverage::new(4);
        let edge = straight_edge(0.5, 0.0, 2.5, 1.0, 1);
        fill_active_edges_new(&mut coverage, &[edge], 0.0);
        let total: f32 = coverage.row().iter().sum();
        assert!(total > 0.0, "the edge covers something: {total}");
        assert!(
            coverage.scanline(0) < coverage.scanline(2),
            "{:?}",
            coverage.row()
        );
        // The edge ends in pixel 2, so the fill starts one past it.
        assert!(
            coverage.fill(3) > 0.0,
            "{:?}",
            (0..4).map(|i| coverage.fill(i)).collect::<Vec<_>>()
        );
    }

    /// Opposite windings cancel: two identical edges with opposite directions leave nothing behind,
    /// which is how a contour and its hole cancel inside a glyph.
    #[test]
    fn opposite_windings_cancel() {
        let edge = straight_edge(0.5, 0.2, 2.5, 0.9, 1);
        let mut one = Coverage::new(4);
        fill_active_edges_new(&mut one, &[edge], 0.0);
        let mut both = Coverage::new(4);
        let mut flipped = edge;
        flipped.direction = -1;
        fill_active_edges_new(&mut both, &[edge, flipped], 0.0);
        for (index, value) in both.row().iter().enumerate() {
            assert!(
                value.abs() < 1e-4,
                "pixel {index} cancels: {value} against {}",
                one.scanline(index)
            );
        }
    }

    /// An edge that starts above the scanline is clipped against it, which is the brute-force path.
    #[test]
    fn an_edge_starting_above_the_scanline_is_clipped() {
        let mut coverage = Coverage::new(4);
        let edge = straight_edge(0.0, -1.0, 3.0, 2.0, 1);
        fill_active_edges_new(&mut coverage, &[edge], 0.0);
        let total: f32 = coverage.row().iter().sum();
        assert!(total > 0.0, "the clipped edge still covers: {total}");
        for value in coverage.row() {
            assert!(value.is_finite(), "no NaN or infinite coverage");
        }
    }
}
