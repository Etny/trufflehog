use std::path;

use crate::{
    data::{Order, get_dist, get_order},
    plan::{MAX_STOPS, MAX_TRIPS},
    poke::{MakeStrategy, PokeStrategy, empty::EmptyPoke},
    solution::{Solution, TripIndex},
};

#[derive(Debug)]
pub struct ReinsertPoke {
    idx: usize,
    visit: (TripIndex, usize),
    to: (TripIndex, usize),
    source_dt: i32,
    dest_dt: i32,
}

impl MakeStrategy for ReinsertPoke {
    fn make_strat(
        sol: &crate::solution::Solution,
        rng: &mut fastrand::Rng,
        costs: &mut super::PokeCosts,
    ) -> super::PokeStrat {
        let idx_opt = sol.availability.random_visited(rng);
        if idx_opt.is_none() {
            return EmptyPoke::make_strat(sol, rng, costs);
        }
        let idx = idx_opt.unwrap();
        let order = get_order(idx);

        let chosen_visit = rng.usize(0..order.freq as usize);

        let visits = sol.availability.get_visits(idx);
        let visit = visits[chosen_visit];

        let mut source_dt: i32 = 0;
        let source_trip = &sol[&visit.0];
        let before = get_order(source_trip.stops[visit.1 - 1]);
        let after = get_order(source_trip.stops[visit.1 + 1]);

        source_dt -= get_dist(before.location, order.location) as i32;
        source_dt -= get_dist(order.location, after.location) as i32;
        source_dt += get_dist(before.location, after.location) as i32;
        source_dt -= order.time as i32;

        if source_trip.middle_len() == 1 {
            source_dt -= Order::dump().time as i32;
        }

        let load_cost = (order.volume * order.containers as u16) as i32;
        let mut index = 999;
        let mut min_score = i32::MAX;
        let mut path_index = 0;
        let mut trip_index = 400;
        for path in 0..=1 {
            let day = visit.0.day;
            let route = &sol.paths[path][day];
            if path != visit.0.path && route.time_budget < order.time as i32 {
                continue;
            }

            for trip_idx in 0..MAX_TRIPS {
                let trip = &route.trips[trip_idx];
                if trip.len() >= MAX_STOPS || trip.load_budget < load_cost {
                    continue;
                }
                let mut before = get_order(trip.stops[0]);

                for i in 1..trip.len() {
                    if path == visit.0.path
                        && trip_idx == visit.0.trip
                        && (i == visit.1 || i == visit.1 + 1)
                    {
                        before = get_order(trip.stops[i]);
                        continue;
                    }
                    let mut delta: i32 = 0;

                    let after = get_order(trip.stops[i]);
                    delta -= get_dist(before.location, after.location) as i32;
                    delta += get_dist(before.location, order.location) as i32;
                    delta += get_dist(order.location, after.location) as i32;
                    delta += order.time as i32;

                    if trip.len() <= 2 {
                        delta += Order::dump().time as i32;
                    }

                    if delta < min_score {
                        min_score = delta;
                        path_index = path;
                        trip_index = trip_idx;
                        index = i;
                    }

                    before = after;
                }
            }
            if min_score < i32::MAX && min_score > route.time_budget {
                min_score = i32::MAX;
            }
        }

        if min_score == i32::MAX {
            return EmptyPoke::make_strat(sol, rng, costs);
        } else {
            costs.delta_time += source_dt as i64;
            costs.delta_time += min_score as i64;
            costs.delta_load += load_cost as i64;
        }

        if path_index == visit.0.path && trip_index == visit.0.trip {
            if index > visit.1 {
                index -= 1;
            }
        }

        super::PokeStrat::from(Self {
            idx,
            visit,
            source_dt,
            dest_dt: min_score,
            to: (
                TripIndex {
                    path: path_index,
                    day: visit.0.day,
                    trip: trip_index,
                },
                index,
            ),
        })
    }
}

impl PokeStrategy for ReinsertPoke {
    fn apply(&self, sol: &mut Solution) {
        let order = get_order(self.idx);
        let load_cost = (order.volume * order.containers as u16) as i32;

        sol.paths[self.visit.0.path][self.visit.0.day].time_budget -= self.source_dt;
        sol.paths[self.visit.0.path][self.visit.0.day].trips[self.visit.0.trip].load_budget +=
            load_cost;

        sol.paths[self.to.0.path][self.to.0.day].time_budget -= self.dest_dt;
        sol.paths[self.to.0.path][self.to.0.day].trips[self.to.0.trip].load_budget -= load_cost;

        sol.paths[self.visit.0.path][self.visit.0.day].trips[self.visit.0.trip].remove(
            self.visit.1,
            &mut sol.availability,
            &self.visit.0,
        );

        sol.paths[self.to.0.path][self.to.0.day].trips[self.to.0.trip].insert(
            self.to.1,
            self.idx,
            &mut sol.availability,
            &self.to.0,
        );

        sol.availability.update_visit(self.idx, self.visit, self.to);
    }
}
