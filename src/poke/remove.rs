use crate::{
    data::{Order, get_dist, get_order},
    poke::{MakeStrategy, PokeStrategy},
    solution::Solution,
};

#[derive(Debug)]
pub struct RemovePoke {
    idx: usize,
    dts: [i64; 4],
}

impl MakeStrategy for RemovePoke {
    fn make_strat(
        sol: &crate::solution::Solution,
        rng: &mut fastrand::Rng,
        costs: &mut super::PokeCosts,
    ) -> super::PokeStrat {
        let idx = sol.availability.random_visited(rng).unwrap();
        let order = get_order(idx);

        let visits = sol.availability.get_visits(idx);
        let mut dts = [0; 4];

        for v in 0..order.freq as usize {
            let visit = &visits[v];

            let trip = &sol[&visit.0];

            let before = get_order(trip.stops[visit.1 - 1]);
            let after = get_order(trip.stops[visit.1 + 1]);

            let mut dt = 0;

            if trip.len() <= 3 {
                dt -= Order::dump().time as i64;
            }

            dt -= get_dist(before.location, order.location) as i64;
            dt -= get_dist(order.location, after.location) as i64;
            dt += get_dist(before.location, after.location) as i64;

            dt -= order.time as i64;
            costs.delta_load -= (order.volume * order.containers as u16) as i64;

            dts[v] = dt;
            costs.delta_time += dt;
        }

        costs.delta_penalty += order.penalty() as i64;

        super::PokeStrat::from(Self { idx, dts })
    }
}

impl PokeStrategy for RemovePoke {
    fn apply(&self, sol: &mut Solution) {
        let order = get_order(self.idx);

        let visits = sol.availability.get_visits(self.idx);

        for v in 0..order.freq as usize {
            let (visit, spot) = &visits[v];

            sol.paths[visit.path][visit.day].trips[visit.trip].remove_stop(
                *spot,
                &mut sol.availability,
                visit,
            );
            sol.paths[visit.path][visit.day].trips[visit.trip].load_budget +=
                (order.volume * order.containers as u16) as i32;
            sol.paths[visit.path][visit.day].time_budget -= self.dts[v] as i32;
        }

        sol.availability.mark_unvisited(self.idx);
    }
}
