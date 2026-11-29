//! `imstb_truetype.h`: the curve flattening the glyph rasterizer runs before it scans pixels.
//!
//! A TrueType glyph outline is a list of vertices -- move, line, quadratic curve, cubic curve -- and
//! `stbtt_FlattenCurves` turns it into a list of closed polylines, subdividing each curve until the
//! error against the directly drawn line is below the requested flatness. Those polylines are what the
//! rasterizer then fills, so this is the last purely geometric step before pixels.
//!
//! The port keeps the reference's two structural details that matter for the output: the start point
//! of a contour is emitted by its move, and a curve emits only its end point (its start is the previous
//! point), which is why a quadratic contributes `n` points and not `n + 1`.

/// `stbtt_vertex_type`: how the vertex continues the outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexKind {
    /// `STBTT_vmove`: starts a new contour at `(x, y)`.
    Move,
    /// `STBTT_vline`: a straight segment to `(x, y)`.
    Line,
    /// `STBTT_vcurve`: a quadratic curve through the control point `(cx, cy)` to `(x, y)`.
    Curve,
    /// `STBTT_vcubic`: a cubic curve through `(cx, cy)` and `(cx1, cy1)` to `(x, y)`.
    Cubic,
}

/// `stbtt_vertex`: one step of an outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    /// The kind of step.
    pub kind: VertexKind,
    /// The point the step ends at.
    pub x: f32,
    /// The point the step ends at.
    pub y: f32,
    /// The first control point, for curves and cubics.
    pub cx: f32,
    /// The first control point, for curves and cubics.
    pub cy: f32,
    /// The second control point, for cubics only.
    pub cx1: f32,
    /// The second control point, for cubics only.
    pub cy1: f32,
}

impl Vertex {
    /// A move to `(x, y)`.
    pub fn mv(x: f32, y: f32) -> Self {
        Self {
            kind: VertexKind::Move,
            x,
            y,
            cx: 0.0,
            cy: 0.0,
            cx1: 0.0,
            cy1: 0.0,
        }
    }

    /// A line to `(x, y)`.
    pub fn line(x: f32, y: f32) -> Self {
        Self {
            kind: VertexKind::Line,
            ..Self::mv(x, y)
        }
    }

    /// A quadratic curve through `(cx, cy)` to `(x, y)`.
    pub fn curve(cx: f32, cy: f32, x: f32, y: f32) -> Self {
        Self {
            kind: VertexKind::Curve,
            cx,
            cy,
            ..Self::mv(x, y)
        }
    }

    /// A cubic curve through `(cx1, cy1)` and `(cx, cy)` to `(x, y)`.
    pub fn cubic(cx1: f32, cy1: f32, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        Self {
            kind: VertexKind::Cubic,
            cx1,
            cy1,
            ..Self::curve(cx, cy, x, y)
        }
    }
}

/// A point of a flattened contour, `stbtt__point`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Horizontal position in the space the vertices were given in.
    pub x: f32,
    /// Vertical position in the space the vertices were given in.
    pub y: f32,
}

/// The flattened outline: every contour's points, back to back, and how many points each one has.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlattenedCurves {
    /// All points, contour after contour.
    pub points: Vec<Point>,
    /// `contour_lengths`: how many of those points belong to each contour.
    pub contour_lengths: Vec<usize>,
}

/// `stbtt__tesselate_curve`: subdivide a quadratic until the midpoint sits within the flatness of the
/// line drawn straight from start to end. The reference caps the recursion at sixteen levels.
#[allow(clippy::too_many_arguments)]
fn tesselate_curve(
    out: &mut Vec<Point>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    flatness_squared: f32,
    level: i32,
) {
    let mx = (x0 + 2.0 * x1 + x2) / 4.0;
    let my = (y0 + 2.0 * y1 + y2) / 4.0;
    let dx = (x0 + x2) / 2.0 - mx;
    let dy = (y0 + y2) / 2.0 - my;
    if level > 16 {
        return;
    }
    if dx * dx + dy * dy > flatness_squared {
        tesselate_curve(
            out,
            x0,
            y0,
            (x0 + x1) / 2.0,
            (y0 + y1) / 2.0,
            mx,
            my,
            flatness_squared,
            level + 1,
        );
        tesselate_curve(
            out,
            mx,
            my,
            (x1 + x2) / 2.0,
            (y1 + y2) / 2.0,
            x2,
            y2,
            flatness_squared,
            level + 1,
        );
    } else {
        out.push(Point { x: x2, y: y2 });
    }
}

/// `stbtt__tesselate_cubic`: the same idea for a cubic, whose flatness the reference measures as the
/// squared difference between the control polygon length and the chord.
#[allow(clippy::too_many_arguments)]
fn tesselate_cubic(
    out: &mut Vec<Point>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    x3: f32,
    y3: f32,
    flatness_squared: f32,
    level: i32,
) {
    let dx0 = x1 - x0;
    let dy0 = y1 - y0;
    let dx1 = x2 - x1;
    let dy1 = y2 - y1;
    let dx2 = x3 - x2;
    let dy2 = y3 - y2;
    let dx = x3 - x0;
    let dy = y3 - y0;
    let longlen = (dx0 * dx0 + dy0 * dy0).sqrt()
        + (dx1 * dx1 + dy1 * dy1).sqrt()
        + (dx2 * dx2 + dy2 * dy2).sqrt();
    let shortlen = (dx * dx + dy * dy).sqrt();
    let cubic_flatness = longlen * longlen - shortlen * shortlen;
    if level > 16 {
        return;
    }
    if cubic_flatness > flatness_squared {
        let x01 = (x0 + x1) / 2.0;
        let y01 = (y0 + y1) / 2.0;
        let x12 = (x1 + x2) / 2.0;
        let y12 = (y1 + y2) / 2.0;
        let x23 = (x2 + x3) / 2.0;
        let y23 = (y2 + y3) / 2.0;
        let xa = (x01 + x12) / 2.0;
        let ya = (y01 + y12) / 2.0;
        let xb = (x12 + x23) / 2.0;
        let yb = (y12 + y23) / 2.0;
        let mx = (xa + xb) / 2.0;
        let my = (ya + yb) / 2.0;
        tesselate_cubic(
            out,
            x0,
            y0,
            x01,
            y01,
            xa,
            ya,
            mx,
            my,
            flatness_squared,
            level + 1,
        );
        tesselate_cubic(
            out,
            mx,
            my,
            xb,
            yb,
            x23,
            y23,
            x3,
            y3,
            flatness_squared,
            level + 1,
        );
    } else {
        out.push(Point { x: x3, y: y3 });
    }
}

