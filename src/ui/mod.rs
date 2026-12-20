mod run;
mod widgets;

use std::time::Duration;

use crossterm::event::{self, KeyCode};
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Layout},
    style::Style,
    text::{Line, Text},
    widgets::{Paragraph, Widget},
};

use crate::{
    consts::HOG_ART,
    solution::Solution,
    ui::{
        run::RunUI,
        widgets::{BoolWidget, InputWidget, NumWidget},
    },
};

pub struct Tui;

#[derive(Default, Debug, Clone, Copy)]
struct RunSettings {
    iters: usize = 100,
    sprints: usize = 100,
    threads: usize = 1,
    monitoring: bool = true,
    poll_speed: usize = 1,
}

// I HATE UI
// It looks so nice, but writing nice code for it SUCKS
// So this code is a**, but whatever
impl Tui {
    pub fn run(self, terminal: &mut DefaultTerminal) -> anyhow::Result<Solution> {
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
                let [top, bottom] =
                    Layout::vertical([Constraint::Length(16), Constraint::Length(10)])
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
                lines.push(Line::styled(
                    "You cannot exit once started! (except with pkill hihi)",
                    Style::new(),
                ));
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
                Paragraph::new(HOG_ART).render(top, frame.buffer_mut());
                let text = Text::from(lines);
                text.render(bottom, frame.buffer_mut());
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
