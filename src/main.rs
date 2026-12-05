mod avail;
mod consts;
mod data;
mod plan;
mod poke;
mod solution;
mod solver;

use std::fs::File;
use std::io::Write;

use anyhow::Result;

use crate::solution::Solution;
use crate::solver::Solver;

fn main() -> Result<()> {
    // Print some art :)
    // println!("{}", consts::HOG_ART);
    // println!("Welcome to trufflehog!");

    data::load_distances()?;
    data::load_orders()?;

    // let solutions: Vec<Solution> = rayon::broadcast(|ctx| Solver::new().solve());
    // let solution = solutions.iter().min_by_key(|s| s.cost).unwrap();
    let solution = Solver::new().solve();
    //
    // let mut solution = Solution::random();
    // let mut solution = Solution::new_empty();
    // solution.calculate_score();
    let text = String::from(&solution);
    std::fs::write("solution.txt", text)?;

    Ok(())
}
