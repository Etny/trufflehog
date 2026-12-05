use std::time::{Duration, Instant};

use crate::{poke::Poke, solution::Solution};

pub struct Solver {
    sol: Solution,
    temp: f32,
}

const START_TEMP: f32 = 0.95;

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
        Self {
            sol,
            temp: START_TEMP,
        }
    }

    pub fn solve(mut self) -> Solution {
        const SPRINT_ITERS: usize = 10_000_000;
        // const TEMP_DROP: f32 = 0.01;
        const TEMP_STEP_COUNT: usize = 100;
        const TEMP_STEP: f32 = 7.0 / TEMP_STEP_COUNT as f32;

        let mut iters: u64 = 0;
        let mut now = Instant::now();
        let mut rng = fastrand::Rng::default();

        // First, we must find our constant K
        // let mut costs = Vec::with_capacity(10_000);
        // while costs.len() < 10_000 {
        //     let poke = Poke::generate(&self.sol);
        //     if poke.feasible(&self.sol) && poke.delta_cost() > 0 {
        //         costs.push(poke.delta_cost() as f64);
        //     }
        // }
        //
        // let mean: f64 = costs.iter().sum::<f64>() / 10_000.0;
        // let sigma_2: f64 = costs.iter().map(|i| f64::powi((*i - mean), 2)).sum::<f64>() / 10_000.0;
        // let sigma = f64::sqrt(sigma_2);
        // let k = -(START_TEMP as f64 * f64::ln(0.8)) / sigma;
        // println!("sigma: {}", sigma);
        // println!(
        //     "min: {}, max: {}",
        //     costs.iter().copied().reduce(f64::min).unwrap(),
        //     costs.iter().copied().reduce(f64::max).unwrap()
        // );
        // println!("k: {}", k);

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

        let T0 = -(avg_delta_f) / f32::ln(0.8);
        println!("T0: {}, avg_delta {}", T0, avg_delta_f);

        println!("Starting with {}", self.sol.cost);
        let mut temp_progress = 0.0;
        let mut feasible = 0;
        while temp_progress < 7.0 {
            self.temp = T0 * f32::exp(-temp_progress);
            for _ in 0..SPRINT_ITERS {
                let poke = Poke::generate(&self.sol, &mut rng);

                if poke.feasible(&self.sol) && self.accept_poke(poke.delta_cost()) {
                    // feasible += 1;
                    poke.apply(&mut self.sol);
                }
                // iters += 1;
                // self.sol.calculate_score();
            }
            // println!(
            //     "{} iters in {}s, temp {}, cost {}, {} feasible",
            //     iters,
            //     now.elapsed().as_secs_f32(),
            //     1.0 - temp_progress / 7.0,
            //     self.sol.cost,
            //     feasible
            // );
            // now = Instant::now();
            // iters = 0;
            // feasible = 0;
            temp_progress += TEMP_STEP;
            // self.temp -= TEMP_DROP;
        }

        // for i in 0..20 {
        //     for _ in 0..SPRINT_ITERS {
        //         let poke = Poke::generate(&self.sol);
        //
        //         if poke.feasible_strict(&self.sol) && poke.delta_cost() < 0 {
        //             poke.apply(&mut self.sol);
        //         }
        //
        //         // iters += 1;
        //     }
        //     // println!(
        //     //     "{} iters in {}s, cleanup {}/20, cost {}",
        //     //     iters,
        //     //     now.elapsed().as_secs_f32(),
        //     //     i,
        //     //     self.sol.cost
        //     // );
        //     // now = Instant::now();
        //     // iters = 0;
        // }
        //
        // let mut tries = 0;
        // while tries < 1_000_000_000
        //     && self
        //         .sol
        //         .paths
        //         .iter()
        //         .any(|p| p.iter().any(|r| !r.is_feasible()))
        // {
        //     tries += 1;
        //     let poke = Poke::remove_poke(&self.sol);
        //     poke.apply(&mut self.sol);
        // }
        //
        // if tries == 1_000_000_000 {
        //     println!("WARNING!! Failed to find feasible solution, returning random");
        //     return Solution::random();
        // }

        self.sol
    }

    fn accept_poke(&self, delta: i64) -> bool {
        delta < 0 || fastrand::f32() <= f32::exp(-(delta as f32) / (self.temp))
        //delta < 0 || fastrand::f32() >= f32::exp(-(delta as f32 * 0.003) / self.temp)
    }
}
