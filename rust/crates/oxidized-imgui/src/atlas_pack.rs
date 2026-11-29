//! `imgui_draw.cpp`: the atlas rectangle adder, `ImFontAtlasPackAddRect`.
//!
//! The font atlas places every glyph and every custom rectangle inside one texture, and it does it with
//! the skyline packer from `imstb_rectpack.h`. This module is the layer above: it adds the padding to
//! each request, asks the packer, tracks the bounds actually used, and reports failure when the atlas
//! cannot make room.
//!
//! What it does not do, and says so: growing the texture. The reference retries up to three times and
//! calls `ImFontAtlasTextureMakeSpace` between attempts; making space means reallocating the texture and
//! repacking everything, which belongs with the texture owner, so here an attempt that does not fit is
//! reported and the caller decides.

use crate::rect_pack::{PackRect, RectPackContext};

/// `ImTextureRect`: where a request landed inside the atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasRect {
    /// Left edge of the rectangle, padding included in the packer's answer.
    pub x: u32,
    /// Top edge of the rectangle.
    pub y: u32,
    /// Width asked for, without the padding the packer added.
    pub w: u32,
    /// Height asked for.
    pub h: u32,
}

/// `ImFontAtlasBuilder`'s packing half: the packer, the padding, and the bounds reached so far.
#[derive(Debug)]
pub struct AtlasPacker {
    context: RectPackContext,
    /// `TexGlyphPadding`: how much space every rectangle reserves around itself.
    padding: u32,
    /// `MaxRectSize`: the largest single request seen, which is what the texture has to fit.
    max_rect_size: (u32, u32),
    /// `MaxRectBounds`: the furthest point any placed rectangle reached, padding included.
    max_rect_bounds: (u32, u32),
}

impl AtlasPacker {
    /// A packer for an atlas of `width` by `height`, reserving `padding` around every rectangle.
    pub fn new(width: u32, height: u32, padding: u32) -> Self {
        Self {
            // The packer's scratch nodes are one per pixel column, like the reference passes `width`.
            context: RectPackContext::new(width as i32, height as i32, width as i32),
            padding,
            max_rect_size: (0, 0),
            max_rect_bounds: (0, 0),
        }
    }

    /// The largest single request placed so far.
    pub fn max_rect_size(&self) -> (u32, u32) {
        self.max_rect_size
    }

    /// The furthest point any placement reached, padding included.
    pub fn max_rect_bounds(&self) -> (u32, u32) {
        self.max_rect_bounds
    }

    /// `ImFontAtlasPackAddRect`: try to place a `width` by `height` rectangle, or report that the atlas
    /// has no room for it.
    ///
    /// The reference retries three times, growing the texture between attempts; without the texture here
    /// there is nothing to grow, so this is the single attempt and the caller decides what to do with a
    /// `None`. The rectangle is packed with the padding added on both axes, and the returned position is
    /// where the packer put it.
    pub fn add_rect(&mut self, width: u32, height: u32) -> Option<AtlasRect> {
        if width == 0 || height == 0 {
            return None;
        }
        self.max_rect_size.0 = self.max_rect_size.0.max(width);
        self.max_rect_size.1 = self.max_rect_size.1.max(height);
        let mut request = PackRect {
            w: (width + self.padding) as i32,
            h: (height + self.padding) as i32,
            ..PackRect::default()
        };
        if !self.context.pack_rects(std::slice::from_mut(&mut request)) {
            return None;
        }
        let placed = AtlasRect {
            x: request.x as u32,
            y: request.y as u32,
            w: width,
            h: height,
        };
        self.max_rect_bounds.0 = self
            .max_rect_bounds
            .0
            .max(placed.x + placed.w + self.padding);
        self.max_rect_bounds.1 = self
            .max_rect_bounds
            .1
            .max(placed.y + placed.h + self.padding);
        Some(placed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rectangles placed one after another do not overlap and stay inside the atlas, which is the whole
    /// contract the glyph bitmaps rely on when they are written into the texture.
    #[test]
    fn the_placed_rectangles_do_not_overlap() {
        let mut packer = AtlasPacker::new(64, 64, 1);
        let mut placed = Vec::new();
        for (width, height) in [(10, 10), (12, 8), (6, 14), (20, 5)] {
            let rect = packer.add_rect(width, height).expect("room for it");
            assert!(rect.x + rect.w <= 64 && rect.y + rect.h <= 64);
            placed.push(rect);
        }
        for (index, a) in placed.iter().enumerate() {
            for b in placed.iter().skip(index + 1) {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
    }

    /// The bounds the builder reports are the furthest point reached, padding included, which is what the
    /// texture sizing is derived from.
    #[test]
    fn the_bounds_track_the_furthest_placement() {
        let mut packer = AtlasPacker::new(64, 64, 2);
        assert_eq!(packer.max_rect_bounds(), (0, 0));
        let rect = packer.add_rect(10, 10).expect("room");
        assert_eq!(packer.max_rect_bounds(), (rect.x + 10 + 2, rect.y + 10 + 2));
        assert_eq!(packer.max_rect_size(), (10, 10));
        let second = packer.add_rect(20, 4).expect("room");
        assert_eq!(packer.max_rect_size(), (20, 10), "the largest per axis");
        assert!(packer.max_rect_bounds().0 >= second.x + 20 + 2);
    }

    /// A request larger than the atlas is reported as unpacked rather than clamped into a wrong place.
    #[test]
    fn a_rectangle_larger_than_the_atlas_is_refused() {
        let mut packer = AtlasPacker::new(32, 32, 0);
        assert!(packer.add_rect(8, 8).is_some());
        assert!(
            packer.add_rect(64, 4).is_none(),
            "wider than the atlas, so it has nowhere to go"
        );
        assert!(
            packer.add_rect(0, 4).is_none(),
            "an empty request is refused"
        );
    }

    /// The padding is real space: two rectangles that would touch without it are pushed apart.
    #[test]
    fn the_padding_separates_the_rectangles() {
        let mut packer = AtlasPacker::new(32, 8, 2);
        let first = packer.add_rect(4, 4).expect("room");
        let second = packer.add_rect(4, 4).expect("room");
        assert!(
            second.x >= first.x + first.w + 2 || second.y >= first.y + first.h + 2,
            "the padding keeps them apart: {first:?} and {second:?}"
        );
    }
}
