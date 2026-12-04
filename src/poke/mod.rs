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
    delta_penalty: i64,
    delta_load: i64,
}

trait MakeStrategy {
    fn make_strat(route: &Route, trip: usize) -> PokeStrat;
}

#[enum_dispatch]
trait PokeStrategy {
    fn calc_costs(
        &self,
        delta_time: &mut i64,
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

        let strat = T::make_strat(&sol.paths[path][day], trip);

        let mut delta_time = 0;
        let mut delta_penalty = 0;
        let mut delta_load = 0;

        strat.calc_costs(
            &mut delta_time,
            &mut delta_penalty,
            &mut delta_load,
            path,
            day,
            trip,
            sol,
        );

        Self {
            strat,
            path,
            day,
            trip,
            delta_time,
            delta_penalty,
            delta_load,
        }
    }

    pub fn generate(sol: &Solution) -> Self {
        match fastrand::f32() {
            ..=0.3 => Self::from_strat::<InsertPoke>(sol),
            ..=0.85 => Self::from_strat::<ShiftPoke>(sol),
            _ => Self::from_strat::<RemovePoke>(sol),
        }
    }

    pub fn feasible(&self, sol: &Solution) -> bool {
        let time_budget = sol.paths[self.path][self.day].time_budget;
        let load_budget = sol.paths[self.path][self.day].trips[self.trip].load_budget;

        load_budget as i64 > self.delta_load
            && time_budget as i64 > self.delta_time
            && self.strat.feasible(self.path, self.day, self.trip, sol)
    }

    pub fn delta_cost(&self) -> i64 {
        self.delta_time + self.delta_penalty
    }

    pub fn apply(self, sol: &mut Solution) {
        sol.cost = ((sol.cost as i64) + self.delta_cost()) as u64;
        let route = &mut sol.paths[self.path][self.day];
        route.time_budget -= self.delta_time as i32;
        route.trips[self.trip].load_budget -= self.delta_load as i32;

        self.strat.apply(self.path, self.day, self.trip, sol);
    }
}
