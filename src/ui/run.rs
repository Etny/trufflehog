use std::{
    sync::{Arc, RwLock, atomic::AtomicBool},
    thread,
    time::Duration,
};

use anyhow::Context;
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Layout},
    widgets::Widget,
};
use rayon::{
    ThreadPoolBuilder,
    iter::{
        IndexedParallelIterator, IntoParallelIterator, IntoParallelRefIterator, ParallelIterator,
    },
};

use crate::{
    monitor::{self, MonitorReport, PollMonitor, SolverMonitor},
    solution::{self, Solution},
    solver::Solver,
    ui::RunSettings,
};

pub struct RunUI;

impl RunUI {
    pub fn run(settings: RunSettings, terminal: &mut DefaultTerminal) -> anyhow::Result<Solution> {
        let thread_pool = ThreadPoolBuilder::new()
            .num_threads(settings.threads)
            .stack_size(8 * 1024 * 1024)
            .build()?;

        if !settings.monitoring {
            // If we don't want to monitor, we want to be sure we
            // spent as little resources as possible on anything else
            ratatui::restore();

            let result = thread_pool
                .broadcast(|_| Solver::new().solve(settings.sprints, settings.iters, ()))
                .into_iter()
                .min_by_key(|s| s.cost)
                .unwrap();

            Ok(result)
        } else {
            let reports: Vec<Arc<RwLock<MonitorReport>>> =
                (0..settings.threads).map(|_| Arc::default()).collect();

            let finished = Arc::new(AtomicBool::new(false));
            let monitor_reports = reports.clone();
            let solver_finished = finished.clone();

            let solver_thread = thread::spawn(move || {
                let result = thread_pool
                    .broadcast(|ctx| {
                        Solver::new().solve(
                            settings.sprints,
                            settings.iters,
                            PollMonitor::new(
                                reports[ctx.index()].clone(),
                                ctx.index(),
                                Duration::from_secs(settings.poll_speed as u64),
                            ),
                        )
                    })
                    .into_iter()
                    .min_by_key(|s| s.cost);

                solver_finished.store(true, std::sync::atomic::Ordering::Relaxed);
                result
            });

            let sleep_time = Duration::from_secs(settings.poll_speed as u64);
            let rows = (settings.threads + (4 - (settings.threads % 4))) / 4;
            let cols = settings.threads.min(4);
            while !finished.load(std::sync::atomic::Ordering::Relaxed) {
                terminal.draw(|frame| {
                    let rows = Layout::vertical(vec![Constraint::Length(7); rows])
                        .spacing(1)
                        .flex(ratatui::layout::Flex::Center);
                    let cols = Layout::horizontal(vec![Constraint::Length(20); cols])
                        .spacing(1)
                        .flex(ratatui::layout::Flex::Center);

                    let areas: Vec<_> = rows
                        .split(frame.area())
                        .iter()
                        .flat_map(|&r| cols.split(r).to_vec())
                        .collect();

                    for (i, report_lock) in monitor_reports.iter().enumerate() {
                        if let Ok(report) = report_lock.read() {
                            report.render(areas[i], frame.buffer_mut());
                        }
                    }
                })?;
                thread::sleep(sleep_time);
            }

            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            let result = solver_thread.join().unwrap();
            Ok(result.unwrap())
        }
    }
}
