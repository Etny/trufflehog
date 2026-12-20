mod run;
mod widgets;

use std::{
    fmt::format,
    ops::{Bound, IntoBounds, Range},
    time::Duration,
};

use crossterm::event::{self, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Layout},
    style::Style,
    text::{Line, Span, Text, ToText},
    widgets::Widget,
};

use crate::{
    solution::Solution,
    ui::{
        run::RunUI,
        widgets::{BoolWidget, InputWidget, NumWidget},
    },
};

pub struct TUI;

#[derive(Default, Debug, Clone, Copy)]
struct RunSettings {
    iters: usize = 100,
    sprints: usize = 100,
    threads: usize = 1,
    monitoring: bool = true,
    poll_speed: usize = 1,
}

impl TUI {
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<Solution> {
        let mut settings = RunSettings::default();

        let num_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let mut focus = 0;
        let mut widgets: [Box<dyn InputWidget>; 5] = [
            Box::new(NumWidget::from_val(
                &mut settings.sprints,
                (1, 1000),
                "# of sprints (temp is dropped between sprints)",
            )),
            Box::new(NumWidget::from_val(
                &mut settings.iters,
                (1, 100_000),
                "# of iters per sprint (times 10.000)",
            )),
            Box::new(NumWidget::from_val(
                &mut settings.threads,
                (1, num_cores),
                "# of threads",
            )),
            Box::new(BoolWidget {
                bool: &mut settings.monitoring,
                text: "Perform monitoring".to_string(),
            }),
            Box::new(NumWidget::from_val(
                &mut settings.poll_speed,
                (1, 1000),
                "# of seconds between polls (if monitoring)",
            )),
        ];

        'run: loop {
            terminal.draw(|frame| {
                let [area1] = Layout::horizontal([Constraint::Length(60)])
                    .flex(ratatui::layout::Flex::Center)
                    .areas(frame.area());
                let [area] = Layout::vertical([Constraint::Length(10)])
                    .flex(ratatui::layout::Flex::Center)
                    .areas(area1);
                let mut lines = widgets
                    .iter()
                    .enumerate()
                    .map(|(i, f)| f.to_line(i == focus))
                    .collect::<Vec<_>>();
                lines.push(Line::raw("Use arrows to change settings."));
                lines.push(Line::styled(
                    "Press 'q' to exit, 'Enter' to start.",
                    Style::new(),
                ));
                lines.push(Line::styled("You cannot exit once started!!", Style::new()));
                #[cfg(not(perf_profile))]
                {
                    lines.insert(
                        0,
                        Line::styled(
                            "WARNING! Not compiled using 'performance' profile",
                            Style::new().bold().red(),
                        ),
                    );
                    lines.insert(
                        1,
                        Line::styled(
                            "Compile using '--profile performance' for better speeds!",
                            Style::new().bold().red(),
                        ),
                    );
                }
                let text = Text::from(lines);
                text.render(area, frame.buffer_mut());
            })?;

            if event::poll(Duration::from_millis(100))? {
                if let event::Event::Key(key_event) = event::read()? {
                    if key_event.kind.is_press() || key_event.kind.is_repeat() {
                        match key_event.code {
                            KeyCode::Char('q') => {
                                ratatui::restore();
                                anyhow::bail!("User exited")
                            }
                            KeyCode::Left => widgets[focus].change(false),
                            KeyCode::Right => widgets[focus].change(true),
                            KeyCode::Up => focus = (widgets.len() + focus - 1) % widgets.len(),
                            KeyCode::Down => focus = (focus + 1) % widgets.len(),
                            KeyCode::Enter => break 'run,
                            _ => {}
                        }
                    }
                }
            }
        }

        drop(widgets);

        RunUI::run(settings, terminal)
    }
}
