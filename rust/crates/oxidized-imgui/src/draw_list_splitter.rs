//! `ImDrawListSplitter` (`imgui_draw.cpp`): writes several channels into one draw list and merges them back in
//! order.
//!
//! The splitter keeps one command and index buffer per channel and swaps them with the list's own buffers, so
//! a caller can draw into channel 2 and then into channel 0 without the commands interleaving. `merge` writes
//! the current buffers back, fuses a channel's first command into the previous one when their headers match,
//! renumbers the index offsets and appends everything.

use crate::draw_list::{DrawCmd, DrawList, ImDrawIdx};

/// One channel: the buffers it holds while it is not the current one.
#[derive(Clone, Debug, Default)]
pub struct Channel {
    pub cmd_buffer: Vec<DrawCmd>,
    pub idx_buffer: Vec<ImDrawIdx>,
}

#[derive(Clone, Debug, Default)]
pub struct Splitter {
    current: usize,
    count: usize,
    channels: Vec<Channel>,
}

impl Splitter {
    pub fn new() -> Self {
        Self {
            current: 0,
            count: 1,
            channels: Vec::new(),
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// `Split`: prepares `count` empty channels and makes zero the current one.
    pub fn split(&mut self, count: usize) {
        if self.channels.len() < count {
            self.channels.resize(count, Channel::default());
        }
        self.count = count;
        for channel in self.channels.iter_mut().take(count) {
            channel.cmd_buffer.clear();
            channel.idx_buffer.clear();
        }
        self.current = 0;
    }

    /// `SetCurrentChannel`: stores the list's buffers in the current channel and loads the requested one,
    /// keeping the command buffer consistent with the live header.
    pub fn set_current_channel(&mut self, list: &mut DrawList, index: usize) {
        if self.current == index || index >= self.count {
            return;
        }
        let idx_buffer = core::mem::take(&mut list.idx_buffer);
        let cmd_buffer = core::mem::take(&mut list.cmd_buffer);
        if let Some(channel) = self.channels.get_mut(self.current) {
            channel.cmd_buffer = cmd_buffer;
            channel.idx_buffer = idx_buffer;
        }
        self.current = index;
        if let Some(channel) = self.channels.get(index) {
            list.cmd_buffer = channel.cmd_buffer.clone();
            list.idx_buffer = channel.idx_buffer.clone();
        }
        match list.cmd_buffer.last().copied() {
            None => list.add_draw_cmd(),
            Some(last) if last.elem_count == 0 => {
                let (clip, tex, vtx) = list.cmd_header();
                if let Some(cmd) = list.cmd_buffer.last_mut() {
                    cmd.clip_rect = clip;
                    cmd.tex_ref = tex;
                    cmd.vtx_offset = vtx;
                }
            }
            Some(last) => {
                let (clip, tex, vtx) = list.cmd_header();
                if !same_header(&last, clip, tex, vtx) {
                    list.add_draw_cmd();
                }
            }
        }
    }

    /// `Merge`: writes the current channel back and appends the others in order.
    pub fn merge(&mut self, list: &mut DrawList) {
        if self.count <= 1 {
            return;
        }
        self.set_current_channel(list, 0);
        list.pop_unused_draw_cmd();

        let mut idx_offset = match list.cmd_buffer.last() {
            Some(last) => last.idx_offset + last.elem_count,
            None => 0,
        };
        for index in 1..self.count {
            let Some(channel) = self.channels.get_mut(index) else {
                continue;
            };
            // A trailing empty command is dropped, like `PopUnusedDrawCmd` would.
            if let Some(last) = channel.cmd_buffer.last() {
                if last.elem_count == 0 && last.user_callback.is_none() {
                    channel.cmd_buffer.pop();
                }
            }
            if let Some(last) = list.cmd_buffer.last_mut() {
                if let Some(next) = channel.cmd_buffer.first_mut() {
                    if same_header(last, next.clip_rect, next.tex_ref, next.vtx_offset)
                        && last.user_callback.is_none()
                        && next.user_callback.is_none()
                    {
                        last.elem_count += next.elem_count;
                        idx_offset += next.elem_count;
                        channel.cmd_buffer.remove(0);
                    }
                }
            }
            for cmd in &mut channel.cmd_buffer {
                cmd.idx_offset = idx_offset;
                idx_offset += cmd.elem_count;
            }
        }

        for index in 1..self.count {
            let Some(channel) = self.channels.get(index) else {
                continue;
            };
            list.cmd_buffer.extend_from_slice(&channel.cmd_buffer);
            list.idx_buffer.extend_from_slice(&channel.idx_buffer);
        }

        match list.cmd_buffer.last().copied() {
            None => list.add_draw_cmd(),
            Some(last) if last.user_callback.is_some() => list.add_draw_cmd(),
            Some(last) if last.elem_count == 0 => {
                let (clip, tex, vtx) = list.cmd_header();
                if let Some(cmd) = list.cmd_buffer.last_mut() {
                    cmd.clip_rect = clip;
                    cmd.tex_ref = tex;
                    cmd.vtx_offset = vtx;
                }
            }
            Some(last) => {
                let (clip, tex, vtx) = list.cmd_header();
                if !same_header(&last, clip, tex, vtx) {
                    list.add_draw_cmd();
                }
            }
        }
    }

    /// `Clear`: back to a single channel with no storage.
    pub fn clear(&mut self) {
        self.channels.clear();
        self.current = 0;
        self.count = 1;
    }
}

/// `ImDrawCmd_HeaderCompare`: same clip rectangle, texture and vertex offset.
fn same_header(
    a: &DrawCmd,
    clip_rect: [f32; 4],
    tex_ref: crate::draw_list::TexRef,
    vtx: u32,
) -> bool {
    a.clip_rect == clip_rect
        && a.tex_ref.tex_data == tex_ref.tex_data
        && a.tex_ref.tex_id == tex_ref.tex_id
        && a.vtx_offset == vtx
}
