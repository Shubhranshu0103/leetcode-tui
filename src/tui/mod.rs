use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Cell, Row, Table, TableState};
use ratatui::Terminal;
use std::io;

use crate::api::{LeetCodeClient, Problem, ProblemContent};
use crate::config::ConfigManager;
use std::process::Command;

mod dashboard;
mod problem_view;
mod submission_view;
use dashboard::Dashboard;
use problem_view::ProblemView;
use submission_view::SubmissionView;

#[derive(Clone, Copy, PartialEq)]
enum AppState {
    Browser,
    ProblemDetail,
    Submitting,
    SubmissionResult,
    Dashboard,
}

pub struct TuiApp {
    client: LeetCodeClient,
    problems: Vec<Problem>,
    table_state: TableState,
    search_query: String,
    is_searching: bool,
    filter_difficulty: Option<String>,
    should_quit: bool,
    state: AppState,
    current_problem: Option<ProblemContent>,
    problem_view: Option<ProblemView>,
    submission_view: Option<SubmissionView>,
    dashboard: Option<Dashboard>,
}

impl TuiApp {
    pub fn new() -> Result<Self> {
        let config_manager = ConfigManager::new()?;
        let session = config_manager.load_session()?;
        let client = LeetCodeClient::new(session)?;

        Ok(Self {
            client,
            problems: Vec::new(),
            table_state: TableState::default(),
            search_query: String::new(),
            is_searching: false,
            filter_difficulty: None,
            should_quit: false,
            state: AppState::Browser,
            current_problem: None,
            problem_view: None,
            submission_view: None,
            dashboard: None,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        // Load problems
        self.problems = self.client.get_problem_list(100, 0).await?;

        if !self.problems.is_empty() {
            self.table_state.select(Some(0));
        }

        // Setup terminal
        enable_raw_mode()?;
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stderr()))?;
        terminal.clear()?;

        let result = self.run_loop(&mut terminal).await;

        // Cleanup
        disable_raw_mode()?;
        terminal.show_cursor()?;

        result
    }

