use crate::{
    avail::OrderAvail,
    data::{get_dist, get_order},
    solution::TripIndex,
};

pub type Plan = [Route; 5];

pub fn empty_plan() -> Plan {
    std::array::from_fn(|_| Route::empty())
}

pub const MAX_STOPS: usize = 200;
pub const MAX_LOAD: i32 = 100_000;
pub const MAX_TIME: i32 = 3600 * 12;
pub const MAX_TRIPS: usize = 2;

pub struct Route {
    pub trips: [Trip; MAX_TRIPS],
    pub time_budget: i32,
}

impl Route {
    pub fn is_feasible(&self) -> bool {
        self.time_budget >= 0 && self.trips.iter().all(|t| t.load_budget >= 0)
    }
    pub fn write_route(&self, wagon_id: u8, day: usize, builder: &mut String) {
        let all_empty = self.trips.iter().all(|t| t.len() <= 2);
        let mut count = 1;
        for trip in &self.trips {
            trip.write_trip(wagon_id, day, count == 1 && all_empty, &mut count, builder);
        }
    }

    pub fn empty() -> Self {
        Self {
            trips: std::array::from_fn(|_| Default::default()),
            time_budget: MAX_TIME,
        }
    }

    pub fn run_costs(&self, travel_time: &mut u64) {
        for trip in self.trips.iter() {
            if trip.len() > 2 {
                trip.run_costs(travel_time);
            }
        }
    }
}

#[derive(Clone)]
pub struct Trip {
    pub stops: [usize; MAX_STOPS],
    // Points to the first EMPTY slot in the list
    cursor: usize,
    pub load_budget: i32,
}

impl Trip {
    pub fn len(&self) -> usize {
        self.cursor
    }

    pub fn middle_len(&self) -> usize {
        self.cursor - 2 // We ignore the first and last stop at the dump
    }

    pub fn push(&mut self, val: usize) {
        self.stops[self.cursor] = val;
        self.cursor += 1;

        #[cfg(debug_assertions)]
        if self.cursor >= MAX_STOPS {
            panic!("We exceeded max stops!!")
        }
    }

    // Okay so
    // The fact that we have to pass a copy of the index here is a MAJOR code smell.
    // We are fighting uphill against rusts ownership system, which almost always means
    // you are doing something wrong. However, there are 3 major upsides to this:
    //
    // - It will give us something to improve for the january deadline
    // - It will give us something to discuss for the january meeting
    // - It will let me stop working on this for now, and start my holiday
    //
    // So we'll keep it for now
    pub fn insert(&mut self, at: usize, val: usize, avail: &mut OrderAvail, bad_index: &TripIndex) {
        #[cfg(debug_assertions)]
        if at >= self.cursor {
            panic!(
                "Tried to insert {} at {} with length {}",
                val, at, self.cursor
            );
        }
        let mut cursor = self.cursor;

        while cursor > at {
            self.stops[cursor] = self.stops[cursor - 1];
            // God this sucks
            avail.shift_visit_time(self.stops[cursor], 1, bad_index);
            cursor -= 1;
        }

        self.stops[at] = val;
        self.cursor += 1;

        #[cfg(debug_assertions)]
        if self.cursor >= MAX_STOPS {
            panic!("We exceeded max stops!!")
        }
    }

    // See comment above about the index
    pub fn remove(&mut self, at: usize, avail: &mut OrderAvail, bad_index: &TripIndex) {
        #[cfg(debug_assertions)]
        if at >= self.cursor {
            panic!("Tried to remove at {} with length {}", at, self.cursor);
        }

        let mut cursor = at;

        while cursor < self.cursor - 1 {
            self.stops[cursor] = self.stops[cursor + 1];
            avail.shift_visit_time(self.stops[cursor], -1, bad_index);
            cursor += 1;
        }

        self.cursor -= 1;
    }

    pub fn run_costs(&self, travel_time: &mut u64) {
        let mut last_loc = 287;
        for idx in 1..self.cursor {
            let order_idx = self.stops[idx];
            let order = get_order(order_idx);
            let travel_cost = get_dist(last_loc, order.location);
            let total_cost = (travel_cost + order.time) as u64;
            *travel_time += total_cost;
            last_loc = order.location;
        }
    }

    pub fn write_trip(
        &self,
        wagon_id: u8,
        day: usize,
        overwrite_empty: bool,
        count: &mut usize,
        builder: &mut String,
    ) {
        if !overwrite_empty && self.len() <= 2 {
            return;
        }
        for idx in &self.stops[1..self.cursor] {
            builder.push_str(&format!(
                "{};{};{};{}\n",
                wagon_id,
                day + 1,
                count,
                get_order(*idx).id
            ));
            *count += 1;
        }
    }
}

impl Default for Trip {
    fn default() -> Self {
        Self {
            stops: [0; MAX_STOPS],
            cursor: 2,
            load_budget: MAX_LOAD,
        }
    }
}
