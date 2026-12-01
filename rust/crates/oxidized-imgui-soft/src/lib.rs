//! A software rasterizer for Oxidized-ImGui draw lists, with no dependencies.
//!
//! This is the piece a window backend needs and the crate did not have: the port produces vertices,
//! indices and clip commands, and something has to turn them into pixels. Doing it here, in plain
//! Rust, means the result is testable without a display, and that wiring it to a window is copying a
//! buffer rather than porting a renderer.
//!
//! What it covers: triangles with per vertex colour and an optional texture, sampled with bilinear
//! filtering inside each command's clip rectangle, and the alpha blending the reference expects
//! (source over destination, with the destination premultiplied the way `ImDrawList` writes it).
//!
//! What it does not cover: antialiasing (the port already expands the geometry), the font texture's
//! own format beyond RGBA8, and user callbacks, which are skipped.

use oxidized_imgui::draw_list::{DrawCmd, DrawVert};

/// A colour in the same packed order the draw lists use: `0xAABBGGRR`.
pub type Colour = u32;

/// An RGBA8 image the rasterizer samples from.
#[derive(Clone, Debug)]
pub struct Texture {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// `width * height` pixels, each `0xAABBGGRR`.
    pub pixels: Vec<Colour>,
}

impl Texture {
    /// A texture filled with one colour, which is what the white texel needs.
    pub fn solid(width: usize, height: usize, colour: Colour) -> Self {
        Self {
            width,
            height,
            pixels: vec![colour; width * height],
        }
    }

    /// The texel at that coordinate, clamped to the edge.
    fn at(&self, x: usize, y: usize) -> Colour {
        let x = x.min(self.width.saturating_sub(1));
        let y = y.min(self.height.saturating_sub(1));
        self.pixels[y * self.width + x]
    }

    /// Bilinear sample at texture coordinates in `[0, 1]`.
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 {
            return [1.0, 1.0, 1.0, 1.0];
        }
        // Clamping the coordinate, not the texel index: clamping only the index leaves the fraction
        // pointing at the neighbour, so a sample a hair inside the first texel mixes it almost
        // entirely with the second one. That is what turned the atlas's reserved white texel into a
        // transparent one for every fill whose interpolated coordinate rounded slightly low.
        let x = (u * self.width as f32 - 0.5).clamp(0.0, self.width as f32 - 1.0);
        let y = (v * self.height as f32 - 0.5).clamp(0.0, self.height as f32 - 1.0);
        let x0 = x.floor();
        let y0 = y.floor();
        let fx = x - x0;
        let fy = y - y0;
        let x0 = x0 as usize;
        let y0 = y0 as usize;
        let x1 = x0 + 1;
        let y1 = y0 + 1;
        let a = unpack(self.at(x0, y0));
        let b = unpack(self.at(x1, y0));
        let c = unpack(self.at(x0, y1));
        let d = unpack(self.at(x1, y1));
        let mut out = [0.0f32; 4];
        for channel in 0..4 {
            let top = a[channel] + (b[channel] - a[channel]) * fx;
            let bottom = c[channel] + (d[channel] - c[channel]) * fx;
            out[channel] = top + (bottom - top) * fy;
        }
        out
    }
}

/// `0xAABBGGRR` to floats in that same order.
fn unpack(colour: Colour) -> [f32; 4] {
    [
        (colour & 0xFF) as f32 / 255.0,
        ((colour >> 8) & 0xFF) as f32 / 255.0,
        ((colour >> 16) & 0xFF) as f32 / 255.0,
        ((colour >> 24) & 0xFF) as f32 / 255.0,
    ]
}

