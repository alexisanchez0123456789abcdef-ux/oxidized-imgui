//! `TableAngledHeadersRow`: it draws one leaning shape per angled column and turns its labels, and its
//! geometry lands in the table's background channel so the cells' index runs stay intact.
//!
//! What it leaves out against the reference (the `RenderTextEllipsis` clipping of long labels, the border
//! lines of the second pass and the highlight quad) is said in the method's doc.

use oxidized_imgui::draw_list::DrawList;
use oxidized_imgui::tables::{angled_headers_metrics, column_flags, table_flags};
use oxidized_imgui::{Context, Vec2};

#[test]
fn a_shape_routed_to_the_background_leaves_the_cells_drawable() {
    // `table_route_to_background` is what the angled header row needs: geometry that is not part of a cell
    // goes to the table's background channel, so the cells' index runs stay whole. This checks that a
    // routed shape and a normal cell can live in the same table.
    let mut ctx = Context::new();
    ctx.io_mut().display_size = Vec2 { x: 800.0, y: 600.0 };
    ctx.set_line_uv_lines(vec![[0.0, 1.0, 0.0, 1.0]; 64]);
    for _frame in 0..3 {
        ctx.io_mut().delta_time = 0.1;
        ctx.begin_frame();
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 16.0, y: 16.0 }),
            Some(Vec2 { x: 400.0, y: 300.0 }),
            true,
        );
        if ctx.begin_table("##t", 1, table_flags::BORDERS_OUTER_H, Vec2::default()) {
            ctx.table_setup_column("A", column_flags::WIDTH_STRETCH, 100.0);
            ctx.table_next_row_flags(table_flags::ROW_HEADERS, 20.0);
            ctx.table_next_column();
            let start = ctx.draw_list().idx_buffer.len();
            ctx.draw_list_mut().add_rect_filled(
                Vec2 { x: 20.0, y: 20.0 },
                Vec2 { x: 60.0, y: 40.0 },
                0xFF00FF00,
            );
            ctx.table_route_to_background(start);
            ctx.table_next_row_flags(0, 0.0);
            ctx.table_next_column();
            ctx.text("cell");
            ctx.end_table();
        }
        ctx.end_window();
        ctx.end_frame();
    }
    // Reaching here without a panicking subtraction is the assertion: the cell's run stayed consistent.
    assert!(!ctx.draw_list().vertices().is_empty());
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
