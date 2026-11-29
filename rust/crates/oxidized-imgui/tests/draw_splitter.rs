//! `ImDrawListSplitter` against the reference dump. The probe runs inside a frame (a standalone list aborts
//! before one) and starts from an empty command buffer so both sides begin at the same point.

use oxidized_imgui::Vec2;
use oxidized_imgui::draw_list::DrawList;
use oxidized_imgui::draw_list_splitter::Splitter;

fn dump(label: &str, list: &DrawList) -> String {
    let mut out = format!(
        "{label} cmds {} idx {} vtx {}",
        list.cmd_buffer.len(),
        list.idx_buffer.len(),
        list.vtx_buffer.len()
    );
    for cmd in &list.cmd_buffer {
        out.push_str(&format!(
            " [{:.0},{:.0},{:.0},{:.0} e{} o{}]",
            cmd.clip_rect[0],
            cmd.clip_rect[1],
            cmd.clip_rect[2],
            cmd.clip_rect[3],
            cmd.elem_count,
            cmd.idx_offset
        ));
    }
    out.push('\n');
    out
}

#[test]
fn splitter_merges_like_the_reference() {
    // The probe starts from an empty list whose header carries the full clip, so the port does the same.
    let mut list = DrawList::new();
    list.set_current_clip([0.0, 0.0, 400.0, 300.0]);

    let mut splitter = Splitter::new();
    let mut port = String::new();
    splitter.split(3);
    port.push_str(&dump("split", &list));

    list.add_rect_filled(
        Vec2 { x: 10.0, y: 10.0 },
        Vec2 { x: 30.0, y: 30.0 },
        0xFFFFFFFF,
    );
    splitter.set_current_channel(&mut list, 2);
    port.push_str(&dump("channel2", &list));
    list.add_rect_filled(
        Vec2 { x: 40.0, y: 10.0 },
        Vec2 { x: 60.0, y: 30.0 },
        0xFFFFFFFF,
    );
    splitter.set_current_channel(&mut list, 1);
    port.push_str(&dump("channel1", &list));
    list.add_rect_filled(
        Vec2 { x: 70.0, y: 10.0 },
        Vec2 { x: 90.0, y: 30.0 },
        0xFFFFFFFF,
    );
    splitter.set_current_channel(&mut list, 0);
    list.add_rect_filled(
        Vec2 { x: 100.0, y: 10.0 },
        Vec2 { x: 120.0, y: 30.0 },
        0xFFFFFFFF,
    );
    port.push_str(&dump("channel0", &list));

    splitter.merge(&mut list);
    port.push_str(&dump("merged", &list));

    let golden = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/draw_splitter.txt"
    ))
    .expect("draw splitter golden");
    let golden = golden.replace("\r\n", "\n");
    assert_eq!(port, golden, "the splitter must merge like the reference");
}
