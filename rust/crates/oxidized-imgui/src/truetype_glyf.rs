//! `imstb_truetype.h`: `stbtt_GetGlyphShape`, the last piece of reading a font.
//!
//! `glyf` stores each glyph as either a list of closed contours or a list of references to other glyphs
//! with a transform. A contour is a run of points, each on the curve or off it, with coordinates packed
//! as deltas so the table stays small. Turning that into vertices is what this module does: it unpacks
//! the deltas, decides where each contour starts (which matters when the first point is off the curve),
//! and inserts the implied midpoints between consecutive control points.
//!
//! Scope, stated: **simple glyphs** are read. A composite glyph -- one built from references, which is
//! how accents and many non-Latin letters are stored -- reports `None` rather than being assembled
//! wrongly: it needs recursion and the transform matrix, and the atlas for the basic range never asks
//! for one.

use crate::truetype_curves::{Vertex, VertexKind};
use crate::truetype_font::FontInfo;
use crate::truetype_metrics::LocationFormat;

/// A big endian sixteen bit value at `at`.
fn u16_at(data: &[u8], at: usize) -> u16 {
    data.get(at..at + 2)
        .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
        .unwrap_or(0)
}

/// A big endian sixteen bit signed value at `at`.
fn i16_at(data: &[u8], at: usize) -> i16 {
    u16_at(data, at) as i16
}

