use ropey::Rope;
use crate::common::*;

pub struct FileBuffer {
    text: Rope
}

impl FileBuffer {
    pub fn new() -> Self {
        return FileBuffer {
            text: Rope::new()
        };
    }

    pub fn from_str(text: &str) -> Self {
        return FileBuffer {
            text: Rope::from_str(text)
        };
    }

    pub fn line_count(&self) -> usize {
        return self.text.len_lines();
    }

    pub fn line<'a>(&'a self, index: usize) -> Option<Cow<'a, str>> {
        return self.text.get_line(index).map(|slice| slice.into());
    }

    pub fn insert(&mut self, index: usize, text: &str) {
        self.text.insert(index, text);
    }

    pub fn remove(&mut self, range: Range<usize>) {
        self.text.remove(range);
    }
}
