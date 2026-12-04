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
        Self {
            sol,
            temp: START_TEMP,
        }
    }

    pub fn solve(&mut self) -> &Solution {
        const SPRINT_ITERS: usize = 100_000_000;
        // const TEMP_DROP: f32 = 0.01;
        const TEMP_STEP_COUNT: usize = 100;
        const TEMP_STEP: f32 = 5.0 / TEMP_STEP_COUNT as f32;

        let mut iters: u64 = 0;
        let mut now = Instant::now();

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
        //

        let mut temp_progress = 0.0;
        while temp_progress < 5.0 {
            self.temp = f32::exp(-temp_progress);
            for _ in 0..SPRINT_ITERS {
                let poke = Poke::generate(&self.sol);

                if poke.feasible(&self.sol) && self.accept_poke(poke.delta_cost()) {
                    poke.apply(&mut self.sol);
                }

                iters += 1;

                // self.sol.calculate_score();
            }
            println!(
                "{} iters in {}s, temp {}, cost {}",
                iters,
                now.elapsed().as_secs_f32(),
                self.temp,
                self.sol.cost
            );
            now = Instant::now();
            iters = 0;
            temp_progress += TEMP_STEP;
            // self.temp -= TEMP_DROP;
        }

        for i in 0..10 {
            for _ in 0..SPRINT_ITERS {
                let poke = Poke::generate(&self.sol);

                if poke.feasible(&self.sol) && poke.delta_cost() < 0 {
                    poke.apply(&mut self.sol);
                }

                iters += 1;
            }
            println!(
                "{} iters in {}s, cleanup {}/100, cost {}",
                iters,
                now.elapsed().as_secs_f32(),
                i,
                self.sol.cost
            );
            now = Instant::now();
            iters = 0;
        }

        &self.sol
    }

    fn accept_poke(&self, delta: i64) -> bool {
        fastrand::f32() <= f32::exp(-(delta as f32 / 2500.0) / self.temp)
        //delta < 0 || fastrand::f32() >= f32::exp(-(delta as f32 * 0.003) / self.temp)
    }
}
