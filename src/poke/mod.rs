use enum_dispatch::enum_dispatch;

use crate::{
    poke::{empty::EmptyPoke, insert::InsertPoke, reinsert::ReinsertPoke, remove::RemovePoke},
    solution::Solution,
};

mod empty;
mod insert;
mod reinsert;
mod remove;
mod tests;

#[derive(Debug)]
pub struct Poke {
    strat: PokeStrat,
    costs: PokeCosts,
}

#[derive(Debug, Default)]
struct PokeCosts {
    pub delta_time: i64,
    pub delta_penalty: i64,
    pub delta_load: i64,
}

trait MakeStrategy {
    fn make_strat(sol: &Solution, rng: &mut fastrand::Rng, costs: &mut PokeCosts) -> PokeStrat;
}

#[enum_dispatch]
trait PokeStrategy {
    fn feasible(&self, sol: &Solution) -> bool {
        true
    }

    fn apply(&self, sol: &mut Solution);
}

#[enum_dispatch(PokeStrategy)]
#[derive(Debug)]
enum PokeStrat {
    Insert(InsertPoke),
    Remove(RemovePoke),
    Reinsert(ReinsertPoke),
    Empty(EmptyPoke),
}

impl Poke {
    fn from_strat<T: MakeStrategy>(sol: &Solution, rng: &mut fastrand::Rng) -> Self {
        let mut costs = Default::default();
        let strat = T::make_strat(sol, rng, &mut costs);

        Self { strat, costs }
    }

    pub fn generate(sol: &Solution, rng: &mut fastrand::Rng) -> Self {
        // Self::from_strat::<InsertPoke>(sol)
        match rng.u8(0..4) {
            0 => Self::from_strat::<InsertPoke>(sol, rng),
            1 => Self::from_strat::<RemovePoke>(sol, rng),
            _ => Self::from_strat::<ReinsertPoke>(sol, rng),
        }
    }

    pub fn delta_cost(&self) -> i64 {
        self.costs.delta_time + self.costs.delta_penalty
    }

    pub fn insert_poke(sol: &Solution, rng: &mut fastrand::Rng) -> Self {
        Self::from_strat::<InsertPoke>(sol, rng)
    }

    pub fn feasible(&self, sol: &Solution) -> bool {
        self.strat.feasible(sol)
    }

    pub fn apply(self, sol: &mut Solution) {
        sol.cost = ((sol.cost as i64) + self.costs.delta_time + self.costs.delta_penalty) as u64;
        self.strat.apply(sol);
    }
}
