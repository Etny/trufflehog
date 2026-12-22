use std::{
    sync::{Arc, RwLock, atomic::AtomicBool},
    time::{Duration, Instant},
};

pub trait SolverMonitor {
    fn tick(&mut self, cost: usize, temp: f32, progress: f32);
    fn report_iter(&mut self);
    fn report_done(&mut self, cost: usize);
    fn should_quit(&self) -> bool;
}

#[derive(Default, Clone, Copy)]
pub struct MonitorReport {
    pub idx: usize = 0,
    pub iters_per_second: usize = 0,
    pub cost: usize = 0,
    pub progress: f32 = 0.0,
    pub temp: f32 = 0.0,
    pub done: bool = false
}

// This is a 'no-op' monitor, for when we monitoring is turned off
impl SolverMonitor for () {
    fn report_iter(&mut self) {}
    fn report_done(&mut self, _: usize) {}
    fn tick(&mut self, _cost: usize, _temp: f32, _progress: f32) {}
    fn should_quit(&self) -> bool {
        false
    }
}

pub struct PollMonitor {
    iters: usize,
    report: Arc<RwLock<MonitorReport>>,
    quit_signal: Arc<AtomicBool>,
    interval: Duration,
    last_report: Instant,
}

impl PollMonitor {
    pub fn new(
        report: Arc<RwLock<MonitorReport>>,
        quit_signal: Arc<AtomicBool>,
        idx: usize,
        interval: Duration,
    ) -> Self {
        if let Ok(mut report) = report.write() {
            report.idx = idx;
        }
        Self {
            report,
            quit_signal,
            interval,
            last_report: Instant::now(),
            iters: 0,
        }
    }
}

impl SolverMonitor for PollMonitor {
    fn tick(&mut self, cost: usize, temp: f32, progress: f32) {
        if self.last_report.elapsed() < self.interval {
            return;
        }
        if let Ok(mut report) = self.report.write() {
            report.cost = cost;
            report.temp = temp;
            report.progress = progress;
            report.iters_per_second = (self.iters as f32
                / (self.last_report.elapsed().as_millis() as f32 / 1000.0))
                as usize
        }

        self.last_report = Instant::now();
        self.iters = 0;
    }

    fn report_iter(&mut self) {
        self.iters += 1
    }

    fn report_done(&mut self, cost: usize) {
        if let Ok(mut report) = self.report.write() {
            report.done = true;
            report.cost = cost;
        }
    }

    fn should_quit(&self) -> bool {
        self.quit_signal.load(std::sync::atomic::Ordering::Relaxed)
    }
}
