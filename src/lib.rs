#![no_std]

extern crate alloc;

pub struct Vec<T> {
    ends: alloc::vec::Vec<usize>,
    items: alloc::vec::Vec<T>,
}

impl<T> Vec<T> {
    pub fn delimit(&mut self) {
        self.ends.push(self.items.len());
    }

    pub fn iter(&self) -> impl Iterator<Item = &[T]> {
        let mut start = 0;
        self.ends
            .iter()
            .map(move |&end| (&self.items[start..end], start = end).0)
    }
}

impl<T> Default for Vec<T> {
    fn default() -> Self {
        let (ends, items) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
        Self { ends, items }
    }
}

impl<T> Extend<T> for Vec<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.items.extend(iter);
    }
}
