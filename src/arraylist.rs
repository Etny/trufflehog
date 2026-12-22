use std::ops::{Index, IndexMut};

pub struct ArrayList<const N: usize, T: Copy + std::fmt::Debug> {
    pub list: [T; N],
    pub cursor: usize,
}

impl<const N: usize, T: Copy + std::fmt::Debug> ArrayList<N, T> {
    pub fn push(&mut self, val: T) {
        debug_assert!(self.cursor < N);

        self.list[self.cursor] = val;
        self.cursor += 1;
    }

    pub fn pop(&mut self) -> T {
        debug_assert!(self.cursor != 0);

        self.cursor -= 1;
        self.list[self.cursor]
    }

    pub fn insert(&mut self, at: usize, val: T) {
        debug_assert!(at < self.cursor);

        let mut cursor = self.cursor;

        while cursor > at {
            self.list[cursor] = self.list[cursor - 1];
            cursor -= 1;
        }

        self.list[at] = val;
        self.cursor += 1;

        debug_assert!(self.cursor < N);
    }

    // See comment above about the index
    pub fn remove(&mut self, at: usize) {
        debug_assert!(at < self.cursor);

        let mut cursor = at;

        while cursor < self.cursor - 1 {
            self.list[cursor] = self.list[cursor + 1];
            cursor += 1;
        }

        self.cursor -= 1;
    }

    pub fn len(&self) -> usize {
        self.cursor
    }
}

impl<const N: usize, T: Copy + std::fmt::Debug> Index<usize> for ArrayList<N, T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < self.cursor);

        &self.list[index]
    }
}

impl<const N: usize, T: Copy + std::fmt::Debug> IndexMut<usize> for ArrayList<N, T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < self.cursor);
        &mut self.list[index]
    }
}

impl<const N: usize, T: Copy + std::fmt::Debug> Default for ArrayList<N, T>
where
    T: Default + Copy,
{
    fn default() -> Self {
        Self {
            list: [T::default(); N],
            cursor: 0,
        }
    }
}