/// Floats back to `0xAABBGGRR`, clamped.
fn pack(channels: [f32; 4]) -> Colour {
    let byte = |c: f32| -> u32 { (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u32 };
    byte(channels[0])
        | (byte(channels[1]) << 8)
        | (byte(channels[2]) << 16)
        | (byte(channels[3]) << 24)
}

/// An RGBA8 target the draw data is rasterized into.
#[derive(Clone, Debug)]
pub struct Rasterizer {
    width: usize,
    height: usize,
    pixels: Vec<Colour>,
}

impl Rasterizer {
    /// A target of that size, cleared to transparent black.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
        }
    }

    /// Width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// The pixels, `0xAABBGGRR`, ready for a window to blit.
    pub fn pixels(&self) -> &[Colour] {
        &self.pixels
    }

    /// Clears to a colour.
    pub fn clear(&mut self, colour: Colour) {
        self.pixels.iter_mut().for_each(|pixel| *pixel = colour);
    }

    /// The pixel at that coordinate, for tests and for reading back a frame.
    pub fn pixel(&self, x: usize, y: usize) -> Option<Colour> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.pixels[y * self.width + x])
    }

    /// Rasterizes a whole draw list: every command in order, each clipped to its own rectangle.
    ///
    /// The indices of a command are relative to its `vtx_offset`, exactly as in the reference: a list
    /// that splits into several commands (every clip change does) restarts its numbering at each
    /// command's own vertices. Reading the index as an absolute slot draws the wrong triangles for
    /// every command but the first, which shows up as stray geometry over the whole frame.
    pub fn render(
        &mut self,
        verts: &[DrawVert],
        indices: &[u16],
        commands: &[DrawCmd],
        texture: &Texture,
    ) {
        for command in commands {
            if command.elem_count == 0 {
                continue;
            }
            let start = command.idx_offset as usize;
            let end = start + command.elem_count as usize;
            if end > indices.len() {
                continue;
            }
            let base = command.vtx_offset as usize;
            let clip = command.clip_rect;
            let mut triangle = 0;
            while start + triangle + 2 < end {
                let a = base + indices[start + triangle] as usize;
                let b = base + indices[start + triangle + 1] as usize;
                let c = base + indices[start + triangle + 2] as usize;
                triangle += 3;
                if a >= verts.len() || b >= verts.len() || c >= verts.len() {
                    continue;
                }
                self.triangle(&verts[a], &verts[b], &verts[c], clip, texture);
            }
        }
    }

    /// One triangle with per vertex colour and texture coordinate.
    fn triangle(
        &mut self,
        a: &DrawVert,
        b: &DrawVert,
        c: &DrawVert,
        clip: [f32; 4],
        texture: &Texture,
    ) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        let min_x = a.pos.x.min(b.pos.x).min(c.pos.x).max(clip[0]).max(0.0);
        let min_y = a.pos.y.min(b.pos.y).min(c.pos.y).max(clip[1]).max(0.0);
        let max_x = a
            .pos
            .x
            .max(b.pos.x)
            .max(c.pos.x)
            .min(clip[2])
            .min(self.width as f32 - 1.0);
        let max_y = a
            .pos
            .y
            .max(b.pos.y)
            .max(c.pos.y)
            .min(clip[3])
            .min(self.height as f32 - 1.0);
        if max_x < min_x || max_y < min_y {
            return;
        }
        let area = edge(a.pos, b.pos, c.pos);
        if area == 0.0 {
            return;
        }
        let (ca, cb, cc) = (unpack(a.col), unpack(b.col), unpack(c.col));
        for y in min_y as usize..=(max_y as usize) {
            for x in min_x as usize..=(max_x as usize) {
                let point = oxidized_imgui::Vec2 {
                    x: x as f32 + 0.5,
                    y: y as f32 + 0.5,
                };
                let wa = edge(b.pos, c.pos, point) / area;
                let wb = edge(c.pos, a.pos, point) / area;
                let wc = edge(a.pos, b.pos, point) / area;
                if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                    continue;
                }
                let u = a.uv.x * wa + b.uv.x * wb + c.uv.x * wc;
                let v = a.uv.y * wa + b.uv.y * wb + c.uv.y * wc;
                let texel = texture.sample(u, v);
                let mut source = [0.0f32; 4];
                for channel in 0..4 {
                    let vertex = ca[channel] * wa + cb[channel] * wb + cc[channel] * wc;
                    source[channel] = texel[channel] * vertex;
                }
                // The texture's alpha and the vertex colour's alpha both shape the pixel, and the
                // composite has to be premultiplied before the source-over below. Without this a texel
                // whose alpha is zero still adds its colour at full strength: every glyph quadrant, and
                // every anti-aliased fringe, paints a solid block of the fill colour instead of fading.
                let alpha = source[3];
                for channel in source.iter_mut().take(3) {
                    *channel *= alpha;
                }
                // Source over destination, both straight alpha.
                let index = y * self.width + x;
                let destination = unpack(self.pixels[index]);
                let mut out = [0.0f32; 4];
                for channel in 0..3 {
                    out[channel] = source[channel] + destination[channel] * (1.0 - alpha);
                }
                out[3] = alpha + destination[3] * (1.0 - alpha);
                self.pixels[index] = pack(out);
            }
        }
    }
}

