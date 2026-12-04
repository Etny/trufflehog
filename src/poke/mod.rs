mod empty;
mod insert;
mod remove;
mod shift;
mod tests;

use crate::{
    Solution,
    plan::{MAX_TRIPS, Route},
    poke::{empty::EmptyPoke, insert::InsertPoke, remove::RemovePoke, shift::ShiftPoke},
};
use enum_dispatch::enum_dispatch;

#[derive(Debug)]
pub struct Poke {
    strat: PokeStrat,
    path: usize,
    day: usize,
    trip: usize,
    delta_time: i64,
    delta_time_hidden: i64,
    delta_penalty: i64,
    delta_load: i64,
    total_cost: i64,
}

trait MakeStrategy {
    fn make_strat(path: usize, day: usize, trip: usize, sol: &Solution) -> PokeStrat;
}

#[enum_dispatch]
trait PokeStrategy {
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
    );

    fn feasible(&self, path: usize, day: usize, trip: usize, sol: &Solution) -> bool {
        true
    }

    fn apply(&self, path: usize, day: usize, trip: usize, sol: &mut Solution);
}

#[enum_dispatch(PokeStrategy)]
#[derive(Debug)]
enum PokeStrat {
    InsertPoke,
    RemovePoke,
    ShiftPoke,
    EmptyPoke,
}

impl Poke {
    fn from_strat<T: MakeStrategy>(sol: &Solution) -> Self {
        let path = fastrand::usize(0..=1);
        let day = fastrand::usize(0..5);
        let trip = fastrand::usize(0..MAX_TRIPS);

        let strat = T::make_strat(path, day, trip, sol);

        let mut delta_time = 0;
        let mut delta_time_hidden = 0;
        let mut delta_penalty = 0;
        let mut delta_load = 0;

        strat.calc_costs(
            &mut delta_time,
            &mut delta_time_hidden,
            &mut delta_penalty,
            &mut delta_load,
            path,
            day,
            trip,
            sol,
        );

        let mut total_cost = delta_time + delta_penalty;

        // if (delta_time + delta_time_hidden) > 0 {
        //     let time_diff =
        //         sol.paths[path][day].time_budget as i64 - (delta_time + delta_time_hidden);
        //     total_cost -= time_diff.min(0) / 10;
        // }
        //
        // if delta_load > 0 {
        //     let load_diff = sol.paths[path][day].trips[trip].load_budget as i64 - delta_load;
        //     total_cost -= load_diff.min(0) / 10;
        // }

        Self {
            strat,
            path,
            day,
            trip,
            delta_time,
            delta_time_hidden,
            delta_penalty,
            delta_load,
            total_cost,
        }
    }

    pub fn remove_poke(sol: &Solution) -> Self {
        Self::from_strat::<RemovePoke>(sol)
    }

    pub fn generate(sol: &Solution) -> Self {
        // Self::from_strat::<InsertPoke>(sol)
        match fastrand::u8(0..4) {
            0 => Self::from_strat::<InsertPoke>(sol),
            1 => Self::from_strat::<RemovePoke>(sol),
            _ => Self::from_strat::<ShiftPoke>(sol),
        }
    }

    pub fn feasible(&self, sol: &Solution) -> bool {
        // let load_budget = sol.paths[self.path][self.day].trips[self.trip].load_budget;
        // load_budget as i64 > self.delta_load &&
        self.strat.feasible(self.path, self.day, self.trip, sol)
    }

    pub fn feasible_strict(&self, sol: &Solution) -> bool {
        let time_budget = sol.paths[self.path][self.day].time_budget;
        let load_budget = sol.paths[self.path][self.day].trips[self.trip].load_budget;

        load_budget as i64 > self.delta_load
            && time_budget as i64 > self.delta_time + self.delta_time_hidden
            && self.strat.feasible(self.path, self.day, self.trip, sol)
    }

    pub fn delta_cost(&self) -> i64 {
        self.total_cost
    }

    pub fn apply(self, sol: &mut Solution) {
        sol.cost =
            ((sol.cost as i64) + self.delta_time + self.delta_penalty + self.delta_time_hidden)
                as u64;
        let route = &mut sol.paths[self.path][self.day];
        route.time_budget -= (self.delta_time + self.delta_time_hidden) as i32;
        route.trips[self.trip].load_budget -= self.delta_load as i32;

        self.strat.apply(self.path, self.day, self.trip, sol);
    }
}
