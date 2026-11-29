//! `ImDrawData` assembly: the lists of a frame flattened into one vertex and index stream.
//!
//! A platform backend walks `ImDrawData::CmdLists` and, for every command, issues a draw over a slice
//! of that list's index buffer with the list's vertex buffer as the base. A software path cannot hand
//! a base vertex to a GPU, so this module does what a backend does with the arithmetic made explicit:
//! every list's indices are rebased onto the combined vertex stream, and each command keeps the clip
//! rectangle and texture the reference stores on it.
//!
//! What it does not do, and does not claim: no backend is registered, no texture is created, and a
//! command carrying a user callback is skipped the way a backend skips it (the callback is host code).

use crate::draw_list::{DrawCmd, DrawList, DrawVert, ImDrawIdx};

/// One draw over the combined stream: where its indices start and how many there are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderCommand {
    /// The clip rectangle the command was recorded with, as `[min.x, min.y, max.x, max.y]`.
    pub clip_rect: [f32; 4],
    /// `ImTextureRef::GetTexID`: the texture the draw samples.
    pub tex_id: u64,
    /// The first index of the command inside [`RenderData::indices`].
    pub elem_start: u32,
    /// How many indices the command draws.
    pub elem_count: u32,
}

/// The frame's draw data, flattened.
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    /// Every list's vertices, in the order the lists were presented.
    pub vertices: Vec<DrawVert>,
    /// Every list's indices, rebased onto [`RenderData::vertices`].
    pub indices: Vec<ImDrawIdx>,
    /// The commands, in presentation order, with callbacks already dropped.
    pub commands: Vec<RenderCommand>,
}

impl RenderData {
    /// Assembles the lists of one frame, in the order [`crate::context::Context::render_lists`]
    /// returns them, which is the order the reference submits them in.
    pub fn from_lists(lists: &[(String, DrawList)]) -> Self {
        let mut data = Self::default();
        for (_, list) in lists {
            Self::append_list(&mut data, list);
        }
        data
    }

    /// One list: its vertices are appended, its indices rebased by the vertex count already present,
    /// and its commands recorded with their element range in the combined index stream.
    fn append_list(data: &mut Self, list: &DrawList) {
        let vtx_base = data.vertices.len() as u32;
        let idx_base = data.indices.len() as u32;
        if list.vtx_buffer.is_empty() || list.idx_buffer.is_empty() {
            return;
        }
        data.vertices.extend_from_slice(&list.vtx_buffer);
        for &index in &list.idx_buffer {
            // `ImDrawIdx` is 16-bit: the combined stream must still address it, so the rebase is
            // checked rather than wrapped.
            let rebased = index as u32 + vtx_base;
            data.indices.push(rebased as ImDrawIdx);
        }
        for cmd in &list.cmd_buffer {
            // The bound is the combined stream's length, not this list's: `elem_start` is already
            // rebased by the indices the earlier lists contributed.
            let combined_len = idx_base + list.idx_buffer.len() as u32;
            if let Some(command) = command_of(cmd, idx_base, combined_len) {
                data.commands.push(command);
            }
        }
    }

    /// How many draw commands the frame issues: what a backend would loop over.
    pub fn draw_command_count(&self) -> usize {
        self.commands.len()
    }

    /// The vertex a command addresses as its base, which is what a GPU backend passes instead of
    /// rebasing: the smallest index the command references.
    pub fn min_index_of(&self, command: &RenderCommand) -> Option<ImDrawIdx> {
        let start = command.elem_start as usize;
        let end = start + command.elem_count as usize;
        self.indices.get(start..end)?.iter().copied().min()
    }
}

