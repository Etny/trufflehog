use ratatui::{
    layout::{Constraint, Layout},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, LineGauge, Widget},
};

use crate::monitor::MonitorReport;
use thousands::Separable;

pub struct NumWidget<'a> {
    num: &'a mut usize,
    text: String,
    bounds: (usize, usize),
}

pub struct BoolWidget<'a> {
    pub bool: &'a mut bool,
    pub text: String,
}

pub trait LineWidget {
    fn to_line(&self, is_focussed: bool) -> Line<'_>;
}
pub trait InputWidget: LineWidget {
    fn change(&mut self, inc: bool);
}
impl<'a> NumWidget<'a> {
    pub fn from_val(num: &mut usize, bounds: (usize, usize), text: impl Into<String>) -> NumWidget<'_> {
        NumWidget {
            num,
            bounds,
            text: text.into(),
        }
    }
}

impl<'a> LineWidget for NumWidget<'a> {
    fn to_line(&self, is_focussed: bool) -> Line<'_> {
        let style = if is_focussed {
            Style::new().bold().blue()
        } else {
            Style::new().bold()
        };

        let left_style = if *self.num == self.bounds.0 {
            style.not_bold().dim()
        } else {
            style
        };
        let right_style = if *self.num == self.bounds.1 {
            style.not_bold().dim()
        } else {
            style
        };

        Line::from(vec![
            Span::styled("<", left_style),
            Span::styled(format!("{:^7}", self.num), style),
            Span::styled(">", right_style),
            Span::styled(format!(" {}", self.text), style),
        ])
    }
}

impl<'a> InputWidget for NumWidget<'a> {
    fn change(&mut self, inc: bool) {
        let new = ((*self.num as isize) + (if inc { 1 } else { -1 })) as usize;
        let (lower, upper) = self.bounds;
        if new < lower || new > upper {
            return;
        }
        *self.num = new;
    }
}

impl<'a> LineWidget for BoolWidget<'a> {
    fn to_line(&self, is_focussed: bool) -> Line<'_> {
        let style = if is_focussed {
            Style::new().bold().blue()
        } else {
            Style::new().bold()
        };

        Line::from(vec![
            Span::styled("<", style),
            Span::styled(format!("{:^7}", *self.bool), style),
            Span::styled(">", style),
            Span::styled(format!(" {}", self.text), style),
        ])
    }
}

impl<'a> InputWidget for BoolWidget<'a> {
    fn change(&mut self, _: bool) {
        *self.bool = !*self.bool
    }
}

impl Widget for &MonitorReport {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let block = Block::bordered().title(format!("Solver #{}", self.idx + 1));
        let inside = block.inner(area);

        block.render(area, buf);

        let rows = Layout::vertical(vec![Constraint::Length(1); 5]).split(inside);

        if !self.done {
            Line::raw(format!("Cost: {}", self.cost)).render(rows[0], buf);
            Line::raw(format!("Temp: {:.1}", self.temp)).render(rows[1], buf);
            Line::raw(format!(
                "Iter/s: {}",
                self.iters_per_second.separate_with_commas()
            ))
            .render(rows[2], buf);
            Line::raw("Progress:").render(rows[3], buf);
            LineGauge::default()
                .filled_symbol("█")
                .unfilled_symbol("░")
                .ratio(self.progress as f64)
                .blue()
                .render(rows[4], buf);
        } else {
            Line::raw(format!("Final Cost: {}", self.cost)).render(rows[0], buf);
            Line::raw("Done!").render(rows[3], buf);
            LineGauge::default()
                .filled_symbol("█")
                .unfilled_symbol("░")
                .ratio(1.0)
                .green()
                .render(rows[4], buf);
        }
    }
}
