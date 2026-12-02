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

#[derive(Default)]
pub struct WagonPath {
    pub routes: [Vec<usize>; 5],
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

        println!("Travel time: {}", travel_time);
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

        println!("unserviced: {}", unserviced);
        println!("Penalty: {}", penalty);
        self.cost = travel_time + penalty;
    }
}

impl WagonPath {
    pub fn run_costs(&self, travel_time: &mut u64) {
        for day in 0..5 {
            let route = &self.routes[day];
            let mut last_loc = 287;
            for idx in route.iter().skip(1) {
                let order = get_order(*idx);
                let travel_cost = get_dist(last_loc, order.location);
                let total_cost = (travel_cost + order.time) as u64;
                *travel_time += total_cost;
                last_loc = order.location;
            }
        }
    }

    pub fn new_empty() -> Self {
        let mut routes: [Vec<usize>; 5] = Default::default();

        for route in &mut routes {
            route.push(0);
            route.push(0);
        }

        Self { routes }
    }

    pub fn random(availability: &mut [Availability; ORDER_COUNT]) -> Self {
        let mut routes: [Vec<usize>; 5] = Default::default();

        for day in 0..5 {
            routes[day].push(0);
            let mut budget = 41400;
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
                let total_cost = (travel_cost + order.time) as u32;
                let to_base_cost = get_dist(order.location, Order::dump().location) as u32;

                if budget < total_cost + to_base_cost {
                    break;
                }
                if room < (order.containers as u16 * order.volume) as u32 {
                    budget -= get_dist(last_loc, 0) as u32;
                    if budget > 30 * 60 {
                        routes[day].push(0);
                        room = 100_000;
                        budget -= 30 * 60;
                    } else {
                        break;
                    }
                } else {
                    budget -= total_cost;
                    room -= (order.containers as u16 * order.volume) as u32;
                    last_loc = order.location;
                    routes[day].push(idx);
                    availability[idx].mark_day(order, day);
                }
            }

            routes[day].push(0);
        }

        Self { routes }
    }

    pub fn write_route(&self, wagon_id: u8, builder: &mut String) {
        for day in 0..5 {
            for (i, node) in self.routes[day].iter().enumerate().skip(1) {
                builder.push_str(&format!(
                    "{};{};{};{}\n",
                    wagon_id,
                    day + 1,
                    i,
                    get_order(*node).id
                ));
            }
        }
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
