use crate::{poke::PokeStrategy, solution::Solution};

#[derive(Debug)]
pub struct EmptyPoke;

impl PokeStrategy for EmptyPoke {
    fn calc_costs(
        &self,
        _delta_time: &mut i64,
        _delta_time_hidden: &mut i64,
        _delta_penalty: &mut i64,
        _delta_load: &mut i64,
        _path: usize,
        _day: usize,
        _trip: usize,
        _sol: &Solution,
    ) {
    }

    fn apply(&self, _path: usize, _day: usize, _trip: usize, _sol: &mut Solution) {
        #[cfg(debug_assertions)]
        {
            panic!("We should not be applying an empty poke!!!");
        }
    }

    fn feasible(&self, _path: usize, _day: usize, _trip: usize, _sol: &Solution) -> bool {
        false
    }
}
