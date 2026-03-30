use ratatui::{
    layout::{Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap},
    Frame,
};

use crate::api::ProblemContent;

pub struct ProblemView {
    content: ProblemContent,
    scroll_offset: usize,
    rendered_lines: Vec<String>,
    wrapped_lines: Vec<Line<'static>>,
}

impl ProblemView {
    pub fn new(content: ProblemContent) -> Self {
        let rendered_lines = render_html_to_lines(&content.content);
        Self {
            content,
            scroll_offset: 0,
            rendered_lines,
            wrapped_lines: Vec::new(),
        }
    }

    pub fn get_content(&self) -> &ProblemContent {
        &self.content
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: usize, max_scroll: usize) {
        self.scroll_offset = (self.scroll_offset + amount).min(max_scroll);
    }

    pub fn get_url(&self) -> String {
        format!("https://leetcode.com/problems/{}/", self.content.title_slug)
    }

    pub fn draw(&mut self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(area);

        // Header with title and difficulty
        let difficulty_color = match self.content.difficulty.as_str() {
            "Easy" => Color::Green,
            "Medium" => Color::Yellow,
            "Hard" => Color::Red,
            _ => Color::Gray,
        };

        let header_text = vec![
            Line::from(vec![
                Span::styled(
                    format!("{}.", self.content.question_id),
                    Style::default().fg(Color::Gray),
                ),
                Span::raw(" "),
                Span::styled(
                    self.content.title.clone(),
                    Style::default()
                        .add_modifier(Modifier::BOLD)
                        .add_modifier(Modifier::UNDERLINED),
                ),
                Span::raw("  "),
                Span::styled(
                    format!("[{}]", self.content.difficulty),
                    Style::default()
                        .fg(difficulty_color)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![Span::styled(
                format!("Category: {}", self.content.category_title),
                Style::default().fg(Color::Gray),
            )]),
        ];

        let header = Paragraph::new(header_text).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

        frame.render_widget(header, chunks[0]);

        // Content area
        let content_area = chunks[1];

        // Recalculate wrapped lines based on content width
        self.wrapped_lines = wrap_lines(&self.rendered_lines, content_area.width as usize);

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

        // Footer with keybindings
        let footer_text =
            "j/k: scroll | o: open browser | y: copy URL | e: editor | t: test | s: submit | b: back";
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
}

fn render_html_to_lines(html: &str) -> Vec<String> {
    // Simple HTML tag stripping
    let mut result = String::new();
    let mut in_tag = false;
    let chars = html.chars();

    for ch in chars {
        if ch == '<' {
            in_tag = true;
            continue;
        }
        if ch == '>' {
            in_tag = false;
            continue;
        }
        if !in_tag {
            result.push(ch);
        }
    }

    // Replace HTML entities
    let text = result
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");

    text.lines().map(|s| s.to_string()).collect()
}

fn wrap_lines(lines: &[String], width: usize) -> Vec<Line<'static>> {
    let mut wrapped = Vec::new();

    for line in lines {
        if line.is_empty() {
            wrapped.push(Line::from(""));
            continue;
        }

        // Simple word wrapping
        let words: Vec<&str> = line.split_whitespace().collect();
        let mut current_line = String::new();

        for word in words {
            if current_line.is_empty() {
                current_line = word.to_string();
            } else if current_line.len() + 1 + word.len() <= width {
                current_line.push(' ');
                current_line.push_str(word);
            } else {
                wrapped.push(Line::from(current_line));
                current_line = word.to_string();
            }
        }

        if !current_line.is_empty() {
            wrapped.push(Line::from(current_line));
        }
    }

    wrapped
}