/// A big endian thirty two bit value at `at`.
fn u32_at(data: &[u8], at: usize) -> u32 {
    data.get(at..at + 4)
        .map(|bytes| u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        .unwrap_or(0)
}

fn byte_at(data: &[u8], at: usize) -> u8 {
    data.get(at).copied().unwrap_or(0)
}

/// `stbtt__GetGlyfOffset`: where the glyph's data starts in `glyf`, or `None` when it has none.
///
/// `loca` holds one offset per glyph plus one past the last, in the format `head` chose: halved values in
/// sixteen bits, or full values in thirty two. Two equal offsets mean the glyph has no outline, which is
/// what a space is.
pub fn glyph_offset(
    data: &[u8],
    info: &FontInfo,
    num_glyphs: u16,
    glyph_index: u16,
) -> Option<u32> {
    if glyph_index >= num_glyphs {
        return None;
    }
    let (start, end) = match LocationFormat::from_head(data, info) {
        LocationFormat::Short => {
            let at = info.loca as usize + glyph_index as usize * 2;
            (u16_at(data, at) as u32 * 2, u16_at(data, at + 2) as u32 * 2)
        }
        LocationFormat::Long => {
            let at = info.loca as usize + glyph_index as usize * 4;
            (u32_at(data, at), u32_at(data, at + 4))
        }
    };
    if start == end {
        return None;
    }
    Some(info.glyf + start)
}

/// `stbtt__close_shape`: the last vertex of a contour, which depends on where the contour started and
/// whether it ended on a control point.
#[allow(clippy::too_many_arguments)]
fn close_shape(
    vertices: &mut Vec<Vertex>,
    was_off: bool,
    start_off: bool,
    sx: i32,
    sy: i32,
    scx: i32,
    scy: i32,
    cx: i32,
    cy: i32,
) {
    if start_off {
        if was_off {
            vertices.push(Vertex {
                kind: VertexKind::Curve,
                x: ((scx + cx) >> 1) as f32,
                y: ((scy + cy) >> 1) as f32,
                cx: cx as f32,
                cy: cy as f32,
                cx1: 0.0,
                cy1: 0.0,
            });
        }
        vertices.push(Vertex {
            kind: VertexKind::Curve,
            x: sx as f32,
            y: sy as f32,
            cx: scx as f32,
            cy: scy as f32,
            cx1: 0.0,
            cy1: 0.0,
        });
    } else {
        if was_off {
            vertices.push(Vertex {
                kind: VertexKind::Curve,
                x: sx as f32,
                y: sy as f32,
                cx: cx as f32,
                cy: cy as f32,
                cx1: 0.0,
                cy1: 0.0,
            });
        }
        vertices.push(Vertex {
            kind: VertexKind::Line,
            x: sx as f32,
            y: sy as f32,
            cx: 0.0,
            cy: 0.0,
            cx1: 0.0,
            cy1: 0.0,
        });
    }
}

/// The unpacked points of a simple glyph: their coordinates and whether each one is on the curve.
fn unpack_points(
    data: &[u8],
    glyph: usize,
    contour_count: usize,
) -> (Vec<(i32, i32, bool)>, Vec<usize>) {
    // The contour ends are relative to the first point, so they are cumulative counts.
    let mut ends = Vec::with_capacity(contour_count);
    for index in 0..contour_count {
        ends.push(u16_at(data, glyph + 10 + index * 2) as usize);
    }
    let point_count = ends.last().map(|last| last + 1).unwrap_or(0);
    let instruction_length = u16_at(data, glyph + 10 + contour_count * 2) as usize;
    let mut at = glyph + 10 + contour_count * 2 + 2 + instruction_length;

    // The flags, run length encoded: a flag with bit three set is followed by a count of repeats.
    let mut flags = Vec::with_capacity(point_count);
    while flags.len() < point_count {
        let flag = byte_at(data, at);
        at += 1;
        flags.push(flag);
        if flag & 8 != 0 {
            let repeat = byte_at(data, at);
            at += 1;
            for _ in 0..repeat {
                if flags.len() >= point_count {
                    break;
                }
                flags.push(flag);
            }
        }
    }

    // The x coordinates: a short delta with a sign, or a long one, or a repeat of the previous value.
    let mut x = 0i32;
    let mut xs = Vec::with_capacity(point_count);
    for flag in &flags {
        if flag & 2 != 0 {
            let delta = byte_at(data, at) as i32;
            at += 1;
            x += if flag & 16 != 0 { delta } else { -delta };
        } else if flag & 16 == 0 {
            x += i16_at(data, at) as i32;
            at += 2;
        }
        xs.push(x);
    }

    // The y coordinates, the same three cases.
    let mut y = 0i32;
    let mut ys = Vec::with_capacity(point_count);
    for flag in &flags {
        if flag & 4 != 0 {
            let delta = byte_at(data, at) as i32;
            at += 1;
            y += if flag & 32 != 0 { delta } else { -delta };
        } else if flag & 32 == 0 {
            y += i16_at(data, at) as i32;
            at += 2;
        }
        ys.push(y);
    }

    let points = (0..point_count)
        .map(|index| (xs[index], ys[index], flags[index] & 1 != 0))
        .collect();
    (points, ends)
}

/// `stbtt_GetGlyphShape`: the outline of a glyph as a list of vertices, or `None` when it has none or is
/// a composite this port does not read yet.
pub fn glyph_shape(
    data: &[u8],
    info: &FontInfo,
    num_glyphs: u16,
    glyph_index: u16,
) -> Option<Vec<Vertex>> {
    let glyph = glyph_offset(data, info, num_glyphs, glyph_index)? as usize;
    let contour_count = i16_at(data, glyph);
    if contour_count < 0 {
        // A composite glyph, which needs its components assembled with a transform.
        return None;
    }
    if contour_count == 0 {
        return Some(Vec::new());
    }
    let (points, ends) = unpack_points(data, glyph, contour_count as usize);
    let mut vertices: Vec<Vertex> = Vec::with_capacity(points.len() + 2 * contour_count as usize);
    let mut next_move = 0usize;
    let mut start_off = false;
    let (mut sx, mut sy, mut scx, mut scy) = (0i32, 0i32, 0i32, 0i32);
    let (mut cx, mut cy) = (0i32, 0i32);
    let mut was_off = false;
    let mut contour = 0usize;

    for index in 0..points.len() {
        let (x, y, on_curve) = points[index];
        if next_move == index {
            if index != 0 {
                close_shape(&mut vertices, was_off, start_off, sx, sy, scx, scy, cx, cy);
            }
            start_off = !on_curve && index < ends[contour];
            if start_off {
                scx = x;
                scy = y;
                let next_on = points[index + 1].2;
                if !next_on {
                    // Two control points in a row: the start is the midpoint between them.
                    sx = (x + points[index + 1].0) >> 1;
                    sy = (y + points[index + 1].1) >> 1;
                } else {
                    sx = points[index + 1].0;
                    sy = points[index + 1].1;
                }
            } else {
                sx = x;
                sy = y;
            }
            vertices.push(Vertex {
                kind: VertexKind::Move,
                x: sx as f32,
                y: sy as f32,
                cx: 0.0,
                cy: 0.0,
                cx1: 0.0,
                cy1: 0.0,
            });
            was_off = false;
            next_move = ends[contour] + 1;
            contour += 1;
        } else if !on_curve {
            if was_off {
                // Two control points in a row means an implied on-curve midpoint.
                vertices.push(Vertex {
                    kind: VertexKind::Curve,
                    x: ((cx + x) >> 1) as f32,
                    y: ((cy + y) >> 1) as f32,
                    cx: cx as f32,
                    cy: cy as f32,
                    cx1: 0.0,
                    cy1: 0.0,
                });
            }
            cx = x;
            cy = y;
            was_off = true;
        } else if was_off {
            vertices.push(Vertex {
                kind: VertexKind::Curve,
                x: x as f32,
                y: y as f32,
                cx: cx as f32,
                cy: cy as f32,
                cx1: 0.0,
                cy1: 0.0,
            });
            was_off = false;
        } else {
            vertices.push(Vertex {
                kind: VertexKind::Line,
                x: x as f32,
                y: y as f32,
                cx: 0.0,
                cy: 0.0,
                cx1: 0.0,
                cy1: 0.0,
            });
        }
    }
    close_shape(&mut vertices, was_off, start_off, sx, sy, scx, scy, cx, cy);
    Some(vertices)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A font buffer whose `loca` lists one glyph of the given size and whose `glyf` holds a square with
    /// four on-curve points, all deltas zero except the corners.
    fn square_font(short_loca: bool) -> (Vec<u8>, FontInfo, u16) {
        let loca = 0usize;
        let glyf = 64usize;
        let mut data = vec![0u8; 256];
        // The glyph: one contour ending at point three, no instructions, four points.
        let glyph = glyf;
        data[glyph..glyph + 2].copy_from_slice(&1i16.to_be_bytes());
        data[glyph + 2..glyph + 10].copy_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
        data[glyph + 10..glyph + 12].copy_from_slice(&3u16.to_be_bytes());
        data[glyph + 12..glyph + 14].copy_from_slice(&0u16.to_be_bytes());
        let mut at = glyph + 14;
        // Four on-curve points with long deltas: the flag says on curve, no short, no repeat, so each
        // coordinate is a sixteen bit signed delta.
        for _ in 0..4 {
            data[at] = 0x01;
            at += 1;
        }
        // The x deltas of a square: 0, +10, 0, -10.
        for delta in [0i16, 10, 0, -10] {
            data[at..at + 2].copy_from_slice(&delta.to_be_bytes());
            at += 2;
        }
        // The y deltas: 0, 0, +10, 0.
        for delta in [0i16, 0, 10, 0] {
            data[at..at + 2].copy_from_slice(&delta.to_be_bytes());
            at += 2;
        }
        let glyph_size = 14 + 4 + 8 + 8;
        // `loca`: the glyph starts at zero and ends at its size.
        if short_loca {
            data[loca..loca + 2].copy_from_slice(&0u16.to_be_bytes());
            data[loca + 2..loca + 4].copy_from_slice(&((glyph_size / 2) as u16).to_be_bytes());
        } else {
            data[loca..loca + 4].copy_from_slice(&0u32.to_be_bytes());
            data[loca + 4..loca + 8].copy_from_slice(&(glyph_size as u32).to_be_bytes());
        }
        let info = FontInfo {
            fontstart: 0,
            cmap: 0,
            loca: loca as u32,
            head: 0,
            glyf: glyf as u32,
            hhea: 0,
            hmtx: 0,
            vhea: 0,
            vmtx: 0,
            kern: 0,
            gpos: 0,
        };
        // The location format lives at `head + 50`, which overlaps nothing used here.
        data[50..52].copy_from_slice(&(if short_loca { 0u16 } else { 1u16 }).to_be_bytes());
        (data, info, 1)
    }

    /// A square outline reads back as a move and four segments: three lines and the closing one, with
    /// every point on the curve.
    #[test]
    fn a_square_outline_reads_back() {
        let (data, info, glyphs) = square_font(true);
        let shape = glyph_shape(&data, &info, glyphs, 0).expect("a simple glyph");
        assert_eq!(shape[0].kind, VertexKind::Move);
        assert_eq!((shape[0].x, shape[0].y), (0.0, 0.0));
        assert_eq!(shape.len(), 5, "a move and four lines, the last closing");
        assert!(shape[1..].iter().all(|v| v.kind == VertexKind::Line));
        // The four corners of the square, in outline units.
        let corners: Vec<(f32, f32)> = shape[1..].iter().map(|v| (v.x, v.y)).collect();
        assert_eq!(
            corners,
            vec![(10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)]
        );
    }

    /// The long location format reads the same data, which is what a large font uses.
    #[test]
    fn the_long_location_format_reads_the_same_glyph() {
        let (short, info, glyphs) = square_font(false);
        let shape = glyph_shape(&short, &info, glyphs, 0).expect("a simple glyph");
        assert_eq!(shape.len(), 5);
        assert_eq!((shape[1].x, shape[1].y), (10.0, 0.0));
    }

    /// A glyph index past the last glyph, or one whose two locations are equal (an empty glyph like a
    /// space), has no outline.
    #[test]
    fn a_missing_or_empty_glyph_has_no_outline() {
        let (data, info, glyphs) = square_font(true);
        assert!(
            glyph_shape(&data, &info, glyphs, 1).is_none(),
            "past the last glyph"
        );
        // Make the two locations equal: the glyph is empty.
        let mut empty = data.clone();
        empty[2..4].copy_from_slice(&0u16.to_be_bytes());
        assert!(glyph_shape(&empty, &info, glyphs, 0).is_none());
    }

    /// A composite glyph is reported as unsupported instead of being assembled wrongly.
    #[test]
    fn a_composite_glyph_is_reported_unsupported() {
        let (mut data, info, glyphs) = square_font(true);
        data[64..66].copy_from_slice(&(-1i16).to_be_bytes());
        assert!(glyph_shape(&data, &info, glyphs, 0).is_none());
        assert!(
            data[64..66] != [0, 0],
            "the fixture really holds the negative contour count"
        );
    }
}
