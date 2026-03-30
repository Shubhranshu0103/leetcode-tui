use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Bar, BarChart, BarGroup, Block, Borders, Paragraph},
    Frame,
};

use crate::api::Problem;

pub struct Dashboard {
    problems: Vec<Problem>,
}

impl Dashboard {
    pub fn new(problems: Vec<Problem>) -> Self {
        Self { problems }
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(10),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(area);

        // Header
        let header = Paragraph::new("LeetCode Progress Dashboard")
            .style(
                Style::default()
                    .add_modifier(Modifier::BOLD)
                    .fg(Color::Cyan),
            )
            .block(Block::default().borders(Borders::BOTTOM));
        frame.render_widget(header, chunks[0]);

        // Statistics by difficulty
        let stats = self.calculate_stats();
        self.draw_difficulty_chart(frame, chunks[1], &stats);

        // Summary
        let summary_text = format!(
            "Total Problems: {}\n\nEasy: {} | Medium: {} | Hard: {}",
            stats.total, stats.easy, stats.medium, stats.hard
        );
        let summary = Paragraph::new(summary_text)
            .style(Style::default())
            .block(Block::default().borders(Borders::ALL).title("Summary"));
        frame.render_widget(summary, chunks[2]);

        // Footer
        let footer = Paragraph::new("b: back to browser | q: quit")
            .style(Style::default().fg(Color::Gray))
            .block(Block::default().borders(Borders::TOP));
        frame.render_widget(footer, chunks[3]);
    }

    fn draw_difficulty_chart(&self, frame: &mut Frame, area: Rect, stats: &Stats) {
        let bars = vec![
            Bar::default()
                .value(stats.easy as u64)
                .style(Style::default().fg(Color::Green))
                .value_style(Style::default().fg(Color::Black).bg(Color::Green)),
            Bar::default()
                .value(stats.medium as u64)
                .style(Style::default().fg(Color::Yellow))
                .value_style(Style::default().fg(Color::Black).bg(Color::Yellow)),
            Bar::default()
                .value(stats.hard as u64)
                .style(Style::default().fg(Color::Red))
                .value_style(Style::default().fg(Color::Black).bg(Color::Red)),
        ];

        let bar_group = BarGroup::default()
            .bars(&bars)
            .label(Line::from("Difficulty"));

        let chart = BarChart::default()
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Problems by Difficulty"),
            )
            .bar_width(10)
            .bar_gap(5)
            .group_gap(3)
            .max(stats.total as u64)
            .data(bar_group)
            .bar_style(Style::default().fg(Color::White))
            .value_style(Style::default().add_modifier(Modifier::BOLD))
            .label_style(Style::default().fg(Color::Cyan));

        frame.render_widget(chart, area);
    }

    fn calculate_stats(&self) -> Stats {
        let mut easy = 0;
        let mut medium = 0;
        let mut hard = 0;

        for problem in &self.problems {
            match problem.difficulty.as_str() {
                "Easy" => easy += 1,
                "Medium" => medium += 1,
                "Hard" => hard += 1,
                _ => {}
            }
        }

        Stats {
            total: self.problems.len(),
            easy,
            medium,
            hard,
        }
    }
}

#[derive(Debug)]
struct Stats {
    total: usize,
    easy: usize,
    medium: usize,
    hard: usize,
}
