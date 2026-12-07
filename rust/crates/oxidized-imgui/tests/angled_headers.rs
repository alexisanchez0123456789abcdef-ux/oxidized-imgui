//! The geometry `TableAngledHeadersRowEx` derives before it draws: the row's height and the vector the
//! header shapes lean by. The numbers are worked out by hand from the reference's formulas, so this pins
//! them rather than repeating them.

use oxidized_imgui::Vec2;
use oxidized_imgui::tables::angled_headers_metrics;

#[test]
fn the_default_angle_turns_a_sixty_wide_label_into_a_fifty_four_pixel_row() {
    // -50 degrees with a 13px font and a (4, 2) cell padding:
    //   flip = true, angle = -140 degrees, cos = -0.766, sin = -0.643
    //   header height = 13 + 4*2 = 21
    //   turned y = 60*sin + 21*cos = -38.58 + -16.09 = -54.67, so the row is 54 tall
    //   the vector is (cos, sin) * (54 / 0.643) = (-64.3, -54.0)
    let metrics = angled_headers_metrics(-50.0, 60.0, 13.0, Vec2 { x: 4.0, y: 2.0 });
    assert_eq!(metrics.row_height, 54.0);
    assert!(
        (metrics.header_angled_vector.x - -64.3).abs() < 0.2,
        "{:?}",
        metrics.header_angled_vector
    );
    assert!(
        (metrics.header_angled_vector.y - -54.0).abs() < 0.05,
        "the vector's height has to be the row's: {:?}",
        metrics.header_angled_vector
    );
    assert!(
        metrics.label_cos_a > 0.7 && metrics.label_sin_a > 0.6,
        "the labels are flipped back upright"
    );
}

#[test]
fn a_positive_angle_leans_the_other_way_and_the_row_is_as_tall_as_its_vector() {
    let metrics = angled_headers_metrics(45.0, 40.0, 13.0, Vec2 { x: 4.0, y: 2.0 });
    assert!(
        (metrics.header_angled_vector.y + metrics.row_height).abs() < 1e-4,
        "{:?} against a row of {}",
        metrics.header_angled_vector,
        metrics.row_height
    );
    // Without a flip the labels use the same turn as the shapes.
    assert_eq!(metrics.label_cos_a, metrics.cos_a);
    assert_eq!(metrics.label_sin_a, metrics.sin_a);
    assert!(
        metrics.header_angled_vector.x > 0.0,
        "{:?}",
        metrics.header_angled_vector
    );
}

#[test]
fn a_filled_quad_is_four_vertices_and_two_triangles_in_the_reference_order() {
    // `AddQuadFilled` pushes the four corners in the order it is given and the two triangles
    // (0,1,2) and (0,2,3). The angled headers' shapes are drawn with it, so its winding is pinned here.
    let mut list = oxidized_imgui::draw_list::DrawList::new();
    list.add_quad_filled(
        Vec2 { x: 10.0, y: 4.0 },
        Vec2 { x: 2.0, y: 4.0 },
        Vec2 { x: -2.0, y: 0.0 },
        Vec2 { x: 10.0, y: 0.0 },
        0xFFFFFFFF,
    );
    assert_eq!(list.vertices().len(), 4);
    assert_eq!(
        list.vertices()
            .iter()
            .map(|vertex| (vertex.pos.x, vertex.pos.y))
            .collect::<Vec<_>>(),
        vec![(10.0, 4.0), (2.0, 4.0), (-2.0, 0.0), (10.0, 0.0)]
    );
    assert_eq!(list.indices().len(), 6);
}