    async fn run_loop<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<()> {
        while !self.should_quit {
            terminal.draw(|f| self.draw(f))?;

            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.handle_key(key.code).await;
                    }
                }
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut ratatui::Frame) {
        match self.state {
            AppState::Browser => self.draw_browser(frame),
            AppState::ProblemDetail => {
                if let Some(ref mut view) = self.problem_view {
                    view.draw(frame, frame.area());
                }
            }
            AppState::Submitting => {
                // Show loading indicator
                let loading = ratatui::widgets::Paragraph::new("Submitting...")
                    .block(Block::default().borders(Borders::ALL).title("Submit"))
                    .style(Style::default().fg(Color::Yellow));
                frame.render_widget(loading, frame.area());
            }
            AppState::SubmissionResult => {
                if let Some(ref mut view) = self.submission_view {
                    view.draw(frame, frame.area());
                }
            }
            AppState::Dashboard => {
                if let Some(ref dashboard) = self.dashboard {
                    dashboard.draw(frame, frame.area());
                }
            }
        }
    }

    fn draw_browser(&mut self, frame: &mut ratatui::Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(3)])
            .split(frame.area());

        // Get status text first (doesn't borrow problems mutably)
        let status_text = self.get_status_text();

        // Build table rows
        let rows: Vec<Row> = self
            .get_filtered_problems()
            .into_iter()
            .map(|p| {
                let difficulty_style = match p.difficulty.as_str() {
                    "Easy" => Style::default().fg(Color::Green),
                    "Medium" => Style::default().fg(Color::Yellow),
                    "Hard" => Style::default().fg(Color::Red),
                    _ => Style::default(),
                };

                Row::new(vec![
                    Cell::from(p.frontend_id.to_string()),
                    Cell::from(p.title.clone()),
                    Cell::from(p.difficulty.clone()).style(difficulty_style),
                    Cell::from(
                        p.ac_rate
                            .map(|r| format!("{:.1}%", r))
                            .unwrap_or_else(|| "-".to_string()),
                    ),
                ])
            })
            .collect();

        let header = Row::new(vec!["#", "Title", "Difficulty", "Acceptance"])
            .style(Style::default().add_modifier(Modifier::BOLD));

        let table = Table::new(
            rows,
            [
                Constraint::Length(6),
                Constraint::Percentage(60),
                Constraint::Length(10),
                Constraint::Length(12),
            ],
        )
        .header(header)
        .block(Block::default().borders(Borders::ALL).title("Problems"))
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        frame.render_stateful_widget(table, chunks[0], &mut self.table_state);

        // Status bar
        let status = Block::default()
            .borders(Borders::ALL)
            .title("Status")
            .title_style(Style::default().add_modifier(Modifier::BOLD));

        let status_paragraph = ratatui::widgets::Paragraph::new(status_text);
        frame.render_widget(status_paragraph.block(status), chunks[1]);
    }

    fn get_status_text(&self) -> String {
        if self.is_searching {
            format!("Search: {}", self.search_query)
        } else {
            let filtered_count = self.get_filtered_problems_count();
            let total_count = self.problems.len();
            format!(
                "{} of {} | j/k: navigate | Enter: select | /: search | d: dashboard | q: quit",
                filtered_count, total_count
            )
        }
    }

    fn get_filtered_problems_count(&self) -> usize {
        self.problems
            .iter()
            .filter(|p| self.matches_filter(p))
            .count()
    }

    fn matches_filter(&self, p: &Problem) -> bool {
        // Difficulty filter
        if let Some(ref diff) = self.filter_difficulty {
            if &p.difficulty != diff {
                return false;
            }
        }

        // Search filter
        if !self.search_query.is_empty() {
            let query = self.search_query.to_lowercase();
            let matches_title = p.title.to_lowercase().contains(&query);
            let matches_id = p.frontend_id.to_string().contains(&query);
            return matches_title || matches_id;
        }

        true
    }

    fn get_filtered_problems(&self) -> Vec<&Problem> {
        self.problems
            .iter()
            .filter(|p| self.matches_filter(p))
            .collect()
    }

    async fn handle_key(&mut self, key: KeyCode) {
        match self.state {
            AppState::Browser => self.handle_browser_key(key).await,
            AppState::ProblemDetail => self.handle_problem_key(key).await,
            AppState::SubmissionResult => self.handle_submission_key(key),
            AppState::Submitting => {} // Ignore keys while submitting
            AppState::Dashboard => self.handle_dashboard_key(key),
        }
    }

    fn handle_dashboard_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') => {
                self.should_quit = true;
            }
            KeyCode::Char('b') | KeyCode::Esc => {
                self.state = AppState::Browser;
            }
            _ => {}
        }
    }

    fn handle_submission_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Char('b') | KeyCode::Esc => {
                self.state = AppState::ProblemDetail;
                self.submission_view = None;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                if let Some(ref mut view) = self.submission_view {
                    let content_height = view.max_scroll(20);
                    view.scroll_down(1, content_height);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if let Some(ref mut view) = self.submission_view {
                    view.scroll_up(1);
                }
            }
            _ => {}
        }
    }

    async fn handle_browser_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') if !self.is_searching => {
                self.should_quit = true;
            }
            KeyCode::Char('j') | KeyCode::Down if !self.is_searching => {
                self.next_item();
            }
            KeyCode::Char('k') | KeyCode::Up if !self.is_searching => {
                self.previous_item();
            }
            KeyCode::Char('/') if !self.is_searching => {
                self.is_searching = true;
                self.search_query.clear();
            }
            KeyCode::Esc if self.is_searching => {
                self.is_searching = false;
                self.search_query.clear();
                self.reset_selection();
            }
            KeyCode::Enter if self.is_searching => {
                self.is_searching = false;
                self.reset_selection();
            }
            KeyCode::Enter if !self.is_searching => {
                self.open_selected_problem().await;
            }
            KeyCode::Char(c) if self.is_searching => {
                self.search_query.push(c);
                self.reset_selection();
            }
            KeyCode::Backspace if self.is_searching => {
                self.search_query.pop();
                self.reset_selection();
            }
            KeyCode::Char('e') | KeyCode::Char('1') | KeyCode::Char('2') if !self.is_searching => {
                // Toggle difficulty filter
                self.filter_difficulty = match key {
                    KeyCode::Char('e') => Some("Easy".to_string()),
                    KeyCode::Char('1') => None,
                    KeyCode::Char('2') => Some("Medium".to_string()),
                    _ => None,
                };
                self.reset_selection();
            }
            KeyCode::Char('3') if !self.is_searching => {
                self.filter_difficulty = Some("Hard".to_string());
                self.reset_selection();
            }
            KeyCode::Char('d') if !self.is_searching => {
                self.dashboard = Some(Dashboard::new(self.problems.clone()));
                self.state = AppState::Dashboard;
            }
            _ => {}
        }
    }

    async fn handle_problem_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Char('b') | KeyCode::Esc => {
                self.state = AppState::Browser;
                self.current_problem = None;
                self.problem_view = None;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                if let Some(ref mut view) = self.problem_view {
                    let content_height = view.max_scroll(20); // Approximate visible height
                    view.scroll_down(1, content_height);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if let Some(ref mut view) = self.problem_view {
                    view.scroll_up(1);
                }
            }
            KeyCode::Char('o') => {
                if let Some(ref view) = self.problem_view {
                    let url = view.get_url();
                    let _ = open::that(&url);
                }
            }
            KeyCode::Char('y') => {
                // Copy URL to clipboard
                if let Some(ref view) = self.problem_view {
                    let url = view.get_url();
                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                        let _ = clipboard.set_text(url);
                    }
                }
            }
            KeyCode::Char('e') => {
                self.open_in_editor().await;
            }
            KeyCode::Char('t') => {
                // Run test cases - same as submit for LeetCode's API
                self.submit_code(false).await;
            }
            KeyCode::Char('s') => {
                // Submit code
                self.submit_code(true).await;
            }
            _ => {}
        }
    }

    async fn submit_code(&mut self, _is_submit: bool) {
        // Get current problem slug
        let problem_slug = if let Some(ref view) = self.problem_view {
            view.get_content().title_slug.clone()
        } else {
            return;
        };

        // Get config
        let config_manager = match ConfigManager::new() {
            Ok(cm) => cm,
            Err(_) => return,
        };

        let config = match config_manager.load_config() {
            Ok(c) => c,
            Err(_) => return,
        };

        // Get the problem ID and read solution file
        let content = if let Some(ref view) = self.problem_view {
            view.get_content()
        } else {
            return;
        };

        let solution_path = config_manager.solution_path(
            &content.question_id,
            &content.title_slug,
            &config.default_language,
        );

        let code = match std::fs::read_to_string(&solution_path) {
            Ok(code) => code,
            Err(_) => return,
        };

        // Show submitting state
        self.state = AppState::Submitting;

        // Submit code
        match self
            .client
            .submit_code(&problem_slug, &config.default_language, &code)
            .await
        {
            Ok(result) => {
                // Poll for submission details
                let mut attempts = 0;
                let max_attempts = 30;

                while attempts < max_attempts {
                    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

                    match self
                        .client
                        .get_submission_details(result.submission_id)
                        .await
                    {
                        Ok(details) => {
                            if details.status_code != "PENDING" && details.status_code != "QUEUED" {
                                self.submission_view = Some(SubmissionView::new(details));
                                self.state = AppState::SubmissionResult;
                                return;
                            }
                        }
                        Err(_) => break,
                    }

                    attempts += 1;
                }

                // Timeout - go back to problem view
                self.state = AppState::ProblemDetail;
            }
            Err(_) => {
                self.state = AppState::ProblemDetail;
            }
        }
    }

    async fn open_selected_problem(&mut self) {
        let filtered = self.get_filtered_problems();
        if let Some(index) = self.table_state.selected() {
            if let Some(problem) = filtered.get(index) {
                match self.client.get_problem_content(&problem.title_slug).await {
                    Ok(content) => {
                        self.problem_view = Some(ProblemView::new(content));
                        self.state = AppState::ProblemDetail;
                    }
                    Err(e) => {
                        eprintln!("Failed to load problem: {}", e);
                    }
                }
            }
        }
    }

    fn next_item(&mut self) {
        let filtered = self.get_filtered_problems();
        if filtered.is_empty() {
            return;
        }

        let i = match self.table_state.selected() {
            Some(i) => {
                if i >= filtered.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    fn previous_item(&mut self) {
        let filtered = self.get_filtered_problems();
        if filtered.is_empty() {
            return;
        }

        let i = match self.table_state.selected() {
            Some(i) => {
                if i == 0 {
                    filtered.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    fn reset_selection(&mut self) {
        if !self.get_filtered_problems().is_empty() {
            self.table_state.select(Some(0));
        } else {
            self.table_state.select(None);
        }
    }

    async fn open_in_editor(&mut self) {
        // Get the config to determine editor and language
        let config_manager = match ConfigManager::new() {
            Ok(cm) => cm,
            Err(e) => {
                eprintln!("Failed to load config: {}", e);
                return;
            }
        };

        let config = match config_manager.load_config() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to load config: {}", e);
                return;
            }
        };

        // Get the editor from env or config
        let editor = std::env::var("EDITOR")
            .ok()
            .or(config.editor)
            .unwrap_or_else(|| "vim".to_string());

        // Get the problem slug and ID from the problem view or current problem
        let (problem_id, problem_slug, lang) = if let Some(ref view) = self.problem_view {
            let content = view.get_content();
            (
                content.question_id.clone(),
                content.title_slug.clone(),
                config.default_language.clone(),
            )
        } else {
            // Get from browser selection
            let filtered = self.get_filtered_problems();
            if let Some(index) = self.table_state.selected() {
                if let Some(problem) = filtered.get(index) {
                    (
                        problem.frontend_id.to_string(),
                        problem.title_slug.clone(),
                        config.default_language.clone(),
                    )
                } else {
                    return;
                }
            } else {
                return;
            }
        };

        // Fetch editor data to get code stub if file doesn't exist
        let editor_data = match self.client.get_editor_data(&problem_slug).await {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Failed to fetch editor data: {}", e);
                return;
            }
        };

        // Get code stub for the selected language
        let code_stub = editor_data.get_code_snippet(&lang).map(|s| s.to_string());

        // Ensure solution file exists (create with stub if needed)
        let solution_path = match config_manager.ensure_solution_file(
            &problem_id,
            &problem_slug,
            &lang,
            code_stub.as_deref(),
        ) {
            Ok(path) => path,
            Err(e) => {
                eprintln!("Failed to ensure solution file: {}", e);
                return;
            }
        };

        // Restore terminal before launching editor
        let _ = disable_raw_mode();

        // Launch editor
        let status = Command::new(&editor).arg(&solution_path).status();

        // Restore TUI mode
        let _ = enable_raw_mode();

        match status {
            Ok(exit_status) if exit_status.success() => {}
            Ok(exit_status) => {
                eprintln!("Editor exited with status: {:?}", exit_status.code());
            }
            Err(e) => {
                eprintln!("Failed to launch editor '{}': {}", editor, e);
            }
        }
    }
}
