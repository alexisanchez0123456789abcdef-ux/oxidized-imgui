//! The `ImRect` helpers the reference uses everywhere (`imgui_internal.h`): containment, overlap, clipping,
//! expanding and translating. The port keeps its rectangles as `(Vec2, Vec2)` pairs, so these take and return
//! that shape.

use crate::Vec2;

/// A rectangle as the port stores it: minimum and maximum corner.
pub type Rect = (Vec2, Vec2);

fn max2(a: Vec2, b: Vec2) -> Vec2 {
    Vec2 {
        x: if a.x > b.x { a.x } else { b.x },
        y: if a.y > b.y { a.y } else { b.y },
    }
}

fn min2(a: Vec2, b: Vec2) -> Vec2 {
    Vec2 {
        x: if a.x < b.x { a.x } else { b.x },
        y: if a.y < b.y { a.y } else { b.y },
    }
}

/// `ImRect::Contains`: the maximum edge is **exclusive**, which is what makes a zero-sized rectangle contain
/// nothing.
pub fn contains(rect: Rect, point: Vec2) -> bool {
    point.x >= rect.0.x && point.y >= rect.0.y && point.x < rect.1.x && point.y < rect.1.y
}

/// `ImRect::Overlaps`: touching rectangles do not overlap, because both comparisons are strict.
pub fn overlaps(a: Rect, b: Rect) -> bool {
    a.0.x < b.1.x && b.0.x < a.1.x && a.0.y < b.1.y && b.0.y < a.1.y
}

/// `ImRect::ClipWith`: shrinks to the intersection, leaving an inverted rectangle when they do not meet.
pub fn clip_with(rect: Rect, other: Rect) -> Rect {
    (max2(rect.0, other.0), min2(rect.1, other.1))
}

/// `ImRect::ClipWithFull`: like `clip_with` but the result can never be inverted, it collapses to a point.
pub fn clip_with_full(rect: Rect, other: Rect) -> Rect {
    let clamp = |value: Vec2| Vec2 {
        x: value.x.clamp(other.0.x, other.1.x),
        y: value.y.clamp(other.0.y, other.1.y),
    };
    (clamp(rect.0), clamp(rect.1))
}

/// `ImRect::Expand`: grows by the amount on each side; a negative amount shrinks.
pub fn expand(rect: Rect, amount: Vec2) -> Rect {
    (
        Vec2 {
            x: rect.0.x - amount.x,
            y: rect.0.y - amount.y,
        },
        Vec2 {
            x: rect.1.x + amount.x,
            y: rect.1.y + amount.y,
        },
    )
}

/// `ImRect::Translate`.
pub fn translate(rect: Rect, delta: Vec2) -> Rect {
    (
        Vec2 {
            x: rect.0.x + delta.x,
            y: rect.0.y + delta.y,
        },
        Vec2 {
            x: rect.1.x + delta.x,
            y: rect.1.y + delta.y,
        },
    )
}

/// `ImRect::Add`: the bounding box of the two.
pub fn add(a: Rect, b: Rect) -> Rect {
    (min2(a.0, b.0), max2(a.1, b.1))
}

/// `ImRect::IsInverted`.
pub fn is_inverted(rect: Rect) -> bool {
    rect.1.x < rect.0.x || rect.1.y < rect.0.y
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        (Vec2 { x: x0, y: y0 }, Vec2 { x: x1, y: y1 })
    }

    fn show(label: &str, r: Rect) -> String {
        format!(
            "{label} {:.0} {:.0} {:.0} {:.0}\n",
            r.0.x, r.0.y, r.1.x, r.1.y
        )
    }

    #[test]
    fn rect_helpers_match_the_reference() {
        let a = rect(10.0, 10.0, 100.0, 50.0);
        let b = rect(50.0, 30.0, 150.0, 90.0);
        let c = rect(-20.0, 0.0, 5.0, 5.0);

        let mut port = String::new();
        port.push_str(&format!(
            "clip {} {}\n",
            overlaps(a, b) as i32,
            overlaps(a, c) as i32
        ));
        port.push_str(&format!(
            "contains {} {} {}\n",
            contains(a, Vec2 { x: 10.0, y: 10.0 }) as i32,
            contains(a, Vec2 { x: 100.0, y: 50.0 }) as i32,
            contains(a, Vec2 { x: 101.0, y: 50.0 }) as i32
        ));
        port.push_str(&format!(
            "overlaps2 {} {}\n",
            overlaps(a, rect(99.0, 0.0, 200.0, 10.0)) as i32,
            overlaps(a, rect(101.0, 0.0, 200.0, 10.0)) as i32
        ));
        port.push_str(&show("clipped", clip_with(a, b)));
        port.push_str(&show("full", clip_with_full(a, c)));
        port.push_str(&show("expanded", expand(a, Vec2 { x: 5.0, y: 7.0 })));
        port.push_str(&show("translated", translate(a, Vec2 { x: -3.0, y: 4.0 })));
        port.push_str(&show("added", add(a, b)));
        let inverted = rect(100.0, 50.0, 10.0, 10.0);
        port.push_str(&format!(
            "inverted {} {}\n",
            is_inverted(inverted) as i32,
            contains(inverted, Vec2 { x: 40.0, y: 20.0 }) as i32
        ));

        let golden =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/rect_ops.txt"))
                .expect("rect ops golden");
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(port, golden, "the rect helpers must match the reference");
    }
}
