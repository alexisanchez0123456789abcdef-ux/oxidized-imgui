//! `ImGuiTextFilter` (`imgui.cpp`): parsing a filter expression into include and exclude words and applying
//! it to a text.
//!
//! The reference splits on blanks and commas, gives `-` a meaning (exclude), accepts double quotes to keep a
//! phrase together, and treats a comma as the start of a new alternative group: a text passes when no
//! excluded word matches and every word of at least one group is present.

/// One parsed word: its text and, for the first word of a group, how many include words that group has.
#[derive(Clone, Debug, PartialEq)]
struct Item {
    word: String,
    count_include: usize,
}

#[derive(Clone, Debug, Default)]
pub struct TextFilter {
    input: String,
    items: Vec<Item>,
    count_exclude: usize,
}

impl TextFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_filter(filter: &str) -> Self {
        let mut text_filter = Self::new();
        text_filter.set_filter(filter);
        text_filter
    }

    /// The text in the filter box, which `Build` parses.
    pub fn set_filter(&mut self, filter: &str) {
        self.input.clear();
        // `ImStrncpy` keeps the input bounded; a filter box is 256 bytes in the reference.
        for c in filter.chars().take(255) {
            self.input.push(c);
        }
        self.build();
    }

    pub fn filter(&self) -> &str {
        &self.input
    }

    pub fn is_active(&self) -> bool {
        !self.input.is_empty()
    }

    /// `Build`: parses the input into the item list.
    pub fn build(&mut self) {
        self.items.clear();
        self.count_exclude = 0;
        let bytes = self.input.as_bytes();
        let end = bytes.len();
        let mut seq_start: Option<usize> = None;
        let mut word_b = 0;
        while word_b < end {
            // Trim blanks.
            while word_b < end && (bytes[word_b] == b' ' || bytes[word_b] == b'\t') {
                word_b += 1;
            }
            let is_excl = word_b < end && bytes[word_b] == b'-';
            if is_excl {
                word_b += 1;
            }
            let is_quote = word_b < end && bytes[word_b] == b'"';
            let word_e = if is_quote {
                word_b += 1;
                let mut e = word_b;
                while e < end && bytes[e] != b'"' {
                    e += 1;
                }
                e
            } else {
                let mut e = word_b;
                while e < end && bytes[e] != b' ' && bytes[e] != b',' && bytes[e] != b'\t' {
                    e += 1;
                }
                e
            };
            if word_e > word_b {
                let word = self.input[word_b..word_e].to_owned();
                if is_excl {
                    // The '-' words are kept at the front, which is what makes the matching loop simple.
                    self.items.insert(
                        self.count_exclude,
                        Item {
                            word,
                            count_include: 0,
                        },
                    );
                    self.count_exclude += 1;
                    if let Some(start) = seq_start {
                        seq_start = Some(start + 1);
                    }
                } else {
                    if seq_start.is_none() {
                        seq_start = Some(self.items.len());
                    }
                    self.items.push(Item {
                        word,
                        count_include: 0,
                    });
                    if let Some(start) = seq_start {
                        self.items[start].count_include += 1;
                    }
                }
            }
            // A comma starts a new alternative group.
            if word_e < end && bytes[word_e] == b',' {
                seq_start = None;
            }
            word_b = word_e + 1;
        }
    }

    /// `PassFilter`: no excluded word may match, and every word of at least one group must be present.
    pub fn pass_filter(&self, text: &str) -> bool {
        if self.items.is_empty() {
            return true;
        }
        for item in &self.items[..self.count_exclude] {
            if contains_ignore_case(text, &item.word) {
                return false;
            }
        }
        if self.count_exclude == self.items.len() {
            // Only exclusions: everything that survived them passes.
            return true;
        }
        let mut i = self.count_exclude;
        while i < self.items.len() {
            let group_end = (i + self.items[i].count_include).min(self.items.len());
            let mut all = true;
            for item in &self.items[i..group_end] {
                if !contains_ignore_case(text, &item.word) {
                    all = false;
                    break;
                }
            }
            if all {
                return true;
            }
            i = group_end;
        }
        false
    }
}

/// `ImStristr`: a case-insensitive substring search.
fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let haystack = haystack.to_lowercase();
    let needle = needle.to_lowercase();
    haystack.contains(&needle)
}
