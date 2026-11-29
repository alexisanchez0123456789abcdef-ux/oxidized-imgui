//! `imstb_truetype.h`: `stbtt__rasterize`, the driver that joins the rasterizer's pieces.
//!
//! It takes the flattened outline's edges, sorts them by where they start, and walks one scanline at a
//! time: edges that begin before the row's bottom become active, edges that end before its top are
//! dropped, the active edges fill the row's coverage, the coverage becomes alpha, and every active edge
//! advances by its slope. That is the whole glyph rasterizer; what is not here is the oversampling
//! prefilter, which the reference applies to the result afterwards.

use crate::raster_coverage::{ActiveEdge, Edge, sort_edges};
use crate::raster_scanline::{Coverage, alpha_from_scanline, fill_active_edges_new};

/// `stbtt__new_active`: the active edge for one outline edge, as seen from the scanline whose top is
/// `start_point`, shifted by `off_x`.
pub fn new_active(edge: &Edge, off_x: f32, start_point: f32) -> ActiveEdge {
    let dxdy = (edge.x1 - edge.x0) / (edge.y1 - edge.y0);
    ActiveEdge {
        fx: edge.x0 + dxdy * (start_point - edge.y0) - off_x,
        fdx: dxdy,
        fdy: if dxdy != 0.0 { 1.0 / dxdy } else { 0.0 },
        sy: edge.y0,
        ey: edge.y1,
        direction: if edge.invert { 1 } else { -1 },
    }
}

/// `stbtt__rasterize_sorted_edges` without the oversampling prefilter: an alpha bitmap of `width` by
/// `height` for the given outline edges, offset by `off_x` and `off_y`.
///
/// The row is written top to bottom and the result is one byte per pixel, which is what a glyph bitmap
/// is; the caller's stride is the width because the port has no padded bitmaps.
pub fn rasterize(edges: &[Edge], width: usize, height: usize, off_x: f32, off_y: f32) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    if width == 0 || height == 0 {
        return out;
    }
    // The reference appends a sentinel edge past the bottom so the insertion loop always terminates.
    let mut sorted = edges.to_vec();
    sorted.push(Edge {
        x0: 0.0,
        y0: off_y + height as f32 + 1.0,
        x1: 0.0,
        y1: off_y + height as f32 + 1.0,
        invert: false,
    });
    sort_edges(&mut sorted);

    let mut active: Vec<ActiveEdge> = Vec::new();
    let mut next = 0usize;
    for row in 0..height {
        let scan_y_top = off_y + row as f32;
        let scan_y_bottom = scan_y_top + 1.0;
        // `direction == 0` marks an edge the walk already finished with, as the reference reuses the
        // field for exactly that.
        active.retain(|edge| edge.ey > scan_y_top);
        while next < sorted.len() && sorted[next].y0 <= scan_y_bottom {
            let edge = sorted[next];
            next += 1;
            if edge.y0 != edge.y1 {
                let mut active_edge = new_active(&edge, off_x, scan_y_top);
                if row == 0 && off_y != 0.0 && active_edge.ey < scan_y_top {
                    active_edge.ey = scan_y_top;
                }
                active.push(active_edge);
            }
        }
        let mut coverage = Coverage::new(width);
        if !active.is_empty() {
            fill_active_edges_new(&mut coverage, &active, scan_y_top);
        }
        let row_start = row * width;
        alpha_from_scanline(&coverage, &mut out[row_start..row_start + width]);
        for edge in active.iter_mut() {
            edge.fx += edge.fdx;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(x0: f32, y0: f32, x1: f32, y1: f32, invert: bool) -> Edge {
        Edge {
            x0,
            y0,
            x1,
            y1,
            invert,
        }
    }

    /// A square outline rasterizes to a filled block: inside opaque, outside transparent. This is the
    /// test that says the pieces agree with each other, because every one of them is involved.
    #[test]
    fn a_square_outline_becomes_a_filled_block() {
        let outline = [
            edge(2.0, 2.0, 2.0, 6.0, false),
            edge(2.0, 6.0, 6.0, 6.0, false),
            edge(6.0, 6.0, 6.0, 2.0, true),
            edge(6.0, 2.0, 2.0, 2.0, true),
        ];
        let bitmap = rasterize(&outline, 8, 8, 0.0, 0.0);
        assert_eq!(bitmap.len(), 64);
        // Inside the square, the pixel at (4, 4) is fully covered.
        assert_eq!(bitmap[4 * 8 + 4], 255, "inside the square");
        // Outside it, corner pixels are empty.
        assert_eq!(bitmap[0], 0, "top left corner");
        assert_eq!(bitmap[7 * 8 + 7], 0, "bottom right corner");
    }

    /// The bitmap has the shape the caller asked for, and the offset moves the outline inside it.
    #[test]
    fn the_offset_moves_the_outline() {
        let outline = [
            edge(0.0, 0.0, 0.0, 2.0, false),
            edge(0.0, 2.0, 2.0, 2.0, false),
            edge(2.0, 2.0, 2.0, 0.0, true),
            edge(2.0, 0.0, 0.0, 0.0, true),
        ];
        let unshifted = rasterize(&outline, 4, 4, 0.0, 0.0);
        let shifted = rasterize(&outline, 4, 4, 2.0, 2.0);
        assert_eq!(shifted.len(), 16);
        assert_ne!(unshifted, shifted, "the offset changes the bitmap");
        assert_eq!(shifted[0], 0, "the top left is now empty");
    }

    /// An outline with no edges rasterizes to a fully transparent bitmap rather than panicking, which is
    /// what a blank glyph or a space needs.
    #[test]
    fn an_empty_outline_is_transparent() {
        let bitmap = rasterize(&[], 4, 4, 0.0, 0.0);
        assert_eq!(bitmap, vec![0u8; 16]);
        // A degenerate bitmap has nothing to write and must not index out of bounds.
        assert!(rasterize(&[], 0, 0, 0.0, 0.0).is_empty());
    }
}
