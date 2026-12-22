use std::{
    sync::{Arc, RwLock, atomic::AtomicBool},
    thread,
    time::Duration,
};

use crossterm::event::{self, KeyCode};
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Layout},
    text::Line,
    widgets::Widget,
};
use rayon::ThreadPoolBuilder;

use crate::{
    monitor::{MonitorReport, PollMonitor},
    solution::Solution,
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

            let quit_request = Arc::new(AtomicBool::new(false));
            let quit_signal = quit_request.clone();

            let solver_thread = thread::spawn(move || {
                let result = thread_pool
                    .broadcast(|ctx| {
                        Solver::new().solve(
                            settings.sprints,
                            settings.iters,
                            PollMonitor::new(
                                reports[ctx.index()].clone(),
                                quit_request.clone(),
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
                if event::poll(Duration::from_millis(10))? {
                    if let event::Event::Key(key_event) = event::read()? {
                        if key_event.kind.is_press() || key_event.kind.is_repeat() {
                            match key_event.code {
                                KeyCode::Char('q') => {
                                    quit_signal.store(true, std::sync::atomic::Ordering::Relaxed)
                                }
                                _ => {}
                            }
                        }
                    }
                }
                terminal.draw(|frame| {
                    let [top, bottom] =
                        Layout::vertical([Constraint::Fill(1), Constraint::Length(2)])
                            .areas(frame.area());
                    let rows = Layout::vertical(vec![Constraint::Length(7); rows])
                        .spacing(1)
                        .flex(ratatui::layout::Flex::Center);
                    let cols = Layout::horizontal(vec![Constraint::Length(20); cols])
                        .spacing(1)
                        .flex(ratatui::layout::Flex::Center);

                    let areas: Vec<_> = rows
                        .split(top)
                        .iter()
                        .flat_map(|&r| cols.split(r).to_vec())
                        .collect();

                    for (i, report_lock) in monitor_reports.iter().enumerate() {
                        if let Ok(report) = report_lock.read() {
                            report.render(areas[i], frame.buffer_mut());
                        }
                    }

                    if quit_signal.load(std::sync::atomic::Ordering::Relaxed) {
                        Line::centered(Line::raw("quiting... (this may take some time)"))
                            .render(bottom, frame.buffer_mut());
                    } else {
                        Line::centered(Line::raw("press 'q' to quit"))
                            .render(bottom, frame.buffer_mut());
                    }
                })?;

                thread::sleep(sleep_time);
            }

            finished.store(true, std::sync::atomic::Ordering::Relaxed);
            let result = solver_thread.join().unwrap();
            ratatui::restore();
            Ok(result.unwrap())
        }
    }
}
