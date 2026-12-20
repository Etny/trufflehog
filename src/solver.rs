use std::time::{Duration, Instant};

use crate::{
    monitor::{self, SolverMonitor},
    poke::Poke,
    solution::Solution,
};

pub struct Solver {
    sol: Solution,
    temp: f32,
}

impl Solver {
    pub fn new() -> Self {
        let mut sol = Solution::random();
        sol.calculate_score();

        for _ in 0..1000 {
            let mut new_sol = Solution::random();
            new_sol.calculate_score();
            if new_sol.cost < sol.cost {
                sol = new_sol;
            }
        }
        Self { sol, temp: 0.0 }
    }

    pub fn solve<T: SolverMonitor>(
        mut self,
        sprints: usize,
        iters: usize,
        mut monitor: T,
    ) -> Solution {
        let temp_step: f32 = 7.0 / sprints as f32;

        let mut rng = fastrand::Rng::default();

        let mut avg_delta = 0;
        {
            let mut i = 0;
            while i < 1_000_000 {
                i += 1;
                let poke = Poke::generate(&self.sol, &mut rng);
                if poke.feasible(&self.sol) && poke.delta_cost() > 0 {
                    avg_delta += poke.delta_cost();
                    i += 1;
                }
            }
        }
        let avg_delta_f = avg_delta as f32 / 1_000_000.0;

        let t0 = -(avg_delta_f) / f32::ln(0.8);
        // println!("T0: {}, avg_delta {}", t0, avg_delta_f);

        // println!("Starting with {}", self.sol.cost);
        let mut temp_progress = 0.0;

        while temp_progress < 7.0 {
            self.temp = t0 * f32::exp(-temp_progress);
            for _ in 0..(iters * 10_000) {
                let poke = Poke::generate(&self.sol, &mut rng);

                if poke.feasible(&self.sol) && self.accept_poke(poke.delta_cost()) {
                    poke.apply(&mut self.sol);
                }
                monitor.report_iter();
            }

            monitor.tick(self.sol.cost as usize, self.temp, temp_progress / 7.0);
            temp_progress += temp_step;
        }

        monitor.report_done(self.sol.cost as usize);
        self.sol
    }

    fn accept_poke(&self, delta: i64) -> bool {
        delta < 0 || fastrand::f32() <= f32::exp(-(delta as f32) / (self.temp))
    }
}
