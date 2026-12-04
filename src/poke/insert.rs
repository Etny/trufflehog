use crate::{
    data::{ORDER_COUNT, Order, get_dist, get_order},
    plan::{MAX_STOPS, MAX_TRIPS, Route},
    poke::{MakeStrategy, PokeStrat, PokeStrategy, empty::EmptyPoke, shift::ShiftPoke},
    solution::Solution,
};

#[derive(Debug)]
pub struct InsertPoke {
    idx: usize,
    when: usize,
}

impl MakeStrategy for InsertPoke {
    fn make_strat(path: usize, day: usize, trip: usize, sol: &Solution) -> PokeStrat {
        let len = sol.paths[path][day].trips[trip].middle_len();
        if len >= MAX_STOPS - 4 {
            return ShiftPoke::make_strat(path, day, trip, sol);
        }
        let when = 1 + fastrand::usize(0..=len);
        let mut idx = fastrand::usize(1..ORDER_COUNT);

        let mut tries = 0;
        while tries < 100 && !sol.availability[idx].is_day_available(get_order(idx), day) {
            idx = fastrand::usize(1..ORDER_COUNT);
            tries += 1;
        }

        PokeStrat::from(Self { when, idx })
    }
}

impl PokeStrategy for InsertPoke {
    fn calc_costs(
        &self,
        delta_time: &mut i64,
        delta_time_hidden: &mut i64,
        delta_penalty: &mut i64,
        delta_load: &mut i64,
        path: usize,
        day: usize,
        trip: usize,
        sol: &Solution,
    ) {
        let trip = &sol.paths[path][day].trips[trip];
        let len = trip.middle_len();
        let stops = trip.stops;

        let before_order = get_order(stops[self.when - 1]);
        let new_order = get_order(self.idx);
        let after_order = get_order(stops[self.when]);

        *delta_time -= get_dist(before_order.location, after_order.location) as i64;
        *delta_time += get_dist(before_order.location, new_order.location) as i64;
        *delta_time += get_dist(new_order.location, after_order.location) as i64;
        *delta_time += new_order.time as i64;

        if len == 0 {
            *delta_time_hidden += Order::dump().time as i64;
        }

        if self.idx > 0 && sol.availability[self.idx].visit_count() < new_order.freq {
            *delta_penalty -= (new_order.penalty() as i64 / new_order.freq as i64);
        }
        // if sol.availability[self.idx].visit_count() == new_order.freq - 1 {
        //     *delta_penalty -= new_order.penalty() as i64;
        // }

        *delta_load += (new_order.volume * new_order.containers as u16) as i64;
        // println!("{}", *delta_time + *delta_penalty);
    }

    fn feasible(&self, _path: usize, day: usize, _trip: usize, sol: &Solution) -> bool {
        sol.availability[self.idx].is_day_available(get_order(self.idx), day)
    }

    fn apply(&self, path: usize, day: usize, trip: usize, sol: &mut Solution) {
        // println!("Applying isnert");
        let trip = &mut sol.paths[path][day].trips[trip];

        trip.insert(self.when, self.idx);
        sol.availability[self.idx].mark_day(get_order(self.idx), day);
    }
}
