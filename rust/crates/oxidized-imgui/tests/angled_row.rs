//! `TableAngledHeadersRow`: it draws one leaning shape per angled column and turns its labels, and its
//! geometry lands in the table's background channel so the cells' index runs stay intact.
//!
//! What it leaves out against the reference (the `RenderTextEllipsis` clipping of long labels, the border
//! lines of the second pass and the per-command clip rectangles) is said in the method's doc.

use oxidized_imgui::draw_list::DrawList;
use oxidized_imgui::tables::{angled_headers_metrics, column_flags, table_flags};
use oxidized_imgui::{Context, Vec2};

#[test]
fn the_angled_row_draws_its_shapes_and_the_data_rows_still_draw() {
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    let mut drawn = 0usize;
    for _frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 400.0, y: 300.0 }),
            true,
        );
        let flags = table_flags::BORDERS_INNER_H | table_flags::BORDERS_OUTER_H;
        if ctx.begin_table("##t", 2, flags, Vec2::default()) {
            ctx.table_setup_column("Name", column_flags::ANGLED_HEADER, 100.0);
            ctx.table_setup_column("Value", column_flags::ANGLED_HEADER, 100.0);
            let before = ctx.draw_list().vertices().len();
            ctx.table_angled_headers_row();
            drawn = ctx.draw_list().vertices().len() - before;
            ctx.table_next_row_flags(0, 0.0);
            ctx.table_next_column();
            ctx.text("a");
            ctx.table_next_column();
            ctx.text("b");
            ctx.end_table();
        }
        ctx.end_window();
        ctx.end_frame();
    }
    // Two shapes of four vertices each, the same two quads again for the optional highlight (invisible,
    // but the vertices are emitted as the reference does), plus the two labels' glyphs.
    assert!(drawn >= 16, "the row drew {drawn} vertices");
}

#[test]
fn the_row_height_is_the_geometry_it_reports() {
    // The attribute the row leans by is the one `angled_headers_metrics` gives: pin the relation here so a
    // change in one shows up in the other.
    let metrics = angled_headers_metrics(-50.0, 60.0, 13.0, Vec2 { x: 4.0, y: 2.0 });
    let mut list = DrawList::new();
    let bottom_left = Vec2 { x: 0.0, y: 40.0 };
    let bottom_right = Vec2 { x: 100.0, y: 40.0 };
    let top_left = Vec2 {
        x: bottom_left.x + metrics.header_angled_vector.x,
        y: bottom_left.y + metrics.header_angled_vector.y,
    };
    let top_right = Vec2 {
        x: bottom_right.x + metrics.header_angled_vector.x,
        y: bottom_right.y + metrics.header_angled_vector.y,
    };
    list.add_quad_filled(bottom_right, bottom_left, top_left, top_right, 0xFFFFFFFF);
    let top = list
        .vertices()
        .iter()
        .map(|vertex| vertex.pos.y)
        .fold(f32::INFINITY, f32::min);
    assert!(
        (top - (40.0 - metrics.row_height)).abs() < 1e-3,
        "the shape's top is {top} against a row of {}",
        metrics.row_height
    );
}

#[test]
fn the_default_angle_is_the_reference_one() {
    // `ImGuiStyle::TableAngledHeadersAngle` is 35 degrees in the reference, and the row reads it from the
    // style: pinning the number and the height it produces is what keeps the two-pixel error from coming
    // back. Measured against the reference: max_label_width 39, font size 13, cell padding (4, 2) give a
    // row of 43 and a band from y 68 to y 111.
    let ctx = Context::new();
    let degrees = ctx.style().table_angled_headers_angle.to_degrees();
    assert!(
        (degrees - 35.0).abs() < 1e-4,
        "the default angle is {degrees} degrees, not the reference's 35"
    );

    let padding = ctx.style().cell_padding;
    let metrics = angled_headers_metrics(degrees, 39.0, 13.0, padding);
    assert_eq!(
        metrics.row_height, 43.0,
        "the row comes out {} against the reference's 43",
        metrics.row_height
    );
    // The value the crate used to hard-code, for the record: it is the two pixels that were wrong.
    let old = angled_headers_metrics(-50.0, 39.0, 13.0, padding);
    assert_eq!(old.row_height, 41.0, "the old constant gave 41");
}
