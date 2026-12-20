use crate::{
    arraylist::ArrayList,
    data::{ORDER_COUNT, get_order},
    solution::TripIndex,
};

pub struct OrderAvail {
    visited: Box<ArrayList<ORDER_COUNT, usize>>,
    visit_times: Box<[[(TripIndex, usize); 4]; ORDER_COUNT]>,
    unvisited: Box<ArrayList<ORDER_COUNT, usize>>,
    is_visited: [bool; ORDER_COUNT],
    indices: [usize; ORDER_COUNT],
}

impl OrderAvail {
    pub fn new() -> Self {
        let mut unvisited: ArrayList<ORDER_COUNT, usize> = Default::default();
        for i in 0..ORDER_COUNT {
            unvisited.push(i);
        }
        let indices = std::array::from_fn(|i| i);
        // let unvisited = Vec::from(indices);
        let visit_times = [[Default::default(); 4]; ORDER_COUNT];
        Self {
            visited: Box::new(ArrayList::default()),
            visit_times: Box::new(visit_times),
            unvisited: Box::new(unvisited),
            is_visited: [false; ORDER_COUNT],
            indices,
        }
    }

    pub fn random_visited(&self, rng: &mut fastrand::Rng) -> Option<usize> {
        let idx = rng.usize(0..self.visited.len());
        Some(self.visited[idx])
    }

    pub fn random_unvisited(&self, rng: &mut fastrand::Rng) -> Option<usize> {
        if self.unvisited.len() <= 1 {
            return None;
        }
        let idx = rng.usize(1..self.unvisited.len());
        Some(self.unvisited[idx])
    }

    pub fn mark_visited(&mut self, order: usize, when: &[(TripIndex, usize); 4]) {
        #[cfg(debug_assertions)]
        {
            if self.is_visited[order] {
                panic!("We are already visiting order {}!", order)
            }
        }

        self.is_visited[order] = true;

        let last = self.unvisited.pop();
        if last != order {
            self.unvisited[self.indices[order]] = last;
            self.indices[last] = self.indices[order];
        }

        self.visited.push(order);
        self.indices[order] = self.visited.len() - 1;

        self.visit_times[order] = *when;
    }

    pub fn shift_visit_time(&mut self, order: usize, delta: isize, when: &TripIndex) {
        for i in 0..get_order(order).freq {
            if self.visit_times[order][i as usize].0 == *when {
                let idx = self.visit_times[order][i as usize].1;
                self.visit_times[order][i as usize].1 = (idx as isize + delta) as usize;
            }
        }
    }

    // Okay so this ALSO sucks really, really bad. It is a clear sign that
    // the way we are storing our trip information is defective. However,
    // I am so tired, and our program works just fine. We are losing some
    // performance, but who cares. This does NEED to be fixed for january
    // though, or I won't be able to live with myself.
    pub fn update_visit(&mut self, order: usize, old: (TripIndex, usize), new: (TripIndex, usize)) {
        for i in 0..4 {
            if self.visit_times[order][i] == old {
                self.visit_times[order][i] = new
            }
        }
    }

    pub fn mark_unvisited(&mut self, order: usize) {
        #[cfg(debug_assertions)]
        {
            if !self.is_visited[order] {
                panic!("We are already not visiting order {}!", order)
            }
        }

        self.is_visited[order] = false;

        let last = self.visited.pop();
        if last != order {
            self.visited[self.indices[order]] = last;
            self.indices[last] = self.indices[order];
        }

        self.unvisited.push(order);
        self.indices[order] = self.unvisited.len() - 1;
    }

    pub fn get_visits(&self, order: usize) -> [(TripIndex, usize); 4] {
        #[cfg(debug_assertions)]
        if !self.is_visited(order) {
            panic!(
                "Order {} is not visited, we shoulnd't be reading the trips!",
                order
            );
        }

        self.visit_times[order]
    }

    pub fn is_visited(&self, order: usize) -> bool {
        self.is_visited[order]
    }
}