/// Twice the signed area of the triangle `p0 p1 p2`.
fn edge(p0: oxidized_imgui::Vec2, p1: oxidized_imgui::Vec2, p2: oxidized_imgui::Vec2) -> f32 {
    (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxidized_imgui::Vec2;

    fn white() -> Texture {
        Texture::solid(1, 1, 0xFFFF_FFFF)
    }

    fn vert(x: f32, y: f32, colour: Colour) -> DrawVert {
        DrawVert {
            pos: Vec2 { x, y },
            uv: Vec2 { x: 0.5, y: 0.5 },
            col: colour,
        }
    }

    fn quad_command(elems: u32) -> DrawCmd {
        DrawCmd {
            clip_rect: [0.0, 0.0, 64.0, 64.0],
            tex_ref: oxidized_imgui::draw_list::TexRef::default(),
            vtx_offset: 0,
            idx_offset: 0,
            elem_count: elems,
            user_callback: None,
            user_callback_data: core::ptr::null_mut(),
            user_callback_data_size: 0,
            user_callback_data_offset: 0,
        }
    }

    #[test]
    fn a_full_screen_quad_paints_every_pixel() {
        let mut target = Rasterizer::new(8, 8);
        target.clear(0xFF00_0000);
        let verts = [
            vert(0.0, 0.0, 0xFFFF_FFFF),
            vert(8.0, 0.0, 0xFFFF_FFFF),
            vert(8.0, 8.0, 0xFFFF_FFFF),
            vert(0.0, 8.0, 0xFFFF_FFFF),
        ];
        let indices = [0u16, 1, 2, 0, 2, 3];
        target.render(&verts, &indices, &[quad_command(6)], &white());
        assert_eq!(target.pixel(0, 0), Some(0xFFFF_FFFF));
        assert_eq!(target.pixel(7, 7), Some(0xFFFF_FFFF));
    }

    #[test]
    fn the_clip_rectangle_keeps_the_geometry_out() {
        let mut target = Rasterizer::new(8, 8);
        target.clear(0xFF00_0000);
        let verts = [
            vert(0.0, 0.0, 0xFFFF_FFFF),
            vert(8.0, 0.0, 0xFFFF_FFFF),
            vert(8.0, 8.0, 0xFFFF_FFFF),
            vert(0.0, 8.0, 0xFFFF_FFFF),
        ];
        let indices = [0u16, 1, 2, 0, 2, 3];
        let mut command = quad_command(6);
        // Only the top left quarter is inside.
        command.clip_rect = [0.0, 0.0, 4.0, 4.0];
        target.render(&verts, &indices, &[command], &white());
        assert_eq!(target.pixel(1, 1), Some(0xFFFF_FFFF));
        assert_eq!(target.pixel(6, 6), Some(0xFF00_0000));
    }

    #[test]
    fn the_texture_colour_reaches_the_pixels() {
        let mut target = Rasterizer::new(4, 4);
        target.clear(0xFF00_0000);
        let texture = Texture::solid(1, 1, 0xFF00_00FF);
        let verts = [
            vert(0.0, 0.0, 0xFFFF_FFFF),
            vert(4.0, 0.0, 0xFFFF_FFFF),
            vert(4.0, 4.0, 0xFFFF_FFFF),
            vert(0.0, 4.0, 0xFFFF_FFFF),
        ];
        let indices = [0u16, 1, 2, 0, 2, 3];
        target.render(&verts, &indices, &[quad_command(6)], &texture);
        // The texture is pure red in ABGR order, so the red channel is saturated.
        let pixel = target.pixel(2, 2).expect("pixel");
        assert_eq!(pixel & 0xFF, 0xFF);
    }

    #[test]
    fn an_empty_command_draws_nothing() {
        let mut target = Rasterizer::new(4, 4);
        target.clear(0xFF00_0000);
        let verts = [vert(0.0, 0.0, 0xFFFF_FFFF)];
        target.render(&verts, &[0u16, 0, 0], &[quad_command(0)], &white());
        assert_eq!(target.pixel(0, 0), Some(0xFF00_0000));
    }

    /// A texel whose alpha is zero contributes nothing, not even its colour. The font atlas is mostly
    /// transparent texels, so getting this wrong paints every glyph quad a solid block of its colour.
    #[test]
    fn a_transparent_texel_paints_nothing() {
        let mut target = Rasterizer::new(4, 4);
        target.clear(0xFF20_2020);
        let texture = Texture::solid(1, 1, 0x00FF_FFFF);
        let verts = [
            vert(0.0, 0.0, 0xFFFF_FFFF),
            vert(4.0, 0.0, 0xFFFF_FFFF),
            vert(4.0, 4.0, 0xFFFF_FFFF),
            vert(0.0, 4.0, 0xFFFF_FFFF),
        ];
        let indices = [0u16, 1, 2, 0, 2, 3];
        target.render(&verts, &indices, &[quad_command(6)], &texture);
        assert_eq!(
            target.pixel(2, 2),
            Some(0xFF20_2020),
            "the target is untouched"
        );
    }

    /// Sampling the very first texel stays on the first texel. Interpolating across a quad lands a
    /// hair below the centre of an atlas texel all the time, and mixing that with the neighbour on
    /// the far side of the edge turns the reserved white texel transparent.
    #[test]
    fn the_first_texel_does_not_bleed_into_the_next() {
        // A 2x2 texture whose only opaque texel is the top left one.
        let mut texture = Texture::solid(2, 2, 0x00FF_FFFF);
        texture.pixels[0] = 0xFFFF_FFFF;
        let mut target = Rasterizer::new(4, 4);
        target.clear(0xFF00_0000);
        // Every vertex asks for the centre of that texel, which is what a filled rectangle does
        // once its white coordinate has been rewritten.
        let uv = Vec2 {
            x: 0.5 / 2.0,
            y: 0.5 / 2.0,
        };
        let verts = [
            DrawVert {
                pos: Vec2 { x: 0.0, y: 0.0 },
                uv,
                col: 0xFFFF_FFFF,
            },
            DrawVert {
                pos: Vec2 { x: 4.0, y: 0.0 },
                uv,
                col: 0xFFFF_FFFF,
            },
            DrawVert {
                pos: Vec2 { x: 4.0, y: 4.0 },
                uv,
                col: 0xFFFF_FFFF,
            },
            DrawVert {
                pos: Vec2 { x: 0.0, y: 4.0 },
                uv,
                col: 0xFFFF_FFFF,
            },
        ];
        let indices = [0u16, 1, 2, 0, 2, 3];
        target.render(&verts, &indices, &[quad_command(6)], &texture);
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(
                    target.pixel(x, y),
                    Some(0xFFFF_FFFF),
                    "({x},{y}) sampled the transparent neighbour"
                );
            }
        }
    }

    /// A command's indices are relative to its own `vtx_offset`, the way the reference's draw data
    /// means them. A list that splits into several commands -- every clip change does -- would
    /// otherwise draw the first command's vertices again inside the second one's clip, which is a
    /// frame full of stray triangles.
    #[test]
    fn a_command_reads_its_own_vertices() {
        let mut target = Rasterizer::new(8, 4);
        target.clear(0xFF00_0000);
        // Two quads side by side with the same coordinates relative to their own corner, so the only
        // thing telling them apart is the offset the command carries.
        let mut verts = Vec::new();
        for x in [0.0f32, 4.0] {
            verts.extend([
                vert(x, 0.0, 0xFFFF_FFFF),
                vert(x + 4.0, 0.0, 0xFFFF_FFFF),
                vert(x + 4.0, 4.0, 0xFFFF_FFFF),
                vert(x, 4.0, 0xFFFF_FFFF),
            ]);
        }
        let indices = [0u16, 1, 2, 0, 2, 3, 0, 1, 2, 0, 2, 3];
        let mut first = quad_command(6);
        first.clip_rect = [0.0, 0.0, 4.0, 4.0];
        let mut second = quad_command(6);
        second.idx_offset = 6;
        second.vtx_offset = 4;
        second.clip_rect = [4.0, 0.0, 8.0, 4.0];
        target.render(&verts, &indices, &[first, second], &white());
        assert_eq!(target.pixel(1, 1), Some(0xFFFF_FFFF), "the first command");
        assert_eq!(
            target.pixel(6, 1),
            Some(0xFFFF_FFFF),
            "the second command, from its own vertices"
        );
    }
}
