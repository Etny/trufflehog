#![feature(default_field_values)]
#![feature(range_into_bounds)]
mod avail;
mod consts;
mod data;
mod monitor;
mod plan;
mod poke;
mod solution;
mod solver;
mod ui;

use anyhow::Result;

use crate::ui::Tui;

fn main() -> Result<()> {
    data::load_distances()?;
    data::load_orders()?;

    let ui = Tui;

    let solution = ratatui::run(|terminal| ui.run(terminal))?;
    std::fs::write("solution.txt", String::from(&solution))?;
    println!("Final score: {}", solution.cost);
    println!("Wrote solution to 'solution.txt'");
    Ok(())
}
