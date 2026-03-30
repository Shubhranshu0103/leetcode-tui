use ratatui::{
    layout::{Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap},
    Frame,
};

use crate::api::SubmissionDetails;

pub struct SubmissionView {
    details: SubmissionDetails,
    scroll_offset: usize,
    wrapped_lines: Vec<Line<'static>>,
}

impl SubmissionView {
    pub fn new(details: SubmissionDetails) -> Self {
        let wrapped_lines = Self::render_details(&details);
        Self {
            details,
            scroll_offset: 0,
            wrapped_lines,
        }
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: usize, max_scroll: usize) {
        self.scroll_offset = (self.scroll_offset + amount).min(max_scroll);
    }

    pub fn draw(&mut self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(area);

        // Header with status
        let status_color = self.get_status_color();
        let status_text = self.format_status();

        let header_lines = vec![
            Line::from(vec![
                Span::styled("Status: ", Style::default()),
                Span::styled(
                    status_text.clone(),
                    Style::default()
                        .fg(status_color)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            self.format_runtime_memory(),
            self.format_percentiles(),
        ];

        let header = Paragraph::new(header_lines).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

        frame.render_widget(header, chunks[0]);

        // Content area - errors or test results
        let content_area = chunks[1];

        let visible_lines: Vec<Line> = self
            .wrapped_lines
            .iter()
            .skip(self.scroll_offset)
            .take(content_area.height as usize)
            .cloned()
            .collect();

        let content = Paragraph::new(Text::from(visible_lines))
            .wrap(Wrap { trim: false })
            .block(Block::default());

        frame.render_widget(content, content_area);

        // Scrollbar
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("^"))
            .end_symbol(Some("v"));
        let mut scrollbar_state = ScrollbarState::new(
            self.wrapped_lines
                .len()
                .saturating_sub(content_area.height as usize),
        )
        .position(self.scroll_offset);

        frame.render_stateful_widget(
            scrollbar,
            content_area.inner(Margin {
                horizontal: 0,
                vertical: 0,
            }),
            &mut scrollbar_state,
        );

        // Footer
        let footer_text = "j/k: scroll | b: back";
        let footer = Paragraph::new(footer_text)
            .style(Style::default().fg(Color::Gray))
            .block(
                Block::default()
                    .borders(Borders::TOP)
                    .border_style(Style::default().fg(Color::DarkGray)),
            );

        frame.render_widget(footer, chunks[2]);
    }

    pub fn max_scroll(&self, visible_height: u16) -> usize {
        self.wrapped_lines
            .len()
            .saturating_sub(visible_height as usize)
    }

    fn get_status_color(&self) -> Color {
        match self.details.status_code.as_str() {
            "AC" => Color::Green,
            "WA" => Color::Red,
            "TLE" => Color::Yellow,
            "MLE" => Color::Yellow,
            "RE" => Color::Red,
            "CE" => Color::Red,
            _ => Color::Gray,
        }
    }

    fn format_status(&self) -> String {
        match self.details.status_code.as_str() {
            "AC" => "Accepted".to_string(),
            "WA" => "Wrong Answer".to_string(),
            "TLE" => "Time Limit Exceeded".to_string(),
            "MLE" => "Memory Limit Exceeded".to_string(),
            "RE" => "Runtime Error".to_string(),
            "CE" => "Compile Error".to_string(),
            _ => self.details.status_code.clone(),
        }
    }

    fn format_runtime_memory(&self) -> Line<'static> {
        let runtime = self
            .details
            .runtime_display
            .as_ref()
            .map(|r| r.to_string())
            .unwrap_or_else(|| "N/A".to_string());

        let memory = self
            .details
            .memory_display
            .as_ref()
            .map(|m| m.to_string())
            .unwrap_or_else(|| "N/A".to_string());

        Line::from(vec![
            Span::styled("Runtime: ", Style::default()),
            Span::styled(runtime, Style::default().fg(Color::Cyan)),
            Span::raw("  |  "),
            Span::styled("Memory: ", Style::default()),
            Span::styled(memory, Style::default().fg(Color::Cyan)),
        ])
    }

    fn format_percentiles(&self) -> Line<'static> {
        let runtime_pct = self
            .details
            .runtime_percentile
            .map(|p| format!("{:.1}%", p))
            .unwrap_or_else(|| "N/A".to_string());

        let memory_pct = self
            .details
            .memory_percentile
            .map(|p| format!("{:.1}%", p))
            .unwrap_or_else(|| "N/A".to_string());

        Line::from(vec![
            Span::styled("Runtime Percentile: ", Style::default()),
            Span::styled(runtime_pct, Style::default().fg(Color::Magenta)),
            Span::raw("  |  "),
            Span::styled("Memory Percentile: ", Style::default()),
            Span::styled(memory_pct, Style::default().fg(Color::Magenta)),
        ])
    }

    fn render_details(details: &SubmissionDetails) -> Vec<Line<'static>> {
        let mut lines = Vec::new();

        // Compile error
        if let Some(ref compile_error) = details.compile_error {
            lines.push(Line::from(vec![Span::styled(
                "Compile Error:",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from(""));
            for line in compile_error.lines() {
                lines.push(Line::from(line.to_string()));
            }
            lines.push(Line::from(""));
        }

        // Runtime error
        if let Some(ref runtime_error) = details.runtime_error {
            lines.push(Line::from(vec![Span::styled(
                "Runtime Error:",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from(""));
            for line in runtime_error.lines() {
                lines.push(Line::from(line.to_string()));
            }
            lines.push(Line::from(""));
        }

        // Last testcase (for WA)
        if let Some(ref testcase) = details.last_testcase {
            lines.push(Line::from(vec![Span::styled(
                "Last Testcase:",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from(""));
            for line in testcase.lines() {
                lines.push(Line::from(line.to_string()));
            }
        }

        if lines.is_empty() {
            lines.push(Line::from(vec![Span::styled(
                "Submission successful!",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            )]));
        }

        lines
    }
}
