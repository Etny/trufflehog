use std::{arch::x86_64::_mm512_maskz_range_round_ps, default};

use crate::{
    data::{ORDER_COUNT, Order, get_dist, get_order},
    plan::{Availability, Plan, empty_plan, random_plan},
};

pub struct Solution {
    pub paths: [Plan; 2],
    pub cost: u64,
    pub availability: [Availability; ORDER_COUNT],
}

impl Solution {
    pub fn new_empty() -> Self {
        let availability = Availability::make_availabilities();
        Self {
            paths: [empty_plan(), empty_plan()],
            cost: 0,
            availability,
        }
    }

    pub fn random() -> Self {
        let mut availability = Availability::make_availabilities();
        Self {
            paths: [
                random_plan(&mut availability),
                random_plan(&mut availability),
            ],
            cost: 0,
            availability,
        }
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
            let serviced = self.availability[idx].visit_count() >= order.freq;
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
