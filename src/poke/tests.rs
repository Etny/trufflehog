#[cfg(test)]
mod poke_tests {
    use crate::{
        data,
        plan::MAX_TRIPS,
        poke::{Poke, PokeStrategy, insert::InsertPoke, remove::RemovePoke, shift::ShiftPoke},
        solution::Solution,
    };

    #[test]
    fn insert_value() {
        data::load_orders().unwrap();
        data::load_distances().unwrap();
        for _ in 0..1000 {
            let mut sol = Solution::random();
            sol.calculate_score();
            let poke = Poke::from_strat::<InsertPoke>(&sol);
            if poke.feasible(&sol) {
                poke.apply(&mut sol);

                let estimated_cost = sol.cost;
                sol.calculate_score();
                assert_eq!(estimated_cost, sol.cost);
            }
        }
    }

    #[test]
    fn remove_value() {
        data::load_orders().unwrap();
        data::load_distances().unwrap();
        for _ in 0..1000 {
            let mut sol = Solution::random();
            sol.calculate_score();
            let poke = Poke::from_strat::<RemovePoke>(&sol);
            if poke.feasible(&sol) {
                poke.apply(&mut sol);

                let estimated_cost = sol.cost;
                sol.calculate_score();
                assert_eq!(estimated_cost, sol.cost);
            }
        }
    }

    #[test]
    fn shift_value() {
        data::load_orders().unwrap();
        data::load_distances().unwrap();
        for _ in 0..1000 {
            let mut sol = Solution::random();
            sol.calculate_score();
            let poke = Poke::from_strat::<ShiftPoke>(&sol);
            println!("{:?}", poke);
            if poke.feasible(&sol) {
                poke.apply(&mut sol);

                let estimated_cost = sol.cost;
                sol.calculate_score();
                assert_eq!(estimated_cost, sol.cost);
            }
        }
    }
}
