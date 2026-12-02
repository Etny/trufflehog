use std::default;

use crate::data::{self, ORDER_COUNT, Order, get_dist, get_order};

#[derive(Clone, Copy)]
pub struct Availability {
    available: u8,
    visits: u8,
}

impl Availability {
    pub fn is_day_available(&self, order: &Order, day: usize) -> bool {
        order.is_dump() || (self.available & (1 << day) != 0 && self.visit_count() < order.freq)
    }

    pub fn mark_day(&mut self, order: &Order, day: usize) {
        #[cfg(debug_assertions)]
        if !self.is_day_available(order, day) {
            panic!(
                "Tried to mark day {} for order {:?}, with availability {}",
                day, order, self.available
            );
        }

        self.available &= !(1 << day);
        self.visits |= 1 << day;

        #[cfg(debug_assertions)]
        if self.visit_count() > order.freq {
            panic!(
                "We visitited order {} {} times rather than {}!",
                order.id,
                self.visit_count(),
                order.freq
            );
        }

        if order.freq == 2 {
            let counterpart = match day {
                0 => 3,
                1 => 4,
                2 => panic!("We should not be marking wednesday for 2-day orders"),
                3 => 0,
                4 => 1,
                _ => panic!("Invalid day"),
            };

            self.available &= 1 << counterpart
        }
    }

    pub fn unmark_day(&mut self, order: &Order, day: u8) {
        self.available |= 1 << day;
        self.visits &= !(1 << day);

        if order.freq == 2 && self.visit_count() == 0 {
            self.available = Self::frequency_mask(order.freq);
        }
    }

    pub fn visit_count(&self) -> u8 {
        self.visits.count_ones() as u8
    }

    pub fn init(order: &Order) -> Self {
        Self {
            available: Self::frequency_mask(order.freq),
            visits: 0,
        }
    }

    pub fn make_availabilities() -> [Self; ORDER_COUNT] {
        let mut avail = [Default::default(); ORDER_COUNT];
        for idx in 0..ORDER_COUNT {
            avail[idx] = Self::init(get_order(idx))
        }
        avail
    }

    fn frequency_mask(freq: u8) -> u8 {
        match freq {
            2 => 0b00011011,
            3 => 0b00010101,
            _ => 0b00011111,
        }
    }
}

impl Default for Availability {
    fn default() -> Self {
        Self {
            available: 0b00011111,
            visits: 0,
        }
    }
}

pub type Plan = [Route; 5];

pub fn empty_plan() -> Plan {
    std::array::from_fn(|_| {
        let mut route: Route = Default::default();
        route.push(0);
        route.push(0);
        route
    })
}

pub fn random_plan(availability: &mut [Availability; ORDER_COUNT]) -> Plan {
    std::array::from_fn(|day| Route::random(availability, day))
}

const MAX_STOPS: usize = 200;

#[derive(Clone)]
pub struct Route {
    stops: [usize; MAX_STOPS],
    loads: [usize; MAX_STOPS],
    // Points to the first EMPTY slot in the list
    stops_cursor: usize,
    pub time_budget: i32,
}

impl Route {
    pub fn len(&self) -> usize {
        self.stops_cursor
    }

    pub fn middle_len(&self) -> usize {
        self.stops_cursor - 2 // We ignore the first and last stop at the dump
    }

    pub fn push(&mut self, val: usize) {
        self.stops[self.stops_cursor] = val;
        self.stops_cursor += 1;

        #[cfg(debug_assertions)]
        if self.stops_cursor >= MAX_STOPS {
            panic!("We exceeded max stops!!")
        }
    }

    pub fn insert(&mut self, at: usize, val: usize) {
        #[cfg(debug_assertions)]
        if at >= self.stops_cursor {
            panic!(
                "Tried to insert {} at {} with length {}",
                val, at, self.stops_cursor
            );
        }
        let mut cursor = self.stops_cursor;

        while cursor > at {
            self.stops[cursor] = self.stops[cursor - 1];
            cursor -= 1;
        }

        self.stops[at] = val;
        self.stops_cursor += 1;

        #[cfg(debug_assertions)]
        if self.stops_cursor >= MAX_STOPS {
            panic!("We exceeded max stops!!")
        }
    }

    pub fn remove(&mut self, at: usize) {
        #[cfg(debug_assertions)]
        if at >= self.stops_cursor {
            panic!(
                "Tried to remove at {} with length {}",
                at, self.stops_cursor
            );
        }

        let mut cursor = at;

        while at < self.stops_cursor - 1 {
            self.stops[cursor] = self.stops[cursor + 1];
            cursor += 1;
        }

        self.stops_cursor -= 1;
    }

    pub fn random(availability: &mut [Availability; ORDER_COUNT], day: usize) -> Self {
        let mut route: Vec<usize> = vec![];

        let mut budget: i32 = 41400;
        route.push(0);
        let mut room: u32 = 100_000;
        let mut last_loc = 287;

        loop {
            let mut idx = fastrand::usize(0..ORDER_COUNT);
            let mut order = get_order(idx);
            while !availability[idx].is_day_available(order, day) {
                idx = fastrand::usize(0..ORDER_COUNT);
                order = get_order(idx);
            }
            let travel_cost = get_dist(last_loc, order.location);
            let total_cost = (travel_cost + order.time) as i32;
            let to_base_cost = get_dist(order.location, Order::dump().location) as i32;

            if budget < total_cost + to_base_cost {
                break;
            }
            if room < (order.containers as u16 * order.volume) as u32 {
                budget -= get_dist(last_loc, 0) as i32;
                if budget > 30 * 60 {
                    route.push(0);
                    room = 100_000;
                    budget -= 30 * 60;
                } else {
                    break;
                }
            } else {
                budget -= total_cost;
                room -= (order.containers as u16 * order.volume) as u32;
                last_loc = order.location;
                route.push(idx);
                availability[idx].mark_day(order, day);
            }
        }

        if *route.last().unwrap() != 0 {
            route.push(0);
        } else {
            budget += 30 * 60;
        }

        let mut stops = [0; MAX_STOPS];
        stops[0..route.len()].clone_from_slice(&route);

        Self {
            stops,
            stops_cursor: route.len(),
            time_budget: budget,
            loads: [0; MAX_STOPS],
        }
    }

    pub fn run_costs(&self, travel_time: &mut u64) {
        let mut last_loc = 287;
        for idx in 1..self.stops_cursor {
            let order_idx = self.stops[idx];
            let order = get_order(order_idx);
            let travel_cost = get_dist(last_loc, order.location);
            let total_cost = (travel_cost + order.time) as u64;
            *travel_time += total_cost;
            last_loc = order.location;
        }
    }

    pub fn write_route(&self, wagon_id: u8, day: usize, builder: &mut String) {
        for i in 1..self.stops_cursor {
            builder.push_str(&format!(
                "{};{};{};{}\n",
                wagon_id,
                day + 1,
                i,
                get_order(self.stops[i]).id
            ));
        }
    }
}

impl Default for Route {
    fn default() -> Self {
        Self {
            stops: [0; MAX_STOPS],
            loads: [0; MAX_STOPS],
            stops_cursor: 0,
            time_budget: 3600 * 12 - (30 * 60),
        }
    }
}
