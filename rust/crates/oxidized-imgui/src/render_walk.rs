//! Walking a draw list: the commands in order, each with its own clip, producing one image.
//!
//! This is the second half of the renderer. The first half knows how to fill a triangle; this one walks
//! what the draw list recorded -- a command per draw call, a slice into the shared vertex and index
//! buffers -- and hands each triangle to the rasterizer under that command's clip rectangle. The order
//! matters and the clip matters; the rest (batching by texture, the GPU state a real backend would set
//! up) does not, because the port draws every triangle the list holds in the list's own order.

use crate::draw_list::DrawList;
use crate::render_cpu::{ClipRect, Image, Texture, triangle};

/// What a walk covered and what it could not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    /// Triangles handed to the rasterizer.
    pub triangles: usize,
    /// Commands whose callback the walk skipped: a user callback needs the application's own code.
    pub callbacks: usize,
}

/// Render `list` into `image`, using `texture` for every command that samples one.
///
/// A command's `elem_count` indexes run through the index buffer in threes, and each triple is one
/// triangle over the vertex buffer offset by the command's `vtx_offset`. Commands with a user callback
/// are skipped and counted: the reference calls out to the application there, and the port has no
/// application to call.
pub fn render_list(
    list: &DrawList,
    image: &mut Image,
    texture: Option<&Texture<'_>>,
) -> RenderStats {
    let mut stats = RenderStats::default();
    for cmd in &list.cmd_buffer {
        if cmd.user_callback.is_some() {
            stats.callbacks += 1;
            continue;
        }
        let clip: ClipRect = (
            cmd.clip_rect[0],
            cmd.clip_rect[1],
            cmd.clip_rect[2],
            cmd.clip_rect[3],
        );
        // A list built without a clip stack carries a zeroed rectangle -- the conformance scenarios are
        // exactly that -- and clipping against it would hide every triangle while reporting them drawn.
        // An empty rectangle means "no restriction" here, and the whole image is the restriction.
        let clip = if clip.2 <= clip.0 || clip.3 <= clip.1 {
            (0.0, 0.0, image.width() as f32, image.height() as f32)
        } else {
            clip
        };
        let from = cmd.idx_offset as usize;
        let to = (cmd.idx_offset + cmd.elem_count) as usize;
        if to > list.idx_buffer.len() || cmd.vtx_offset as usize > list.vtx_buffer.len() {
            continue;
        }
        for triple in list.idx_buffer[from..to].chunks_exact(3) {
            let slot = |index: u16| {
                list.vtx_buffer
                    .get(cmd.vtx_offset as usize + index as usize)
            };
            let (Some(a), Some(b), Some(c)) = (slot(triple[0]), slot(triple[1]), slot(triple[2]))
            else {
                continue;
            };
            triangle(image, clip, [a, b, c], texture);
            stats.triangles += 1;
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw_list::{DrawCmd, DrawVert, Vec2};

    const WHITE: u32 = 0xFFFF_FFFF;

    fn vertex(x: f32, y: f32) -> DrawVert {
        DrawVert {
            pos: Vec2 { x, y },
            uv: Vec2 { x: 0.5, y: 0.5 },
            col: WHITE,
        }
    }

    /// A list holding one filled rectangle: four vertices, six indices and one command.
    fn rect_list(clip: [f32; 4]) -> DrawList {
        let mut list = DrawList::default();
        list.vtx_buffer = vec![
            vertex(2.0, 2.0),
            vertex(6.0, 2.0),
            vertex(6.0, 6.0),
            vertex(2.0, 6.0),
        ];
        list.idx_buffer = vec![0, 1, 2, 0, 2, 3];
        list.cmd_buffer = vec![DrawCmd {
            clip_rect: clip,
            elem_count: 6,
            ..Default::default()
        }];
        list
    }

    /// The walk fills what the list recorded: every triangle becomes pixels, and the image outside the
    /// rectangle stays empty.
    #[test]
    fn a_list_renders_its_triangles() {
        let list = rect_list([0.0, 0.0, 8.0, 8.0]);
        let mut image = Image::new(8, 8);
        let stats = render_list(&list, &mut image, None);
        assert_eq!(stats.triangles, 2);
        assert_eq!(image.pixel(4, 4), Some([255, 255, 255, 255]), "inside");
        assert_eq!(image.pixel(0, 0), Some([0, 0, 0, 0]), "outside");
    }

    /// A command's clip rectangle confines its triangles, which is how the reference keeps a widget from
    /// drawing over its parent.
    #[test]
    fn the_command_clip_confines_the_triangles() {
        let list = rect_list([2.0, 2.0, 4.0, 4.0]);
        let mut image = Image::new(8, 8);
        render_list(&list, &mut image, None);
        assert_eq!(
            image.pixel(3, 3),
            Some([255, 255, 255, 255]),
            "inside the clip"
        );
        assert_eq!(
            image.pixel(5, 5),
            Some([0, 0, 0, 0]),
            "inside the rectangle, clipped away"
        );
    }

    /// A command with a user callback is skipped and counted rather than drawing whatever the buffers
    /// happen to hold for it.
    #[test]
    fn a_callback_command_is_skipped() {
        let mut list = rect_list([0.0, 0.0, 8.0, 8.0]);
        list.cmd_buffer[0].user_callback = Some(test_callback);
        let mut image = Image::new(8, 8);
        let stats = render_list(&list, &mut image, None);
        assert_eq!(stats.triangles, 0, "nothing was drawn");
        assert_eq!(stats.callbacks, 1);
        assert!(image.pixels().iter().all(|&byte| byte == 0));
    }

    unsafe extern "C" fn test_callback(_parent: *const DrawList, _cmd: *const DrawCmd) {}

    /// Two commands draw one over the other, in the list's order, each under its own clip.
    #[test]
    fn commands_are_drawn_in_order_with_their_own_clip() {
        let mut list = rect_list([0.0, 0.0, 8.0, 8.0]);
        let mut second = list.cmd_buffer[0];
        second.clip_rect = [0.0, 4.0, 8.0, 8.0];
        list.cmd_buffer.push(second);
        let mut image = Image::new(8, 8);
        let stats = render_list(&list, &mut image, None);
        assert_eq!(stats.triangles, 4, "two commands, two triangles each");
        assert_eq!(image.pixel(4, 5), Some([255, 255, 255, 255]), "lower half");
        assert_eq!(image.pixel(4, 3), Some([255, 255, 255, 255]), "upper half");
        assert_eq!(image.pixel(0, 0), Some([0, 0, 0, 0]), "outside both");
    }
}
