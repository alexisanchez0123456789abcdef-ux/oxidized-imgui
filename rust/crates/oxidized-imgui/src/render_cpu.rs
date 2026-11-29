//! A software rasterizer for the draw list's triangles: the port's renderer.
//!
//! The reference hands its triangles to a graphics API and never rasterizes them itself; a port that
//! wants to compare what it draws against what the reference drew needs somewhere to put the pixels, and
//! this is that place. It takes the three vertices a draw command carries -- position, texture coordinate
//! and colour -- and fills the triangle into an RGBA image, sampling a texture and multiplying by the
//! vertex colour, with the command's clip rectangle applied.
//!
//! What it is not: a GPU. There is no depth, no blending mode chosen by the caller, and the coverage is
//! computed per pixel centre rather than with a fixed-point edge stepper, so a triangle edge lands on a
//! slightly different pixel than a particular graphics card would choose. The port's own tests compare
//! whole images against a reference rendering of the same draw list, and that comparison is what keeps
//! this honest; a mismatch in a single edge pixel is a real finding, not noise, because both sides are
//! deterministic.

use crate::draw_list::{DrawVert, Vec2};

/// An RGBA image, one byte per channel, row major.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Image {
    /// A transparent image of `width` by `height`.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height * 4],
        }
    }

    /// The image's width.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The image's height.
    pub fn height(&self) -> usize {
        self.height
    }

    /// The raw RGBA bytes.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// One pixel's four channels, or `None` outside the image.
    pub fn pixel(&self, x: usize, y: usize) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let at = (y * self.width + x) * 4;
        Some([
            self.pixels[at],
            self.pixels[at + 1],
            self.pixels[at + 2],
            self.pixels[at + 3],
        ])
    }

    /// Write one pixel, for tests and for the renderer itself.
    pub fn set(&mut self, x: usize, y: usize, value: [u8; 4]) {
        let at = (y * self.width + x) * 4;
        self.pixels[at..at + 4].copy_from_slice(&value);
    }

    /// An RGBA image from the font atlas's single coverage channel.
    ///
    /// The atlas stores coverage, one byte per pixel, because text is drawn as white shaped by alpha. The
    /// renderer samples RGBA, so the conversion is the obvious one: white, with the coverage as alpha. It
    /// is what makes an atlas usable as a texture without the shader a real backend would have.
    pub fn from_atlas_coverage(atlas: &crate::atlas::AtlasTexture) -> Self {
        let mut image = Self::new(atlas.width(), atlas.height());
        for (index, &coverage) in atlas.pixels().iter().enumerate() {
            image.pixels[index * 4] = 255;
            image.pixels[index * 4 + 1] = 255;
            image.pixels[index * 4 + 2] = 255;
            image.pixels[index * 4 + 3] = coverage;
        }
        image
    }
}

/// A source texture: RGBA, sampled by normalised coordinates.
#[derive(Clone, Debug)]
pub struct Texture<'a> {
    /// The image the coordinates index.
    pub image: &'a Image,
}

impl Texture<'_> {
    /// The nearest texel at a normalised coordinate, clamped to the edge the way the reference's default
    /// sampler is.
    fn sample(&self, u: f32, v: f32) -> [u8; 4] {
        if self.image.width == 0 || self.image.height == 0 {
            return [255, 255, 255, 255];
        }
        let x = (u * self.image.width as f32)
            .floor()
            .clamp(0.0, (self.image.width - 1) as f32) as usize;
        let y = (v * self.image.height as f32)
            .floor()
            .clamp(0.0, (self.image.height - 1) as f32) as usize;
        self.image.pixel(x, y).unwrap_or([255, 255, 255, 255])
    }
}

/// A rectangle to clip against, in pixels: `(min_x, min_y, max_x, max_y)`.
pub type ClipRect = (f32, f32, f32, f32);

