# Task: Leetcode Terminal Client

## Context

A fully functional terminal-based LeetCode client built in Rust with ratatui. Users can browse problems, read descriptions, edit solutions in their `$EDITOR`, submit code, and track progress — all without leaving the terminal.

LeetCode exposes an undocumented GraphQL endpoint at `https://leetcode.com/graphql` that authenticates via session cookies. This is a greenfield Rust project.

## Plan

Plan 001: API-first development with layered architecture. Build and validate GraphQL client before TUI work.

## Steps to implement

1. **Project scaffold** — Initialize Cargo workspace with crate structure. Add dependencies: ratatui, crossterm, reqwest, tokio, serde, serde_json, anyhow, thiserror, directories. Creates `leetcode-tui` binary crate and internal modules.
   Spec requirement: Technical Stack, Configuration (file paths)

2. **Configuration and auth system** — Implement config storage at `~/.config/leetcode-tui/config.json` and session at `~/.config/leetcode-tui/session.json`. Add `leetcode-tui auth` CLI command to interactively set credentials (session cookie + CSRF token). Add validation that credentials exist before TUI starts.
   Spec requirement: API Layer (auth), Configuration

3. **GraphQL API client with integration tests** — Build reqwest-based client for `leetcode.com/graphql`. Implement queries: `problemsetQuestionList`, `questionContent`, `questionEditorData`, `submitCode`, `submissionDetails`, `userProfileQuestions`. Add integration tests that validate against live API (skipped in CI). **Must complete before TUI work begins** per spec requirement.
   Spec requirement: API Layer

4. **Problem browser TUI** — Build paginated problem list with ratatui. Columns: number, title, difficulty, acceptance %, status. Implement filtering by difficulty/status, search by title/number (activated with `/`), sorting. Vim-style navigation: j/k to move, Enter to select, q to quit. State persistence for last viewed problem and filter state.
   Spec requirement: Problem Browser

5. **Problem detail view** — Render problem HTML description using `html2text` crate. Display title with difficulty badge, tags, constraints, examples. Keybindings: `o` opens problem in browser, `y` copies URL to clipboard, `e` opens solution file, Esc returns to browser.
   Spec requirement: Problem View

6. **Code editing integration** — Solution files stored at `~/.config/leetcode-tui/solutions/{problem_id}/{problem_slug}.{ext}`. On first open, fetch code stub from LeetCode via `questionEditorData` and populate file. Launch `$EDITOR` via std::process::Command, block until editor closes, return to TUI. Configurable default language with per-problem override.
   Spec requirement: Code Editing

7. **Submit and test flow** — Keybindings: `t` runs example test cases, `s` submits. Both actions send code via `submitCode` mutation and poll `submissionDetails` until complete. Display results: status (AC/WA/TLE/etc), runtime, memory, percentile. Show compilation/runtime errors inline in a popup or split pane.
   Spec requirement: Submit & Test

8. **Progress dashboard** — Add dashboard view accessible from browser via keybinding. Show: total solved by difficulty (Easy/Medium/Hard bar chart using ratatui widgets), recent submissions list, streak counter. Fetch data via `userProfileQuestions` query.
   Spec requirement: Progress Dashboard

## Backpressure — run after EVERY step

After implementing each step, run these commands and fix any failures before moving to the next step:

- `cargo build` — must compile with zero errors
- `cargo test` — all tests must pass (unit and integration)
- `cargo clippy -- -D warnings` — no lint warnings
- `cargo fmt -- --check` — code must be formatted

Note: For step 3, integration tests may fail against live API without valid credentials. This is expected in CI, but locally they should work with valid session credentials.

## Completion criteria

All of the following must be true:
- All steps above are implemented
- All backpressure checks pass with zero errors
- No placeholder or stub implementations — full implementations only
- The binary can be built and run: `cargo run -- auth` should work
- API client can fetch problem list and display a problem's content
- TUI allows browsing problems, viewing details, and basic navigation

## Progress tracking

After completing each step:
1. Commit with message: `[leetcode-terminal-client] step N: <description>`
2. Append to `_sessions/leetcode-terminal-client.md`:
   `## Commit (<timestamp>) — step N: <description>`

## If stuck

After 10 iterations on the same step:
- Document what is blocking progress in `_sessions/leetcode-terminal-client.md`
- List what was attempted
- Suggest alternative approaches
- Output <promise>BLOCKED</promise>

When ALL steps are complete and ALL checks pass:
Output <promise>COMPLETE</promise>
