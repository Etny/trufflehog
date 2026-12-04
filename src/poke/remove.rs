use crate::{
    data::{Order, get_dist, get_order},
    plan::Route,
    poke::{MakeStrategy, PokeStrat, PokeStrategy, empty::EmptyPoke},
    solution::Solution,
};

#[derive(Debug)]
pub struct RemovePoke {
    when: usize,
}

impl MakeStrategy for RemovePoke {
    fn make_strat(path: usize, day: usize, trip: usize, sol: &Solution) -> PokeStrat {
        let len = sol.paths[path][day].trips[trip].middle_len();

        if len == 0 {
            return PokeStrat::from(EmptyPoke);
        }

        let when = 1 + fastrand::usize(0..len);

        PokeStrat::from(Self { when })
    }
}

impl PokeStrategy for RemovePoke {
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
        let remove_idx = stops[self.when];

        let before_order = get_order(stops[self.when - 1]);
        let remove_order = get_order(remove_idx);
        let after_order = get_order(stops[self.when + 1]);

        *delta_time -= get_dist(before_order.location, remove_order.location) as i64;
        *delta_time -= get_dist(remove_order.location, after_order.location) as i64;
        *delta_time -= remove_order.time as i64;
        *delta_time += get_dist(before_order.location, after_order.location) as i64;

        if len == 1 {
            *delta_time_hidden -= Order::dump().time as i64;
        }

        *delta_load -= (remove_order.volume * remove_order.containers as u16) as i64;

        if sol.availability[remove_idx].visit_count() <= remove_order.freq {
            *delta_penalty += (remove_order.penalty() as i64 / remove_order.freq as i64);
        }
        // if sol.availability[remove_idx].visit_count() == remove_order.freq {
        //     *delta_penalty += remove_order.penalty() as i64;
        // }
    }

    fn apply(&self, path: usize, day: usize, trip: usize, sol: &mut Solution) {
        let idx = sol.paths[path][day].trips[trip].stops[self.when];
        sol.paths[path][day].trips[trip].remove(self.when);
        sol.availability[idx].unmark_day(get_order(idx), day);
    }
}
