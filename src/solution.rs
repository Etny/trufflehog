use std::{
    arch::x86_64::_mm512_maskz_range_round_ps,
    default,
    ops::{Index, IndexMut},
};

use crate::{
    avail::OrderAvail,
    data::{ORDER_COUNT, Order, get_dist, get_order},
    plan::{Availability, Plan, Trip, empty_plan},
    poke::Poke,
};

pub struct Solution {
    pub paths: [Plan; 2],
    pub cost: u64,
    // pub availability: [Availability; ORDER_COUNT],
    pub availability: OrderAvail,
}

impl Solution {
    pub fn new_empty() -> Self {
        let availability = OrderAvail::new();
        Self {
            paths: [empty_plan(), empty_plan()],
            cost: 0,
            availability,
        }
    }

    pub fn random() -> Self {
        let mut empty = Self::new_empty();

        let mut rng = fastrand::Rng::default();
        for _ in 0..1000 {
            let poke = Poke::insert_poke(&empty, &mut rng);
            if poke.feasible(&empty) {
                poke.apply(&mut empty);
            }
        }

        empty
    }

    pub fn calculate_score(&mut self) {
        let mut travel_time = 0;
        for path in 0..=1 {
            for day in 0..5 {
                self.paths[path][day].run_costs(&mut travel_time);
            }
        }

        // println!("Travel time: {}", travel_time);
        let mut penalty: u64 = 0;

        let mut unserviced = 0;
        for idx in 1..ORDER_COUNT {
            let order = get_order(idx);
            let serviced = self.availability.is_visited(idx);
            if !serviced {
                unserviced += 1;
                penalty += order.penalty() as u64;
            }
        }

        // println!("unserviced: {}", unserviced);
        // println!("Penalty: {}", penalty);
        self.cost = travel_time + penalty;
    }
}

impl From<&Solution> for String {
    fn from(value: &Solution) -> Self {
        let mut builder = String::new();
        for path in 0..=1 {
            for day in 0..5 {
                value.paths[path][day].write_route((path + 1) as u8, day, &mut builder);
            }
        }
        builder
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TripIndex {
    pub path: usize,
    pub day: usize,
    pub trip: usize,
}

impl Index<&TripIndex> for Solution {
    type Output = Trip;

    fn index(&self, index: &TripIndex) -> &Self::Output {
        &self.paths[index.path][index.day].trips[index.trip]
    }
}

impl IndexMut<&TripIndex> for Solution {
    fn index_mut(&mut self, index: &TripIndex) -> &mut Self::Output {
        &mut self.paths[index.path][index.day].trips[index.trip]
    }
}
