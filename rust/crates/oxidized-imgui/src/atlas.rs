//! The atlas texture: the pixels the glyphs are written into, and the texture coordinates that point at
//! them.
//!
//! The packer decides *where* a glyph goes; this is the other half, what the draw list later samples. A
//! glyph bitmap is one byte per pixel of coverage, and the atlas is one byte per pixel of the whole
//! texture, so writing a glyph is a row by row copy with the destination offset by the rectangle the
//! packer returned. The coordinates the draw list uses are that rectangle divided by the texture size,
//! which is why they are computed from the same rectangle and never stored.

use crate::atlas_pack::AtlasRect;

/// One atlas texture: a single channel of coverage, one byte per pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtlasTexture {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl AtlasTexture {
    /// An atlas of `width` by `height` pixels, all transparent.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
        }
    }

    /// The texture's width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The texture's height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// The raw pixels, row major, one byte per pixel.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// One pixel's coverage, or `None` when the position is outside the texture.
    pub fn pixel(&self, x: usize, y: usize) -> Option<u8> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.pixels[y * self.width + x])
    }

    /// `ImFontAtlasBuildRenderBitmapFromRect`: copy a glyph bitmap into the rectangle the packer gave it.
    ///
    /// `source` is one byte per pixel, `source_width` pixels per row, and the bitmap's height comes from
    /// the rectangle. A rectangle that does not fit in the texture, or a source shorter than the
    /// rectangle needs, is refused rather than copied partially: a partially written glyph would show as
    /// torn pixels and there is no honest way to hide that.
    pub fn blit(&mut self, rect: &AtlasRect, source: &[u8], source_width: usize) -> bool {
        let (x, y) = (rect.x as usize, rect.y as usize);
        let (width, height) = (rect.w as usize, rect.h as usize);
        if width == 0 || height == 0 || source_width < width {
            return false;
        }
        if x + width > self.width || y + height > self.height {
            return false;
        }
        if source.len() < source_width * height {
            return false;
        }
        for row in 0..height {
            let from = row * source_width;
            let to = (y + row) * self.width + x;
            self.pixels[to..to + width].copy_from_slice(&source[from..from + width]);
        }
        true
    }

    /// The texture coordinates of a rectangle, as `[u0, v0, u1, v1]`.
    ///
    /// The reference computes these as the rectangle divided by the texture size, in the same shape the
    /// vertex's `uv` field takes, and a one pixel texture maps to the unit square.
    pub fn uv(&self, rect: &AtlasRect) -> [f32; 4] {
        if self.width == 0 || self.height == 0 {
            return [0.0; 4];
        }
        let w = self.width as f32;
        let h = self.height as f32;
        [
            rect.x as f32 / w,
            rect.y as f32 / h,
            (rect.x + rect.w) as f32 / w,
            (rect.y + rect.h) as f32 / h,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: u32, y: u32, w: u32, h: u32) -> AtlasRect {
        AtlasRect { x, y, w, h }
    }

    /// A glyph written at a rectangle lands exactly there and nowhere else, which is what makes two
    /// glyphs in one texture keep their own pixels.
    #[test]
    fn a_bitmap_lands_at_its_rectangle() {
        let mut atlas = AtlasTexture::new(4, 4);
        let glyph = [10u8, 20, 30, 40];
        assert!(atlas.blit(&rect(1, 1, 2, 2), &glyph, 2));
        assert_eq!(atlas.pixel(1, 1), Some(10));
        assert_eq!(atlas.pixel(2, 1), Some(20));
        assert_eq!(atlas.pixel(1, 2), Some(30));
        assert_eq!(atlas.pixel(2, 2), Some(40));
        assert_eq!(atlas.pixel(0, 0), Some(0), "untouched");
        assert_eq!(atlas.pixel(3, 3), Some(0), "untouched");
    }

    /// Two glyphs written one after the other keep their own values, which is the property the packer
    /// exists for and this is the other half of it.
    #[test]
    fn two_bitmaps_do_not_overwrite_each_other() {
        let mut atlas = AtlasTexture::new(4, 2);
        assert!(atlas.blit(&rect(0, 0, 2, 2), &[1, 1, 1, 1], 2));
        assert!(atlas.blit(&rect(2, 0, 2, 2), &[2, 2, 2, 2], 2));
        assert_eq!(atlas.pixel(0, 1), Some(1));
        assert_eq!(atlas.pixel(3, 1), Some(2));
    }

    /// The coordinates are the rectangle divided by the texture size, so a rectangle covering the whole
    /// texture maps to the unit square and a single pixel maps to its own cell.
    #[test]
    fn the_coordinates_follow_the_texture_size() {
        let atlas = AtlasTexture::new(4, 8);
        assert_eq!(atlas.uv(&rect(0, 0, 4, 8)), [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(atlas.uv(&rect(1, 2, 2, 4)), [0.25, 0.25, 0.75, 0.75]);
        assert_eq!(atlas.uv(&rect(0, 0, 1, 1)), [0.0, 0.0, 0.25, 0.125]);
        let empty = AtlasTexture::new(0, 0);
        assert_eq!(empty.uv(&rect(0, 0, 1, 1)), [0.0; 4], "no division by zero");
    }

    /// A bitmap that does not fit, or a source shorter than the rectangle, is refused whole: a partially
    /// written glyph shows as torn pixels and refusing is the only honest answer.
    #[test]
    fn a_bitmap_that_does_not_fit_is_refused() {
        let mut atlas = AtlasTexture::new(4, 4);
        assert!(
            !atlas.blit(&rect(3, 0, 2, 2), &[1, 1, 1, 1], 2),
            "runs off the edge"
        );
        assert!(
            !atlas.blit(&rect(0, 0, 2, 2), &[1, 1], 2),
            "source too short"
        );
        assert!(!atlas.blit(&rect(0, 0, 0, 2), &[], 0), "empty rectangle");
        assert_eq!(atlas.pixels(), &[0u8; 16], "nothing was written");
        assert_eq!(atlas.pixel(4, 0), None, "outside the texture");
    }
}
