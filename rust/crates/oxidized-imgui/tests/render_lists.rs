//! `Context::render_lists` is what the examples walk to paint a frame, and what a real backend walks
//! too: the window list first, then the lists of the children it opened. A child keeps its own list,
//! so a renderer that only looked at `draw_list` would silently drop everything inside one — the
//! symptom the gallery example showed for two rounds. This pins the order and the contents, so a
//! change to the child machinery that stops publishing its list fails here instead of in a picture.

use oxidized_imgui::draw_list::Vec2;
use oxidized_imgui::{Context, WindowFlags};

/// The colour both rects are filled with; it only has to be opaque, since the assertion is on the
/// vertex count and not on the pixels.
const COL: u32 = 0xFFFF_FFFF;

/// One window with one child in it, each drawing a single rectangle.
fn frame_with_a_child() -> Context {
    let mut ctx = Context::new();
    for _frame in 0..2 {
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 10.0, y: 10.0 }),
            Some(Vec2 { x: 200.0, y: 150.0 }),
            true,
        );
        ctx.draw_list_mut().add_rect_filled(
            Vec2 { x: 12.0, y: 12.0 },
            Vec2 { x: 40.0, y: 30.0 },
            COL,
        );
        ctx.begin_child("C", Vec2 { x: 100.0, y: 60.0 }, false);
        ctx.draw_list_mut().add_rect_filled(
            Vec2 { x: 20.0, y: 50.0 },
            Vec2 { x: 60.0, y: 80.0 },
            COL,
        );
        ctx.end_child();
        ctx.end_window();
        ctx.end_frame();
    }
    ctx
}

#[test]
fn the_window_list_comes_before_its_children() {
    let ctx = frame_with_a_child();
    let lists = ctx.render_lists();
    assert_eq!(
        lists.len(),
        2,
        "one list for the window and one for its child, got {:?}",
        lists
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>()
    );
    assert!(
        lists[0].0.starts_with('W'),
        "the window list is presented first, got {}",
        lists[0].0
    );
    assert!(
        lists[1].0.contains("C_"),
        "the child list is presented after its host, got {}",
        lists[1].0
    );
}

#[test]
fn each_list_carries_only_its_own_rectangle() {
    let ctx = frame_with_a_child();
    let lists = ctx.render_lists();
    // The window list also carries the window itself: four vertices for the background and eight for
    // the antialiased border, plus the two triangles of the rectangle drawn into it.
    assert_eq!(
        lists[0].1.vertices().len(),
        16,
        "the window list is its background, its border and the rectangle"
    );
    // The child draws nothing of its own, so its list is exactly the rectangle: two triangles.
    assert_eq!(
        lists[1].1.vertices().len(),
        4,
        "the child list should carry exactly one quad"
    );
    assert_eq!(lists[1].1.indices().len(), 6, "and its two triangles");
}

#[test]
fn an_empty_child_publishes_no_list() {
    let mut ctx = Context::new();
    for _frame in 0..2 {
        ctx.begin_frame();
        ctx.set_next_window_flags(WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE);
        ctx.begin_window_ex(
            "W",
            Some(Vec2 { x: 10.0, y: 10.0 }),
            Some(Vec2 { x: 200.0, y: 150.0 }),
            true,
        );
        ctx.draw_list_mut().add_rect_filled(
            Vec2 { x: 12.0, y: 12.0 },
            Vec2 { x: 40.0, y: 30.0 },
            COL,
        );
        ctx.begin_child("Empty", Vec2 { x: 100.0, y: 60.0 }, false);
        ctx.end_child();
        ctx.end_window();
        ctx.end_frame();
    }
    let lists = ctx.render_lists();
    assert_eq!(
        lists.len(),
        1,
        "a child that drew nothing is not presented, got {:?}",
        lists
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>()
    );
}