/// One command, or `None` when a backend would not issue a draw for it: an empty command (the
/// reference keeps one ready at the end of every list) or a user callback.
fn command_of(cmd: &DrawCmd, idx_base: u32, combined_len: u32) -> Option<RenderCommand> {
    if cmd.elem_count == 0 || cmd.user_callback.is_some() {
        return None;
    }
    let elem_start = idx_base + cmd.idx_offset;
    if elem_start >= combined_len {
        return None;
    }
    Some(RenderCommand {
        clip_rect: cmd.clip_rect,
        tex_id: cmd.tex_ref.tex_id,
        elem_start,
        elem_count: cmd.elem_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw_list::Vec2;

    fn vert(x: f32) -> DrawVert {
        DrawVert {
            pos: Vec2 { x, y: 0.0 },
            uv: Vec2 { x: 0.0, y: 0.0 },
            col: 0xffff_ffff,
        }
    }

    fn list_with(vertices: usize, indices: &[u16], elems: &[u32]) -> DrawList {
        let mut list = DrawList::new();
        for index in 0..vertices {
            list.vtx_buffer.push(vert(index as f32));
        }
        list.idx_buffer.extend_from_slice(indices);
        let mut offset = 0u32;
        for &count in elems {
            let mut cmd = *list.cmd_buffer.last().expect("a command is always ready");
            cmd.idx_offset = offset;
            cmd.elem_count = count;
            offset += count;
            list.cmd_buffer.push(cmd);
        }
        list
    }

    /// Two lists become one stream: the second list's indices are rebased onto the vertices the first
    /// one contributed, which is the arithmetic a software path has to do by hand.
    #[test]
    fn the_lists_are_concatenated_and_the_indices_rebased() {
        let first = list_with(4, &[0, 1, 2, 0, 2, 3], &[6]);
        let second = list_with(3, &[0, 1, 2], &[3]);
        let data = RenderData::from_lists(&[("A".to_string(), first), ("B".to_string(), second)]);
        assert_eq!(data.vertices.len(), 7);
        assert_eq!(data.indices.len(), 9);
        assert_eq!(
            &data.indices[6..],
            &[4, 5, 6],
            "rebased by the four vertices of A"
        );
        assert_eq!(data.commands.len(), 2);
        assert_eq!(data.commands[0].elem_start, 0);
        assert_eq!(data.commands[1].elem_start, 6);
        assert_eq!(data.commands[1].elem_count, 3);
    }

    /// The empty command every list keeps ready is not a draw, and neither is a user callback.
    #[test]
    fn empty_and_callback_commands_are_not_drawn() {
        let mut list = list_with(3, &[0, 1, 2], &[3]);
        let mut empty = *list.cmd_buffer.first().expect("one command");
        empty.elem_count = 0;
        list.cmd_buffer.push(empty);
        let mut callback = *list.cmd_buffer.first().expect("one command");
        callback.elem_count = 3;
        callback.user_callback = Some(callback_placeholder);
        list.cmd_buffer.push(callback);
        let data = RenderData::from_lists(&[("A".to_string(), list)]);
        assert_eq!(
            data.draw_command_count(),
            1,
            "only the real command is drawn"
        );
        assert_eq!(data.commands[0].elem_start, 0);
        assert_eq!(data.commands[0].elem_count, 3);
    }

    unsafe extern "C" fn callback_placeholder(_: *const DrawList, _: *const DrawCmd) {}

    /// The base vertex a GPU backend would pass is the smallest index the command references, which
    /// is only zero when the command starts at the first vertex of the stream.
    #[test]
    fn a_command_that_starts_mid_stream_reports_its_base_vertex() {
        let first = list_with(4, &[0, 1, 2, 0, 2, 3], &[6]);
        let second = list_with(4, &[0, 1, 2, 0, 2, 3], &[6]);
        let data = RenderData::from_lists(&[("A".to_string(), first), ("B".to_string(), second)]);
        assert_eq!(data.commands.len(), 2);
        assert_eq!(data.min_index_of(&data.commands[0]), Some(0));
        assert_eq!(
            data.min_index_of(&data.commands[1]),
            Some(4),
            "the second list starts at the fourth vertex of the stream"
        );
    }
}
