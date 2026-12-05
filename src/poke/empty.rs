use crate::{
    poke::{MakeStrategy, PokeStrategy},
    solution::Solution,
};

#[derive(Debug)]
pub struct EmptyPoke;

impl MakeStrategy for EmptyPoke {
    fn make_strat(
        _sol: &crate::solution::Solution,
        _rng: &mut fastrand::Rng,
        _costs: &mut super::PokeCosts,
    ) -> super::PokeStrat {
        super::PokeStrat::from(Self)
    }
}

impl PokeStrategy for EmptyPoke {
    fn apply(&self, _sol: &mut Solution) {}
    fn feasible(&self, _sol: &crate::solution::Solution) -> bool {
        false
    }
}
