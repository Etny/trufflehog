use std::ops::{Index, IndexMut};

pub struct ArrayList<const N: usize, T: Copy + std::fmt::Debug> {
    pub list: [T; N],
    pub cursor: usize,
}

impl<const N: usize, T: Copy + std::fmt::Debug> ArrayList<N, T> {
    pub fn push(&mut self, val: T) {
        #[cfg(debug_assertions)]
        if self.cursor >= N {
            panic!("ArrayList overflow");
        }

        self.list[self.cursor] = val;
        self.cursor += 1;
    }

    pub fn pop(&mut self) -> T {
        #[cfg(debug_assertions)]
        if self.cursor == 0 {
            panic!("ArrayList empty");
        }

        self.cursor -= 1;
        self.list[self.cursor]
    }

    pub fn insert(&mut self, at: usize, val: T) {
        #[cfg(debug_assertions)]
        if at >= self.cursor {
            panic!(
                "Tried to insert {:?} at {} with length {}",
                val, at, self.cursor
            );
        }
        let mut cursor = self.cursor;

        while cursor > at {
            self.list[cursor] = self.list[cursor - 1];
            cursor -= 1;
        }

        self.list[at] = val;
        self.cursor += 1;

        #[cfg(debug_assertions)]
        if self.cursor >= N {
            panic!("Arraylist overflow!")
        }
    }

    // See comment above about the index
    pub fn remove(&mut self, at: usize) {
        #[cfg(debug_assertions)]
        if at >= self.cursor {
            panic!("Tried to remove at {} with length {}", at, self.cursor);
        }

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
        #[cfg(debug_assertions)]
        if index >= self.cursor {
            panic!("Out of bounds index!");
        }

        &self.list[index]
    }
}

impl<const N: usize, T: Copy + std::fmt::Debug> IndexMut<usize> for ArrayList<N, T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        #[cfg(debug_assertions)]
        if index >= self.cursor {
            panic!("Out of bounds index!");
        }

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
