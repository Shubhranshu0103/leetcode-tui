# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A terminal-based LeetCode client built with Rust and ratatui. Browse, solve, and submit LeetCode problems directly from the terminal using an unofficial GraphQL API integration.

## Common Commands

```bash
# Build the project
cargo build

# Run in development (requires auth first)
cargo run -- auth        # Authenticate with LeetCode
cargo run                # Start the TUI

# Run tests
cargo test

# Run a single test
cargo test test_get_problem_list

# Lint and format
cargo clippy -- -D warnings
cargo fmt
cargo fmt -- --check

# Full backpressure check (used by Ralph loop)
cargo build && cargo test && cargo clippy -- -D warnings && cargo fmt -- --check
```

## Architecture

### Entry Point (`src/main.rs`)
Uses clap for CLI parsing with two paths:
- `leetcode-tui auth` — Interactive prompt to set LEETCODE_SESSION and csrftoken cookies
- `leetcode-tui` — Launches the TUI (requires authentication)

### API Layer (`src/api/`)
GraphQL client using reqwest with cookie-based authentication:

- **`mod.rs`** — Six core queries: `GetProblemList`, `GetProblemContent`, `GetEditorData`, `SubmitCode`, `CheckSubmission`, `GetUserProgress`
- **`tests.rs`** — Integration tests that hit live LeetCode API (requires valid session)

Authentication: Sets `LEETCODE_SESSION` cookie and `x-csrftoken` header on each request.

### Configuration (`src/config/`)
Manages persistent state in platform-specific data directories:

- `Config` — User preferences (default_language, editor, theme)
- `Session` — Authentication credentials (session_cookie, csrf_token)
- `ConfigManager` — File I/O for config/session JSON and solution file management

Solutions are stored at `~/.local/share/leetcode-tui/solutions/<problem_id>/<problem_slug>.<ext>` (Linux) or equivalent platform paths.

### TUI Layer (`src/tui/`)
Ratatui-based interface with four app states (`AppState` enum):

| State | Purpose |
|-------|---------|
| `ProblemList` | Browse/search problems with pagination |
| `ProblemDetail` | View problem description, examples, constraints |
| `SubmissionStatus` | Poll and display submission results |
| `Dashboard` | Progress statistics with bar charts |

**Key Files:**
- `mod.rs` — Main app loop, event handling, state machine
- `problem_view.rs` — HTML-to-text rendering, code syntax highlighting
- `submission_view.rs` — Submission polling and status display
- `dashboard.rs` — Progress visualization with tui-rs charts

**Keybindings (vim-style):**
- `j/k` — Navigate up/down
- `Enter` — Select problem
- `/` — Search/filter
- `d` — Dashboard
- `e` — Open solution in editor
- `t` — Test code
- `s` — Submit solution
- `q` — Quit

## Development Workflow

This project uses the Claude Workflow framework. See @.claude/rules/session-workflow.md for session logging and workflow rules.

### Workflow Commands

- `/spec <slug>` — Create a new spec with git branch
- `/plan <slug>` — Save a versioned implementation plan
- `/ralph <slug>` — Assemble spec+plan into Ralph prompt for autonomous execution

### Directory Structure for Workflow

```
_specs/<slug>.md              # What and why
_plans/<slug>/001-initial.md  # How (versioned)
_sessions/<slug>.md           # Running session log
_ralph/<slug>.md              # Generated Ralph prompt
```

## Authentication

LeetCode uses session-based auth. The TUI requires valid cookies from a browser:

1. Log in to https://leetcode.com
2. DevTools → Application/Storage → Cookies
3. Copy `LEETCODE_SESSION` and `csrftoken` values
4. Run `cargo run -- auth` and paste them

Credentials are stored in `~/.local/share/leetcode-tui/session.json` (platform-specific path).
