use std::io::Empty;

use crate::{
    data::{ORDER_COUNT, Order, get_dist, get_order},
    plan::Route,
    poke::{MakeStrategy, PokeStrat, PokeStrategy, empty::EmptyPoke},
    solution::Solution,
};

#[derive(Debug)]
pub struct ShiftPoke {
    from: usize,
    to: usize,
}

impl MakeStrategy for ShiftPoke {
    fn make_strat(path: usize, day: usize, trip: usize, sol: &Solution) -> PokeStrat {
        let len = sol.paths[path][day].trips[trip].middle_len();
        if len <= 4 {
            return PokeStrat::from(EmptyPoke);
        }

        let from = 1 + fastrand::usize(0..len);
        let mut to = 1 + fastrand::usize(0..len - 2);

        if to >= from {
            to += 2
        }

        PokeStrat::from(Self { from, to })
    }
}

impl PokeStrategy for ShiftPoke {
    fn calc_costs(
        &self,
        delta_time: &mut i64,
        _delta_time_hidden: &mut i64,
        _delta_penalty: &mut i64,
        _delta_load: &mut i64,
        path: usize,
        day: usize,
        trip: usize,
        sol: &Solution,
    ) {
        let trip = &sol.paths[path][day].trips[trip];
        let len = trip.middle_len();
        let stops = trip.stops;

        let before_order_from = get_order(stops[self.from - 1]);
        let shift_order = get_order(stops[self.from]);
        let after_order_from = get_order(stops[self.from + 1]);

        let before_order_to = get_order(stops[self.to - 1]);
        let after_order_to = get_order(stops[self.to]);

        *delta_time -= get_dist(before_order_from.location, shift_order.location) as i64;
        *delta_time -= get_dist(shift_order.location, after_order_from.location) as i64;
        *delta_time -= get_dist(before_order_to.location, after_order_to.location) as i64;

        *delta_time += get_dist(before_order_from.location, after_order_from.location) as i64;
        *delta_time += get_dist(before_order_to.location, shift_order.location) as i64;
        *delta_time += get_dist(shift_order.location, after_order_to.location) as i64;
    }

    fn apply(&self, path: usize, day: usize, trip: usize, sol: &mut Solution) {
        let trip = &mut sol.paths[path][day].trips[trip];

        let val = trip.stops[self.from];
        trip.remove(self.from);
        if self.from < self.to {
            trip.insert(self.to - 1, val);
        } else {
            trip.insert(self.to, val);
        }
    }
}
