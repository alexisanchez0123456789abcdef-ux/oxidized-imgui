//! `imstb_rectpack.h`: the skyline bottom-left rectangle packer the font atlas build uses.
//!
//! The atlas asks this packer for a place for every glyph rectangle inside the texture it is about to
//! create, and the placements it returns are what `FontAtlasBuildWithStbTruetype` writes the glyph
//! bitmaps at, so they are part of the pixels the goldens pin.
//!
//! Only the default heuristic is ported: `ImFontAtlas` never calls `stbrp_setup_heuristic`, so the
//! best-fit path of the reference is dead for the atlas build. Everything else follows the reference
//! function by function, with the node list as indices instead of pointers.

/// `STBRP__MAXVAL`: the coordinate the packer stores when a rectangle does not fit.
pub const MAXVAL: i32 = 0x7fff_ffff;

/// `stbrp_rect`: the rectangle the atlas wants placed, and where the packer put it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackRect {
    /// Reserved for the caller, which the atlas uses to map back to the glyph.
    pub id: i32,
    /// Input: the width the rectangle needs.
    pub w: i32,
    /// Input: the height the rectangle needs.
    pub h: i32,
    /// Output: the packed position, `MAXVAL` when it did not fit.
    pub x: i32,
    /// Output: the packed position, `MAXVAL` when it did not fit.
    pub y: i32,
    /// Output: whether it was packed at all.
    pub was_packed: bool,
}

/// `stbrp_node`: one step of the skyline, as a link in a list.
#[derive(Clone, Copy, Debug)]
struct Node {
    x: i32,
    y: i32,
    next: Option<usize>,
}

/// `stbrp_context`: the target being packed into.
#[derive(Debug)]
pub struct RectPackContext {
    width: i32,
    height: i32,
    /// `stbrp_setup_allow_out_of_mem(0)` quantizes the widths to this, so the node storage cannot run
    /// out: `align = ceil(width / num_nodes)`, and the atlas passes `num_nodes = width`, so it is one.
    align: i32,
    /// The user nodes followed by the two extra ones the reference allocates.
    nodes: Vec<Node>,
    free_head: Option<usize>,
    active_head: usize,
}

impl RectPackContext {
    /// `stbrp_init_target`: the target rectangle and the scratch nodes the caller provides.
    pub fn new(width: i32, height: i32, num_nodes: i32) -> Self {
        let user = num_nodes.max(0) as usize;
        let extra = user;
        let mut nodes = Vec::with_capacity(user + 2);
        for index in 0..user {
            nodes.push(Node {
                x: 0,
                y: 0,
                next: if index + 1 < user {
                    Some(index + 1)
                } else {
                    None
                },
            });
        }
        // Node 0 is the full width and node 1 the sentinel, which lets the walk not carry the width.
        nodes.push(Node {
            x: 0,
            y: 0,
            next: Some(extra + 1),
        });
        nodes.push(Node {
            x: width,
            y: 1 << 30,
            next: None,
        });
        // `allow_out_of_mem` is false, so the widths are quantized to make the node count enough.
        let align = ((width + num_nodes.max(1) - 1) / num_nodes.max(1)).max(1);
        Self {
            width,
            height,
            align,
            nodes,
            free_head: if user > 0 { Some(0) } else { None },
            active_head: extra,
        }
    }

    /// `stbrp__skyline_find_min_y`: the lowest y a run of `width` starting at `x0` can sit at, and how
    /// much area under it is wasted.
    fn find_min_y(&self, first: usize, x0: i32, width: i32) -> (i32, i32) {
        let x1 = x0 + width;
        let mut min_y = 0;
        let mut waste_area = 0;
        let mut visited_width = 0;
        let mut node = first;
        while self.nodes[node].x < x1 {
            let next_x = self.nodes[self.nodes[node].next.expect("sentinel ends the walk")].x;
            if self.nodes[node].y > min_y {
                waste_area += visited_width * (self.nodes[node].y - min_y);
                min_y = self.nodes[node].y;
                if self.nodes[node].x < x0 {
                    visited_width += next_x - x0;
                } else {
                    visited_width += next_x - self.nodes[node].x;
                }
            } else {
                let mut under_width = next_x - self.nodes[node].x;
                if under_width + visited_width > width {
                    under_width = width - visited_width;
                }
                waste_area += under_width * (min_y - self.nodes[node].y);
                visited_width += under_width;
            }
            node = self.nodes[node].next.expect("sentinel ends the walk");
        }
        (min_y, waste_area)
    }

    /// `stbrp__skyline_find_best_pos` with the bottom-left heuristic: the leftmost run that reaches the
    /// lowest y. It returns the link the new node replaces, as the index of the node pointing at it.
    fn find_best_pos(&self, width: i32, height: i32) -> Option<(i32, i32, Option<usize>, usize)> {
        let mut width = width + self.align - 1;
        width -= width % self.align;
        if width > self.width || height > self.height {
            return None;
        }
        let mut best_y = 1 << 30;
        let mut best: Option<(usize, Option<usize>)> = None;
        let mut prev: Option<usize> = None;
        let mut node = self.active_head;
        while self.nodes[node].x + width <= self.width {
            let (y, _waste) = self.find_min_y(node, self.nodes[node].x, width);
            if y < best_y {
                best_y = y;
                best = Some((node, prev));
            }
            prev = Some(node);
            match self.nodes[node].next {
                Some(next) => node = next,
                None => break,
            }
        }
        let (best_node, best_prev) = best?;
        Some((self.nodes[best_node].x, best_y, best_prev, best_node))
    }

