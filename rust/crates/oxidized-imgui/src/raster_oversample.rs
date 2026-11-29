//! `imstb_truetype.h`: the oversampling prefilters, `stbtt__h_prefilter` and `stbtt__v_prefilter`.
//!
//! Oversampling is how the reference gets smooth glyph edges without a wide kernel in the rasterizer: it
//! rasterizes the glyph at *several times* the final width, then averages groups of samples down to the
//! size it wants. That is why a default font's atlas packs glyphs wider than their advances suggest — the
//! bitmaps going in are the oversampled ones — and it is the piece of the rasterizer this port had
//! recorded as missing.
//!
//! Both filters do the same thing in different directions: a running sum of `kernel` samples, divided by
//! the kernel, written where the first of the group was. The tail of each row or column runs the sum down
//! rather than up, because the samples past the end are zero.

/// `STBTT_MAX_OVERSAMPLE`: the widest kernel the buffer is sized for.
pub const MAX_OVERSAMPLE: usize = 8;

/// `STBTT__OVER_MASK`: the ring buffer's mask.
const OVER_MASK: usize = MAX_OVERSAMPLE - 1;

/// `stbtt__h_prefilter`: average `kernel` horizontal samples into one, in place.
///
/// `stride` is the distance between rows in `pixels`, which the caller may make larger than the width.
/// A kernel of one is a copy and a kernel of zero does nothing.
pub fn h_prefilter(pixels: &mut [u8], width: usize, height: usize, stride: usize, kernel: usize) {
    if kernel <= 1 || kernel > MAX_OVERSAMPLE || width == 0 || height == 0 {
        return;
    }
    let divisor = kernel as u32;
    for row in 0..height {
        let base = row * stride;
        if base + width > pixels.len() {
            return;
        }
        let mut buffer = [0u8; MAX_OVERSAMPLE];
        let mut total = 0u32;
        let safe_width = width.saturating_sub(kernel);
        let mut index = 0usize;
        while index <= safe_width {
            // The reference does this in unsigned arithmetic where the sum can wrap; here it saturates,
            // because a wrap would be a silent wrong pixel and the tail values are discarded anyway.
            total = total
                .saturating_add(pixels[base + index] as u32)
                .saturating_sub(buffer[index & OVER_MASK] as u32);
            buffer[(index + kernel) & OVER_MASK] = pixels[base + index];
            pixels[base + index] = (total / divisor) as u8;
            index += 1;
        }
        while index < width {
            // Past the safe width the incoming samples are the zero padding, so the sum only runs down.
            total = total.saturating_sub(buffer[index & OVER_MASK] as u32);
            pixels[base + index] = (total / divisor) as u8;
            index += 1;
        }
    }
}

/// `stbtt__v_prefilter`: the same average down each column.
pub fn v_prefilter(pixels: &mut [u8], width: usize, height: usize, stride: usize, kernel: usize) {
    if kernel <= 1 || kernel > MAX_OVERSAMPLE || width == 0 || height == 0 {
        return;
    }
    let divisor = kernel as u32;
    for column in 0..width {
        if column >= pixels.len() {
            return;
        }
        let mut buffer = [0u8; MAX_OVERSAMPLE];
        let mut total = 0u32;
        let safe_height = height.saturating_sub(kernel);
        let mut index = 0usize;
        while index <= safe_height {
            let at = index * stride + column;
            if at >= pixels.len() {
                return;
            }
            total = total
                .saturating_add(pixels[at] as u32)
                .saturating_sub(buffer[index & OVER_MASK] as u32);
            buffer[(index + kernel) & OVER_MASK] = pixels[at];
            pixels[at] = (total / divisor) as u8;
            index += 1;
        }
        while index < height {
            let at = index * stride + column;
            if at >= pixels.len() {
                return;
            }
            total = total.saturating_sub(buffer[index & OVER_MASK] as u32);
            pixels[at] = (total / divisor) as u8;
            index += 1;
        }
    }
}

/// `stbtt__oversample_shift`: how far a glyph has to move left or up so the averaged samples line up with
/// the outline they came from.
///
/// One sample per pixel needs no shift; with several, each output pixel covers the average of a group, so
/// its centre sits half a group to the right of the first sample.
pub fn oversample_shift(oversample: usize) -> f32 {
    if oversample == 0 {
        return 0.0;
    }
    -((oversample as f32 - 1.0) / (2.0 * oversample as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A solid block of full coverage keeps its value **except at the two ends**, which is the filter's
    /// design and worth pinning: the running sum has only one sample in the first group and loses one in
    /// the last, because the data it is meant for -- an oversampled glyph bitmap -- has zero samples at
    /// its edges. Measured, not assumed: `[127, 255, 255, 255, 255, 255, 255, 127]`.
    #[test]
    fn a_solid_block_keeps_its_value_except_at_the_ends() {
        let mut line = [255u8; 8];
        h_prefilter(&mut line, 8, 1, 8, 2);
        assert_eq!(line, [127, 255, 255, 255, 255, 255, 255, 127]);
    }

    /// A single lit sample spreads over the outputs whose window covers it rather than vanishing, which is
    /// the point of averaging instead of picking one sample. Measured: the spike at index one reaches
    /// outputs one and two, while output zero -- whose window has only its own sample -- stays dark.
    #[test]
    fn a_single_sample_spreads_over_its_window() {
        let mut line = [0u8; 4];
        line[1] = 255;
        h_prefilter(&mut line, 4, 1, 4, 2);
        assert_eq!(line, [0, 127, 127, 0]);
    }

    /// The vertical filter does the same down a column, and leaves the neighbouring column alone.
    #[test]
    fn the_vertical_filter_averages_down_a_column() {
        // Two columns, four rows, row major with a stride of two. The same measured shape as the
        // horizontal filter: the spike reaches the outputs whose window covers it.
        let mut pixels = vec![0u8; 8];
        pixels[2] = 255; // row 1, column 0
        v_prefilter(&mut pixels, 2, 4, 2, 2);
        assert_eq!(pixels[0], 0, "row 0, column 0");
        assert_eq!(pixels[2], 127, "row 1, column 0");
        assert_eq!(pixels[4], 127, "row 2, column 0");
        assert_eq!(pixels[6], 0, "row 3, column 0");
        assert_eq!(pixels[1], 0, "column 1 is untouched");
        assert_eq!(pixels[3], 0, "column 1 is untouched");
    }

    /// A kernel of one, or more than the buffer holds, changes nothing: the reference's own bounds.
    #[test]
    fn the_filters_leave_the_image_alone_outside_their_bounds() {
        let original = vec![10u8, 20, 30, 40, 50, 60];
        let mut pixels = original.clone();
        h_prefilter(&mut pixels, 3, 2, 3, 1);
        assert_eq!(pixels, original, "a kernel of one is a copy");
        let mut pixels = original.clone();
        h_prefilter(&mut pixels, 3, 2, 3, 0);
        assert_eq!(pixels, original, "a kernel of zero does nothing");
        let mut pixels = original.clone();
        v_prefilter(&mut pixels, 3, 2, 3, 99);
        assert_eq!(pixels, original, "a kernel past the buffer does nothing");
    }

    /// The shift: none for one sample, half a group for several.
    #[test]
    fn the_shift_follows_the_sample_count() {
        assert_eq!(oversample_shift(0), 0.0);
        assert_eq!(oversample_shift(1), 0.0);
        assert_eq!(oversample_shift(2), -0.25);
        assert_eq!(oversample_shift(3), -1.0 / 3.0);
    }
}
