//! `ImGuiListClipperRange` and the sorting the list clipper does on it (`imgui.cpp`, `imgui_internal.h`).
//!
//! A range is either item indices or absolute positions that are converted to indices later; the clipper
//! collects several of them (the visible window, the navigation rect, the box-selection rect, the frozen
//! items) and fuses them so it can step through the union.

/// One range of the clipper: `min..max` as indices, or positions waiting to become indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipperRange {
    pub min: i32,
    pub max: i32,
    /// `Begin`/`End` hold absolute positions that are converted to indices later.
    pub pos_to_index_convert: bool,
    pub pos_to_index_offset_min: i8,
    pub pos_to_index_offset_max: i8,
}

impl ClipperRange {
    /// `FromIndices`.
    pub fn from_indices(min: i32, max: i32) -> Self {
        Self {
            min,
            max,
            pos_to_index_convert: false,
            pos_to_index_offset_min: 0,
            pos_to_index_offset_max: 0,
        }
    }

    /// `FromPositions`: the floats are truncated, like the reference's cast.
    pub fn from_positions(y1: f32, y2: f32, off_min: i8, off_max: i8) -> Self {
        Self {
            min: y1 as i32,
            max: y2 as i32,
            pos_to_index_convert: true,
            pos_to_index_offset_min: off_min,
            pos_to_index_offset_max: off_max,
        }
    }
}

/// `ImGuiListClipper_SortAndFuseRanges`: orders the ranges from `offset` on by their minimum and fuses the
/// overlapping ones, which is what lets the clipper step through a union instead of the parts.
pub fn sort_and_fuse_ranges(ranges: &mut Vec<ClipperRange>, offset: usize) {
    if ranges.len().saturating_sub(offset) <= 1 {
        return;
    }
    // Bubble sort, like the reference: there are only a handful of ranges.
    let mut sort_end = ranges.len() - offset;
    while sort_end > 1 {
        sort_end -= 1;
        for i in offset..sort_end + offset {
            if ranges[i].min > ranges[i + 1].min {
                ranges.swap(i, i + 1);
            }
        }
    }
    // Fuse as much as possible.
    let mut i = 1 + offset;
    while i < ranges.len() {
        if ranges[i - 1].max < ranges[i].min {
            i += 1;
            continue;
        }
        ranges[i - 1].min = ranges[i - 1].min.min(ranges[i].min);
        ranges[i - 1].max = ranges[i - 1].max.max(ranges[i].max);
        ranges.remove(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_fuse_like_the_reference() {
        let mut port = String::new();
        let dump = |label: &str, ranges: &[ClipperRange], port: &mut String| {
            port.push_str(label);
            for range in ranges {
                port.push_str(&format!(" {}..{}", range.min, range.max));
            }
            port.push('\n');
        };

        let mut ranges = vec![
            ClipperRange::from_indices(10, 20),
            ClipperRange::from_indices(15, 25),
            ClipperRange::from_indices(30, 40),
            ClipperRange::from_indices(40, 50),
        ];
        dump("input", &ranges, &mut port);
        sort_and_fuse_ranges(&mut ranges, 0);
        dump("fused", &ranges, &mut port);

        let mut unsorted = vec![
            ClipperRange::from_indices(50, 60),
            ClipperRange::from_indices(5, 8),
            ClipperRange::from_indices(9, 12),
        ];
        sort_and_fuse_ranges(&mut unsorted, 0);
        dump("sorted", &unsorted, &mut port);

        let mut with_prefix = vec![
            ClipperRange::from_indices(100, 200),
            ClipperRange::from_indices(30, 40),
            ClipperRange::from_indices(10, 20),
            ClipperRange::from_indices(5, 25),
        ];
        sort_and_fuse_ranges(&mut with_prefix, 1);
        dump("prefix", &with_prefix, &mut port);

        let mut single = vec![ClipperRange::from_indices(7, 9)];
        sort_and_fuse_ranges(&mut single, 0);
        dump("single", &single, &mut port);

        let mut positions = vec![
            ClipperRange::from_positions(10.7, 20.2, -1, 2),
            ClipperRange::from_positions(5.5, 15.0, 0, 0),
        ];
        sort_and_fuse_ranges(&mut positions, 0);
        dump("positions", &positions, &mut port);
        port.push_str(&format!(
            "flags {} {} {}\n",
            positions[0].pos_to_index_convert as i32,
            positions[0].pos_to_index_offset_min,
            positions[0].pos_to_index_offset_max
        ));

        let golden = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/list_clipper.txt"
        ))
        .expect("list clipper golden");
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(port, golden, "the clipper ranges must match the reference");
    }
}
