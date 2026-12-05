use std::default;

use crate::{
    data::{Order, get_dist, get_order},
    plan::{MAX_STOPS, MAX_TRIPS, Trip},
    poke::{MakeStrategy, PokeCosts, PokeStrategy, empty::EmptyPoke},
    solution::{Solution, TripIndex},
};

#[derive(Debug)]
pub struct InsertPoke {
    idx: usize,
    spots: [(TripIndex, usize); 4],
    dts: [i32; 4],
}

impl MakeStrategy for InsertPoke {
    fn make_strat(
        sol: &Solution,
        rng: &mut fastrand::Rng,
        costs: &mut PokeCosts,
    ) -> super::PokeStrat {
        let idx_opt = sol.availability.random_unvisited(rng);
        if idx_opt.is_none() {
            return EmptyPoke::make_strat(sol, rng, costs);
        }
        let idx = idx_opt.unwrap();
        let order = get_order(idx);
        let pattern = make_day_pattern(order, rng);

        costs.delta_penalty -= order.penalty() as i64;

        let mut spots = [Default::default(); 4];
        let mut dts = [Default::default(); 4];

        for (i, day) in pattern.iter().enumerate() {
            if let Some((insert_spot, delta_t, idx)) =
                find_insert_spot(sol, order, *day, rng, costs)
            {
                spots[i] = (insert_spot, idx);
                dts[i] = delta_t;
            } else {
                *costs = Default::default();
                return EmptyPoke::make_strat(sol, rng, costs);
            }
        }

        super::PokeStrat::from(Self { spots, dts, idx })
    }
}

fn find_insert_spot(
    sol: &Solution,
    order: &Order,
    day: usize,
    rng: &mut fastrand::Rng,
    costs: &mut PokeCosts,
) -> Option<(TripIndex, i32, usize)> {
    let load_cost = order.volume as i32 * order.containers as i32;
    let service_time = order.time as i32;

    let mut min_score = i32::MAX;
    let mut path_index = 10;
    let mut trip_index = 5;
    let mut index = 300;
    for path in 0..=1 {
        let route = &sol.paths[path][day];
        if route.time_budget < service_time {
            continue;
        }
        for trip_idx in 0..MAX_TRIPS {
            let trip = &route.trips[trip_idx];

            if trip.len() >= MAX_STOPS || trip.load_budget < load_cost {
                continue;
            }

            let mut before = get_order(trip.stops[0]);

            for i in 1..trip.len() {
                let mut delta: i32 = 0;

                let after = get_order(trip.stops[i]);
                delta -= get_dist(before.location, after.location) as i32;
                delta += get_dist(before.location, order.location) as i32;
                delta += get_dist(order.location, after.location) as i32;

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

        // If this route cannot support this visit, we should not even consider it
        if min_score < i32::MAX && min_score + service_time > route.time_budget {
            min_score = i32::MAX;
        }
    }

    // We now have the best possible insert point for this order

    // Unless we don't...
    if min_score == i32::MAX {
        None
    } else {
        costs.delta_time += (service_time + min_score) as i64;
        costs.delta_load += load_cost as i64;
        Some((
            TripIndex {
                path: path_index,
                day,
                trip: trip_index,
            },
            (service_time + min_score) as i32,
            index,
        ))
    }
}

fn make_day_pattern(order: &Order, rng: &mut fastrand::Rng) -> &'static [usize] {
    match order.freq {
        3 => &[0, 2, 4],
        2 => match rng.usize(0..2) {
            0 => &[0, 3],
            _ => &[1, 4],
        },
        4 => match rng.usize(0..5) {
            0 => &[1, 2, 3, 4],
            1 => &[0, 2, 3, 4],
            2 => &[0, 1, 3, 4],
            3 => &[0, 1, 2, 4],
            _ => &[0, 1, 2, 3],
        },
        1 => match rng.usize(0..5) {
            0 => &[0],
            1 => &[1],
            2 => &[2],
            3 => &[3],
            _ => &[4],
        },
        _ => panic!("huh?? tried to do this with order {}", order.is_dump()),
    }
}

impl PokeStrategy for InsertPoke {
    fn apply(&self, sol: &mut Solution) {
        let order = get_order(self.idx);
        for i in 0..order.freq as usize {
            let (trip, spot) = self.spots[i];
            sol.paths[trip.path][trip.day].trips[trip.trip].insert(
                spot,
                self.idx,
                &mut sol.availability,
                &trip,
            );
            sol[&trip].load_budget -= order.volume as i32 * order.containers as i32;
            sol.paths[trip.path][trip.day].time_budget -= self.dts[i]
        }
        sol.availability.mark_visited(self.idx, &self.spots);
    }
}
