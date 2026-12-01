use std::time::{Duration, Instant};

use crate::{poke::Poked, solution::Solution};

pub struct Solver {
    sol: Solution,
    temp: f32,
}

impl Solver {
    pub fn new() -> Self {
        let mut sol = Solution::random();
        sol.calculate_score();
        Self { sol, temp: 0.95 }
    }

    pub fn solve(&mut self) -> &Solution {
        const SPRINT_ITERS: usize = 1_000_000;
        const TEMP_DROP: f32 = 0.01;

        let mut iters: u64 = 0;
        let mut now = Instant::now();

        while self.temp > f32::EPSILON {
            for _ in 0..SPRINT_ITERS {
                let poke = Poked::poke(&self.sol);
                let delta = poke.delta_e(&self.sol);

                if self.accept_poke(delta) {
                    poke.apply(delta, &mut self.sol);
                }

                iters += 1;
            }
            // self.sol.calculate_score();
            self.temp -= TEMP_DROP;
        }

        if now.elapsed() >= Duration::from_secs(1) {
            let iters_per_second = iters / now.elapsed().as_secs();
            println!("{} iters/s", iters_per_second);
            now = Instant::now();
            iters = 0;
        }

        for _ in 0..(SPRINT_ITERS * 50) {
            let poke = Poked::poke(&self.sol);
            let delta = poke.delta_e(&self.sol);

            if delta < 0 {
                poke.apply(delta, &mut self.sol);
            }

            iters += 1;

            if now.elapsed() >= Duration::from_secs(1) {
                println!("{} iters/s", iters);
                now = Instant::now();
                iters = 0;
            }
        }

        &self.sol
    }

    fn accept_poke(&self, delta: i64) -> bool {
        fastrand::f32() >= f32::exp(-(delta as f32 / 1000.0) / self.temp)
    }
}