/// `stbtt_FlattenCurves`: every contour of the outline as a polyline.
pub fn flatten_curves(vertices: &[Vertex], objspace_flatness: f32) -> FlattenedCurves {
    let flatness_squared = objspace_flatness * objspace_flatness;
    let contours = vertices
        .iter()
        .filter(|vertex| vertex.kind == VertexKind::Move)
        .count();
    let mut result = FlattenedCurves {
        points: Vec::new(),
        contour_lengths: Vec::with_capacity(contours),
    };
    if contours == 0 {
        return result;
    }
    // The first pass in the reference only counts; here the vector grows instead, which produces the
    // same points because a point is never revisited.
    let mut start = 0usize;
    let mut current: Option<Vertex> = None;
    for &vertex in vertices {
        match vertex.kind {
            VertexKind::Move => {
                if current.is_some() {
                    result.contour_lengths.push(result.points.len() - start);
                }
                start = result.points.len();
                result.points.push(Point {
                    x: vertex.x,
                    y: vertex.y,
                });
            }
            VertexKind::Line => result.points.push(Point {
                x: vertex.x,
                y: vertex.y,
            }),
            VertexKind::Curve => {
                let from = current.expect("a curve follows its contour start");
                tesselate_curve(
                    &mut result.points,
                    from.x,
                    from.y,
                    vertex.cx,
                    vertex.cy,
                    vertex.x,
                    vertex.y,
                    flatness_squared,
                    0,
                );
            }
            VertexKind::Cubic => {
                let from = current.expect("a cubic follows its contour start");
                tesselate_cubic(
                    &mut result.points,
                    from.x,
                    from.y,
                    vertex.cx1,
                    vertex.cy1,
                    vertex.cx,
                    vertex.cy,
                    vertex.x,
                    vertex.y,
                    flatness_squared,
                    0,
                );
            }
        }
        current = Some(vertex);
    }
    result.contour_lengths.push(result.points.len() - start);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A quadratic from `(0,0)` through `(50,100)` to `(100,0)`: `x(t) = 100t` so the curve is
    /// `y = 2x - x^2/50`, and every flattened point has to sit on it.
    #[test]
    fn a_quadratic_is_subdivided_onto_its_own_curve() {
        let outline = [Vertex::mv(0.0, 0.0), Vertex::curve(50.0, 100.0, 100.0, 0.0)];
        let flat = flatten_curves(&outline, 1.0);
        assert_eq!(flat.contour_lengths, vec![flat.points.len()]);
        assert!(flat.points.len() > 2, "the curve needs segments");
        assert_eq!(flat.points[0], Point { x: 0.0, y: 0.0 });
        let last = *flat.points.last().expect("points");
        assert_eq!((last.x, last.y), (100.0, 0.0), "the end point is exact");
        for point in &flat.points {
            let expected = 2.0 * point.x - point.x * point.x / 50.0;
            assert!(
                (point.y - expected).abs() < 0.01,
                "{point:?} is not on the curve, expected y {expected}"
            );
        }
    }

    /// A curve whose control point already lies on the chord needs no subdivision: it contributes its
    /// end point and nothing else.
    #[test]
    fn a_flat_curve_contributes_only_its_end_point() {
        let outline = [Vertex::mv(0.0, 0.0), Vertex::curve(50.0, 0.0, 100.0, 0.0)];
        let flat = flatten_curves(&outline, 1.0);
        assert_eq!(
            flat.points,
            vec![Point { x: 0.0, y: 0.0 }, Point { x: 100.0, y: 0.0 }]
        );
        assert_eq!(flat.contour_lengths, vec![2]);
    }

    /// Two contours keep their own lengths, and the second one starts at its own move.
    #[test]
    fn contours_keep_their_own_lengths() {
        let outline = [
            Vertex::mv(0.0, 0.0),
            Vertex::line(10.0, 0.0),
            Vertex::line(10.0, 10.0),
            Vertex::mv(20.0, 20.0),
            Vertex::line(30.0, 20.0),
        ];
        let flat = flatten_curves(&outline, 1.0);
        assert_eq!(flat.contour_lengths, vec![3, 2]);
        assert_eq!(flat.points.len(), 5);
        assert_eq!(flat.points[3], Point { x: 20.0, y: 20.0 });
    }

    /// An outline with no move has no contours, and the reference returns nothing for it.
    #[test]
    fn an_outline_without_a_move_has_no_contours() {
        let outline = [Vertex::line(10.0, 0.0)];
        let flat = flatten_curves(&outline, 1.0);
        assert!(flat.points.is_empty());
        assert!(flat.contour_lengths.is_empty());
    }
}
