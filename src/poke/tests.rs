#[cfg(test)]
mod poke_tests {
    use crate::{
        data::{self, ORDER_COUNT, get_order},
        plan::MAX_TRIPS,
        poke::{Poke, insert::InsertPoke, reinsert::ReinsertPoke, remove::RemovePoke},
        solution::Solution,
    };

    #[test]
    fn insert_value() {
        data::load_orders().unwrap();
        data::load_distances().unwrap();
        let mut rng = fastrand::Rng::default();
        let mut i = 0;
        while i < 100 {
            let mut sol = Solution::random();
            sol.calculate_score();
            let poke = Poke::from_strat::<InsertPoke>(&sol, &mut rng);
            if poke.feasible(&sol) {
                i += 1;
                poke.apply(&mut sol);

                let estimated_cost = sol.cost;
                sol.calculate_score();
                assert_eq!(estimated_cost, sol.cost);
            }
        }
    }

    #[test]
    fn insert_visits() {
        data::load_orders().unwrap();
        data::load_distances().unwrap();
        let mut rng = fastrand::Rng::default();
        let sol = Solution::random();

        for order in 1..ORDER_COUNT {
            if !sol.availability.is_visited(order) {
                continue;
            }

            let visits = sol.availability.get_visits(order);

            for v in 0..get_order(order).freq as usize {
                let visit = visits[v];
                println!("{:?}", visit);
                let expected = sol[&visit.0].stops[visit.1];
                println!("{:?}", &sol[&visit.0].stops[..visit.1 + 1]);
                assert_eq!(expected, order)
            }
        }
    }
    #[test]
    fn remove_value() {
        data::load_orders().unwrap();
        data::load_distances().unwrap();
        let mut rng = fastrand::Rng::default();
        let mut i = 0;
        while i < 100 {
            let mut sol = Solution::random();
            sol.calculate_score();
            let poke = Poke::from_strat::<RemovePoke>(&sol, &mut rng);
            if poke.feasible(&sol) {
                i += 1;
                poke.apply(&mut sol);

                let estimated_cost = sol.cost;
                sol.calculate_score();
                assert_eq!(estimated_cost, sol.cost);
            }
        }
    }
    #[test]
    fn reinsert_value() {
        data::load_orders().unwrap();
        data::load_distances().unwrap();
        let mut rng = fastrand::Rng::default();
        let mut i = 0;
        while i < 100 {
            let mut sol = Solution::random();
            sol.calculate_score();
            let poke = Poke::from_strat::<ReinsertPoke>(&sol, &mut rng);
            if poke.feasible(&sol) {
                i += 1;
                poke.apply(&mut sol);

                let estimated_cost = sol.cost;
                sol.calculate_score();
                assert_eq!(estimated_cost, sol.cost);
            }
        }
    }
}
