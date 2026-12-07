//! `shade_verts_transform_pos`: the piece `TableAngledHeadersRow` uses to angle its labels. The reference
//! draws each label upright and then turns the vertices it just added around a pivot, so the transform has
//! to be exact: a quarter turn about the origin maps (1, 0) to (0, 1) and leaves the rest alone.

use oxidized_imgui::Vec2;
use oxidized_imgui::draw_list::DrawList;

#[test]
fn a_quarter_turn_about_the_origin_maps_the_axes() {
    let mut list = DrawList::new();
    list.add_rect_filled(Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 4.0, y: 2.0 }, 0xFFFFFFFF);
    let before: Vec<(f32, f32)> = list
        .vertices()
        .iter()
        .map(|vertex| (vertex.pos.x, vertex.pos.y))
        .collect();
    assert_eq!(before.len(), 4);

    // cos(90 degrees) = 0, sin = 1.
    list.shade_verts_transform_pos(0, 4, Vec2 { x: 0.0, y: 0.0 }, 0.0, 1.0, Vec2::default());
    for (vertex, (x, y)) in list.vertices().iter().zip(before.iter()) {
        assert!(
            (vertex.pos.x - (-y)).abs() < 1e-5 && (vertex.pos.y - x).abs() < 1e-5,
            "({x}, {y}) turned into {:?}",
            vertex.pos
        );
    }
}

#[test]
fn the_pivot_and_the_offset_are_both_applied_and_only_the_given_range_moves() {
    let mut list = DrawList::new();
    list.add_rect_filled(Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 2.0, y: 2.0 }, 0xFFFFFFFF);
    list.add_rect_filled(
        Vec2 { x: 10.0, y: 10.0 },
        Vec2 { x: 12.0, y: 12.0 },
        0xFFFFFFFF,
    );
    let untouched = list.vertices()[4].pos;
    // Half a turn about (1, 1) plus an offset: (0,0) -> (1,1) rotated -> (-1,-1) + (1,1) = (0,0)...
    list.shade_verts_transform_pos(
        0,
        4,
        Vec2 { x: 1.0, y: 1.0 },
        -1.0,
        0.0,
        Vec2 { x: 5.0, y: 0.0 },
    );
    for vertex in &list.vertices()[..4] {
        // (x-1, y-1) negated and shifted by (5, 0).
        let x = -(vertex.pos.x - 5.0) + 1.0;
        let y = -(vertex.pos.y) + 1.0;
        assert!(
            (0.0..=2.0).contains(&x) && (0.0..=2.0).contains(&y),
            "the turned rect is not where it should be: {:?}",
            vertex.pos
        );
    }
    assert_eq!(list.vertices()[4].pos, untouched, "the second rect moved");
}