/// The signed area of a triangle, twice, which is also the orientation test the coverage uses.
fn edge(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Convert a vertex colour to the channels the reference uses: `IM_COL32_R_SHIFT` and friends.
fn channels(col: u32) -> [u8; 4] {
    [
        (col & 0xff) as u8,
        ((col >> 8) & 0xff) as u8,
        ((col >> 16) & 0xff) as u8,
        ((col >> 24) & 0xff) as u8,
    ]
}

/// Multiply two colours, the way the fixed-function pipeline's modulate does.
fn modulate(texture: [u8; 4], colour: [u8; 4]) -> [u8; 4] {
    let mix = |t: u8, c: u8| ((t as u32 * c as u32 + 127) / 255) as u8;
    [
        mix(texture[0], colour[0]),
        mix(texture[1], colour[1]),
        mix(texture[2], colour[2]),
        mix(texture[3], colour[3]),
    ]
}

/// `ImDrawList::AddTriangleFilled`'s triangle, rendered into `image`.
///
/// The coverage test is the sign of the three edge functions at the pixel centre, which fills any
/// triangle regardless of which way its vertices wind. Pixels outside `clip` are left alone, and the
/// texture coordinate and the colour are interpolated with the barycentric weights, which is what makes a
/// gradient across a triangle come out.
pub fn triangle(
    image: &mut Image,
    clip: ClipRect,
    vertices: [&DrawVert; 3],
    texture: Option<&Texture<'_>>,
) {
    let (v0, v1, v2) = (vertices[0], vertices[1], vertices[2]);
    let area = edge(v0.pos, v1.pos, v2.pos);
    if area == 0.0 || !area.is_finite() {
        // A degenerate triangle covers nothing.
        return;
    }
    let min_x = v0.pos.x.min(v1.pos.x).min(v2.pos.x).max(clip.0).max(0.0);
    let max_x = v0.pos.x.max(v1.pos.x).max(v2.pos.x).min(clip.2);
    let min_y = v0.pos.y.min(v1.pos.y).min(v2.pos.y).max(clip.1).max(0.0);
    let max_y = v0.pos.y.max(v1.pos.y).max(v2.pos.y).min(clip.3);
    if max_x <= min_x || max_y <= min_y {
        return;
    }
    let start_x = min_x.floor().max(0.0) as usize;
    let end_x = (max_x.ceil() as usize).min(image.width);
    let start_y = min_y.floor().max(0.0) as usize;
    let end_y = (max_y.ceil() as usize).min(image.height);
    let colours = [channels(v0.col), channels(v1.col), channels(v2.col)];
    let inverse = 1.0 / area;
    for y in start_y..end_y {
        let py = y as f32 + 0.5;
        for x in start_x..end_x {
            let px = x as f32 + 0.5;
            let point = Vec2 { x: px, y: py };
            let w0 = edge(v1.pos, v2.pos, point) * inverse;
            let w1 = edge(v2.pos, v0.pos, point) * inverse;
            let w2 = edge(v0.pos, v1.pos, point) * inverse;
            // All three weights on the same side of zero: inside. `>= 0.0` for all or `<= 0.0` for all.
            if !((w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0) || (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0)) {
                continue;
            }
            let u = v0.uv.x * w0 + v1.uv.x * w1 + v2.uv.x * w2;
            let v = v0.uv.y * w0 + v1.uv.y * w1 + v2.uv.y * w2;
            let source = match texture {
                Some(texture) => texture.sample(u, v),
                None => [255, 255, 255, 255],
            };
            // The colour is interpolated per channel and then multiplied by the texture, which is what a
            // per-vertex colour and a modulated texture do together.
            let mut colour = [0u8; 4];
            for channel in 0..4 {
                let value = colours[0][channel] as f32 * w0
                    + colours[1][channel] as f32 * w1
                    + colours[2][channel] as f32 * w2;
                colour[channel] = value.clamp(0.0, 255.0) as u8;
            }
            let composed = modulate(source, colour);
            if composed[3] == 0 {
                continue;
            }
            image.set(x, y, composed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertex(x: f32, y: f32, u: f32, v: f32, col: u32) -> DrawVert {
        DrawVert {
            pos: Vec2 { x, y },
            uv: Vec2 { x: u, y: v },
            col,
        }
    }

    const WHITE: u32 = 0xFFFF_FFFF;
    const FULL_CLIP: ClipRect = (0.0, 0.0, 1e9, 1e9);

    /// A triangle covering a whole image fills every pixel with the colour, which is the base case.
    #[test]
    fn a_full_triangle_fills_the_image() {
        let mut image = Image::new(8, 8);
        // A triangle that contains the whole 8 by 8 area: the corners plus an overhang.
        let a = vertex(-10.0, -10.0, 0.0, 0.0, WHITE);
        let b = vertex(20.0, -10.0, 1.0, 0.0, WHITE);
        let c = vertex(0.0, 20.0, 0.0, 1.0, WHITE);
        triangle(&mut image, FULL_CLIP, [&a, &b, &c], None);
        for y in 0..8 {
            for x in 0..8 {
                assert_eq!(
                    image.pixel(x, y),
                    Some([255, 255, 255, 255]),
                    "pixel {x},{y}"
                );
            }
        }
    }

    /// Half the image: a triangle from the top left to the bottom left to the bottom right fills the
    /// lower left half and leaves the other corners alone.
    #[test]
    fn a_half_triangle_covers_half() {
        let mut image = Image::new(8, 8);
        let a = vertex(0.0, 0.0, 0.0, 0.0, WHITE);
        let b = vertex(0.0, 8.0, 0.0, 1.0, WHITE);
        let c = vertex(8.0, 8.0, 1.0, 1.0, WHITE);
        triangle(&mut image, FULL_CLIP, [&a, &b, &c], None);
        assert_eq!(image.pixel(0, 7), Some([255, 255, 255, 255]), "lower left");
        assert_eq!(
            image.pixel(7, 7),
            Some([255, 255, 255, 255]),
            "lower right edge"
        );
        assert_eq!(image.pixel(7, 0), Some([0, 0, 0, 0]), "upper right is out");
        let covered = image
            .pixels()
            .chunks(4)
            .filter(|pixel| pixel[3] == 255)
            .count();
        assert!(
            (28..=36).contains(&covered),
            "about half of 64 pixels: {covered}"
        );
    }

    /// The texture coordinate interpolates, so a gradient texture comes out as a gradient rather than as
    /// a flat colour: the left of a texture sampling from 0 to 1 differs from the right.
    #[test]
    fn the_texture_coordinate_interpolates() {
        // A two pixel texture: black on the left, white on the right.
        let mut source = Image::new(2, 1);
        source.set(0, 0, [0, 0, 0, 255]);
        source.set(1, 0, [255, 255, 255, 255]);
        let texture = Texture { image: &source };
        let mut image = Image::new(4, 1);
        let a = vertex(0.0, 0.0, 0.0, 0.5, WHITE);
        let b = vertex(4.0, 0.0, 1.0, 0.5, WHITE);
        let c = vertex(0.0, 4.0, 0.0, 1.0, WHITE);
        triangle(
            &mut image,
            (0.0, 0.0, 4.0, 1.0),
            [&a, &b, &c],
            Some(&texture),
        );
        let left = image.pixel(0, 0).expect("a pixel");
        let right = image.pixel(3, 0).expect("a pixel");
        assert!(
            left[0] < right[0],
            "left {left:?} darker than right {right:?}"
        );
    }

    /// The clip rectangle is honoured: a triangle outside it changes nothing, and the image is untouched
    /// elsewhere.
    #[test]
    fn the_clip_rectangle_is_honoured() {
        let mut image = Image::new(8, 8);
        let a = vertex(-10.0, -10.0, 0.0, 0.0, WHITE);
        let b = vertex(20.0, -10.0, 1.0, 0.0, WHITE);
        let c = vertex(0.0, 20.0, 0.0, 1.0, WHITE);
        triangle(&mut image, (2.0, 2.0, 4.0, 4.0), [&a, &b, &c], None);
        assert_eq!(image.pixel(3, 3), Some([255, 255, 255, 255]), "inside");
        assert_eq!(image.pixel(0, 0), Some([0, 0, 0, 0]), "outside the clip");

        let before = image.clone();
        let far = vertex(20.0, 20.0, 0.0, 0.0, WHITE);
        let far_b = vertex(30.0, 20.0, 0.0, 0.0, WHITE);
        let far_c = vertex(20.0, 30.0, 0.0, 0.0, WHITE);
        triangle(
            &mut image,
            (0.0, 0.0, 8.0, 8.0),
            [&far, &far_b, &far_c],
            None,
        );
        assert_eq!(
            image, before,
            "a triangle outside the image changes nothing"
        );
    }

    /// A degenerate triangle covers nothing instead of dividing by zero.
    #[test]
    fn a_degenerate_triangle_covers_nothing() {
        let mut image = Image::new(4, 4);
        let a = vertex(1.0, 1.0, 0.0, 0.0, WHITE);
        let b = vertex(2.0, 2.0, 0.0, 0.0, WHITE);
        let c = vertex(3.0, 3.0, 0.0, 0.0, WHITE);
        triangle(&mut image, FULL_CLIP, [&a, &b, &c], None);
        assert!(image.pixels().iter().all(|&byte| byte == 0));
    }
}
