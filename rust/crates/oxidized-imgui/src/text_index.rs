//! `ImGuiTextBuffer` and `ImGuiTextIndex` (`imgui.cpp`): an append-only text buffer and the line offsets
//! the log and console widgets use to show a slice of it.
//!
//! The index keeps one offset per line start and only looks at the bytes that were appended since the last
//! call, which is what makes appending a line cheap.

/// `ImGuiTextBuffer`: the accumulated text, without the terminator the reference keeps for `c_str`.
#[derive(Clone, Debug, Default)]
pub struct TextBuffer {
    buf: String,
}

impl TextBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// `append`: grows the buffer and appends the text.
    pub fn append(&mut self, text: &str) {
        self.buf.push_str(text);
    }

    /// `c_str` without the terminator; the offset the index works with is the byte length.
    pub fn text(&self) -> &str {
        &self.buf
    }

    /// `size`: the byte count, which is what the index is told.
    pub fn size(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }
}

/// `ImGuiTextIndex`: the start offset of every line.
#[derive(Clone, Debug, Default)]
pub struct TextIndex {
    pub offsets: Vec<usize>,
    pub end_offset: usize,
}

impl TextIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// `append`: records the offsets of the lines that the newly appended text starts, from `old_size` to
    /// `new_size` of `base`.
    pub fn append(&mut self, base: &str, old_size: usize, new_size: usize) {
        if old_size == new_size {
            return;
        }
        // The first line starts at zero, and so does a line that begins right after a newline.
        if self.end_offset == 0 || base.as_bytes().get(self.end_offset - 1) == Some(&b'\n') {
            self.offsets.push(self.end_offset);
        }
        let mut p = old_size;
        while p < new_size {
            if base.as_bytes()[p] == b'\n' {
                p += 1;
                // A trailing newline at the very end does not start a new line.
                if p < new_size {
                    self.offsets.push(p);
                }
            } else {
                p += 1;
            }
        }
        self.end_offset = self.end_offset.max(new_size);
    }

    /// `LineCount`.
    pub fn line_count(&self) -> usize {
        self.offsets.len()
    }

    /// `GetLineBegin`: where a line starts.
    pub fn line_begin<'a>(&self, base: &'a str, line: usize) -> &'a str {
        match self.offsets.get(line) {
            Some(offset) => &base[*offset..],
            None => &base[base.len()..],
        }
    }

    /// `GetLineEnd`: where a line ends, which is the next line's start or the end offset.
    pub fn line_end<'a>(&self, base: &'a str, line: usize) -> &'a str {
        let start = self.offsets.get(line).copied().unwrap_or(base.len());
        let end = match self.offsets.get(line + 1) {
            Some(next) => (*next).min(base.len()),
            None => self.end_offset.min(base.len()),
        };
        if start <= end {
            &base[start..end]
        } else {
            &base[base.len()..]
        }
    }

    pub fn clear(&mut self) {
        self.offsets.clear();
        self.end_offset = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_offsets_follow_the_reference() {
        let mut buffer = TextBuffer::new();
        let mut index = TextIndex::new();
        let mut port = String::new();
        let dump = |label: &str, index: &TextIndex, port: &mut String| {
            port.push_str(&format!("{label} end {} offsets", index.end_offset));
            for offset in &index.offsets {
                port.push_str(&format!(" {offset}"));
            }
            port.push('\n');
        };
        dump("empty", &index, &mut port);

        buffer.append("one\ntwo\n");
        index.append(buffer.text(), 0, buffer.size());
        dump("first", &index, &mut port);

        let mut old = buffer.size();
        buffer.append("three");
        index.append(buffer.text(), old, buffer.size());
        dump("second", &index, &mut port);

        old = buffer.size();
        buffer.append("\nfour\n");
        index.append(buffer.text(), old, buffer.size());
        dump("third", &index, &mut port);

        old = buffer.size();
        buffer.append("five\n\nsix");
        index.append(buffer.text(), old, buffer.size());
        dump("fourth", &index, &mut port);

        old = buffer.size();
        buffer.append("\nseven\n");
        index.append(buffer.text(), old, buffer.size());
        dump("fifth", &index, &mut port);

        let golden =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/text_index.txt"))
                .expect("text index golden");
        let golden = golden.replace("\r\n", "\n");
        assert_eq!(port, golden, "the line offsets must match the reference");
    }
}