    /// `stbrp__skyline_pack_rectangle`: place one rectangle, or report that it does not fit.
    fn pack_rectangle(&mut self, width: i32, height: i32) -> Option<(i32, i32)> {
        let (x, y, prev_link, best_node) = self.find_best_pos(width, height)?;
        if y + height > self.height || self.free_head.is_none() {
            return None;
        }
        let node = self.free_head.expect("checked above");
        self.nodes[node].x = x;
        self.nodes[node].y = y + height;
        self.free_head = self.nodes[node].next;

        // The reference stitches the new node in at `prev_link` and frees every node the rectangle now
        // covers; with indices the links are rewritten in the same order.
        let mut cur = match prev_link {
            Some(prev) => {
                // The new node goes in where the best run started, in front of that node.
                let cur = self.nodes[prev].next.expect("the link points at a node");
                self.nodes[prev].next = Some(node);
                self.nodes[node].next = Some(cur);
                cur
            }
            None => {
                // The head itself is replaced.
                self.nodes[node].next = Some(self.active_head);
                self.active_head = node;
                best_node
            }
        };
        while let Some(next) = self.nodes[cur].next {
            if self.nodes[next].x <= x + width {
                self.nodes[cur].next = self.free_head;
                self.free_head = Some(cur);
                cur = next;
            } else {
                break;
            }
        }
        self.nodes[node].next = Some(cur);
        if self.nodes[cur].x < x + width {
            self.nodes[cur].x = x + width;
        }
        Some((x, y))
    }

    /// `stbrp_pack_rects`: sort by height and then width, pack, and put the array back in the caller's
    /// order so the placements line up with the input.
    pub fn pack_rects(&mut self, rects: &mut [PackRect]) -> bool {
        let mut order: Vec<usize> = (0..rects.len()).collect();
        order.sort_by(|&a, &b| {
            let (p, q) = (&rects[a], &rects[b]);
            q.h.cmp(&p.h).then(q.w.cmp(&p.w)).then(a.cmp(&b))
        });
        for &index in &order {
            let (w, h) = (rects[index].w, rects[index].h);
            if w == 0 || h == 0 {
                rects[index].x = 0;
                rects[index].y = 0;
            } else if let Some((x, y)) = self.pack_rectangle(w, h) {
                rects[index].x = x;
                rects[index].y = y;
            } else {
                rects[index].x = MAXVAL;
                rects[index].y = MAXVAL;
            }
        }
        let mut all_packed = true;
        for rect in rects.iter_mut() {
            rect.was_packed = !(rect.x == MAXVAL && rect.y == MAXVAL);
            if !rect.was_packed {
                all_packed = false;
            }
        }
        all_packed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: i32, h: i32, id: i32) -> PackRect {
        PackRect {
            id,
            w,
            h,
            ..PackRect::default()
        }
    }

    /// The packer must place every rectangle inside the target and never overlap two of them, which is
    /// what the atlas relies on when it writes glyph bitmaps into the pixels.
    #[test]
    fn the_packer_places_rectangles_without_overlapping() {
        let mut context = RectPackContext::new(64, 64, 64);
        let mut rects = vec![
            rect(10, 10, 0),
            rect(12, 8, 1),
            rect(6, 14, 2),
            rect(20, 5, 3),
            rect(4, 4, 4),
            rect(9, 9, 5),
        ];
        assert!(context.pack_rects(&mut rects), "all of them fit");
        for r in &rects {
            assert!(r.was_packed);
            assert!(r.x >= 0 && r.y >= 0);
            assert!(r.x + r.w <= 64 && r.y + r.h <= 64);
        }
        for (i, a) in rects.iter().enumerate() {
            for b in rects.iter().skip(i + 1) {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
    }

    /// Bottom-left stacks a row from the left edge: two squares of the same size land side by side at
    /// y zero, which is the placement the reference produces for equal glyph rectangles.
    #[test]
    fn the_bottom_left_heuristic_fills_the_row_first() {
        let mut context = RectPackContext::new(64, 64, 64);
        let mut rects = vec![rect(10, 10, 0), rect(10, 10, 1)];
        assert!(context.pack_rects(&mut rects));
        assert_eq!((rects[0].x, rects[0].y), (0, 0));
        assert_eq!((rects[1].x, rects[1].y), (10, 0));
    }

    /// A rectangle wider than the target cannot be packed, and it is reported rather than clamped.
    #[test]
    fn a_rectangle_wider_than_the_target_is_not_packed() {
        let mut context = RectPackContext::new(32, 32, 32);
        let mut rects = vec![rect(8, 8, 0), rect(64, 4, 1)];
        assert!(!context.pack_rects(&mut rects));
        assert!(rects[0].was_packed);
        assert!(!rects[1].was_packed);
        assert_eq!((rects[1].x, rects[1].y), (MAXVAL, MAXVAL));
    }

    /// An empty rectangle needs no space and is still reported as packed, at the origin.
    #[test]
    fn an_empty_rectangle_takes_no_space() {
        let mut context = RectPackContext::new(32, 32, 32);
        let mut rects = vec![rect(0, 12, 0), rect(12, 0, 1), rect(5, 5, 2)];
        assert!(context.pack_rects(&mut rects));
        assert_eq!((rects[0].x, rects[0].y), (0, 0));
        assert_eq!((rects[1].x, rects[1].y), (0, 0));
        assert!(rects[2].was_packed);
    }
}
