# leetcode-tui — Spec

## What Is This

A terminal-based LeetCode client. Browse problems, read descriptions, submit solutions, and track progress — all without leaving the terminal.

## Stack

- **Language:** Rust
- **TUI framework:** ratatui + crossterm
- **HTTP:** reqwest (async)
- **Async runtime:** tokio
- **Serialization:** serde / serde_json
- **Config/state persistence:** serde + JSON files in `~/.config/leetcode-tui/`
- **Keymap style:** Vim-like (j/k navigation, Enter to select, Esc to go back, `/` to search)

## LeetCode API

No official public API. Use the undocumented GraphQL endpoint at `https://leetcode.com/graphql`.

### Authentication

- Session cookie + CSRF token (user copies from browser dev tools)
- Stored in `~/.config/leetcode-tui/session.json`
- Command: `leetcode-tui auth` to set credentials interactively

### Key Queries to Implement

| Query                  | Purpose                              |
| ---------------------- | ------------------------------------ |
| `problemsetQuestionList` | List problems with filters          |
| `questionContent`       | Problem description (HTML → rendered)|
| `questionEditorData`    | Code stubs per language              |
| `submitCode`            | Submit a solution                    |
| `submissionDetails`     | Get submission result/status         |
| `userProfileQuestions`   | User's solved/attempted stats       |

### API Spike (Do First)

Before building any TUI, validate that these queries work with current LeetCode GraphQL schema. The schema is undocumented and can change without notice. Write integration tests for each query.

## Features — v1 (MVP)

### 1. Problem Browser

- Paginated list of problems
- Columns: #, Title, Difficulty, Acceptance %, Status (solved/attempted/unsolved)
- Filter by: difficulty (Easy/Medium/Hard), status, tag/topic
- Search by title or number (`/` to activate)
- Sort by: number, difficulty, acceptance

### 2. Problem View

- Render problem description in terminal (convert HTML to styled terminal text — use `html2text` or similar crate)
- Show: title, difficulty badge, tags, constraints, examples
- Keybind to open in browser as fallback (`o`)
- Keybind to copy problem URL to clipboard (`y`)

### 3. Code Editing

- Do NOT build an in-terminal editor. Instead:
  - `e` opens the solution file in `$EDITOR` (nvim, vim, etc.)
  - Solution files stored at `~/.config/leetcode-tui/solutions/{problem_id}/{problem_slug}.{ext}`
  - Auto-populate with the code stub from LeetCode on first open
- Language selection: configurable default in config, overridable per problem

### 4. Submit & Test

- `t` to run against example test cases
- `s` to submit
- Poll for result, show: status, runtime, memory, percentile
- Show compilation/runtime errors inline

### 5. Progress Dashboard

- Total solved: Easy / Medium / Hard
- Recent submissions list
- Streak counter (days with at least one AC)
- Simple bar chart of difficulty distribution (ratatui widgets)

### 6. Session & Config

- Config file at `~/.config/leetcode-tui/config.json`:
  - `default_language`: string (e.g. "python3", "rust", "cpp")
  - `editor`: string (defaults to `$EDITOR`)
  - `theme`: "dark" | "light" (maps to ratatui color palette)
- Session persistence: last viewed problem, filter state, scroll position

## Features — v2 (Stretch / Post-Ship)

- Spaced repetition: tag problems for review, schedule resurfacing
- Daily challenge highlight
- Contest mode: upcoming/active contests, register, submit
- Notes per problem (stored locally as markdown)
- Heatmap calendar (GitHub-style contribution graph)
- Offline problem cache
- Tag-based study plans (e.g. "Blind 75", "Neetcode 150")

## Architecture

```
src/
├── main.rs              # Entry point, app init, event loop
├── app.rs               # App state, navigation, mode management
├── api/
│   ├── mod.rs
│   ├── client.rs        # HTTP client, auth, cookie management
│   ├── queries.rs       # GraphQL query strings
│   └── types.rs         # Response deserialization types
├── ui/
│   ├── mod.rs
│   ├── problem_list.rs  # Problem browser view
│   ├── problem_view.rs  # Problem description view
│   ├── submit_view.rs   # Submission results view
│   ├── dashboard.rs     # Progress dashboard view
│   └── widgets.rs       # Reusable styled widgets
├── state/
│   ├── mod.rs
│   ├── config.rs        # Config loading/saving
│   ├── session.rs       # Auth + session persistence
│   └── solutions.rs     # Solution file management
└── utils/
    ├── mod.rs
    ├── html.rs           # HTML-to-terminal rendering
    └── keybinds.rs       # Keymap definitions
```

## Keybindings Summary

| Key       | Context        | Action                     |
| --------- | -------------- | -------------------------- |
| `j` / `k` | Lists          | Navigate up/down           |
| `Enter`   | Problem list   | Open problem               |
| `Esc`     | Any            | Go back / close overlay    |
| `/`       | Problem list   | Search                     |
| `e`       | Problem view   | Open in $EDITOR            |
| `t`       | Problem view   | Run test cases             |
| `s`       | Problem view   | Submit solution            |
| `o`       | Problem view   | Open in browser            |
| `y`       | Problem view   | Copy URL to clipboard      |
| `d`       | Global         | Go to dashboard            |
| `1-3`     | Problem list   | Filter: Easy/Medium/Hard   |
| `?`       | Global         | Show help / keybind cheat sheet |
| `q`       | Global         | Quit                       |

## Build Plan (for Claude Code sessions)

### Session 1: API Spike
- Set up Rust project with dependencies
- Implement GraphQL client with auth
- Validate all key queries against live LeetCode
- Write integration tests

### Session 2: Core TUI Shell
- App state machine (modes: ProblemList, ProblemView, Dashboard)
- Event loop with crossterm
- Problem list view with mock data
- Navigation keybindings

### Session 3: Wire API → UI
- Connect problem list to live API (paginated fetch)
- Problem view with HTML rendering
- Filter and search

### Session 4: Submit Flow
- Solution file management (create, open in $EDITOR)
- Test and submit endpoints
- Result polling and display

### Session 5: Dashboard & Polish
- Progress dashboard view
- Config and session persistence
- Error handling polish
- README with install instructions + demo GIF

## Non-Goals (v1)

- No built-in code editor (delegate to $EDITOR)
- No LeetCode premium features
- No Windows support in v1 (Linux/macOS only)
- No contest integration in v1
