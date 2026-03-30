---
spec: leetcode-terminal-client
spec_title: Leetcode Terminal Client
plan: "001"
supersedes: null
revision_reason: null
carries_forward: null
created: "2026-03-30"
status: draft
---

# Plan 001: Initial Implementation

## Approach

API-first development with layered architecture. Build the GraphQL client and validate LeetCode's API with integration tests before any TUI work. This de-risks the core assumption that the undocumented API supports all required queries.

Architecture layers:
- `api`: GraphQL client, authentication, request/response types
- `models`: Domain types (Problem, Submission, etc.)
- `storage`: Config and session persistence
- `tui`: ratatui components (browser, viewer, dashboard)

## Steps

1. **Project scaffold** — Initialize Cargo workspace with crate structure. Add dependencies: ratatui, crossterm, reqwest, tokio, serde, serde_json, anyhow, thiserror, directories. Creates `leetcode-tui` binary crate and internal modules.

2. **Configuration and auth system** — Implement config storage at `~/.config/leetcode-tui/config.json` and session at `~/.config/leetcode-tui/session.json`. Add `leetcode-tui auth` CLI command to interactively set credentials (session cookie + CSRF token). Add validation that credentials exist before TUI starts.

3. **GraphQL API client with integration tests** — Build reqwest-based client for `leetcode.com/graphql`. Implement queries: `problemsetQuestionList`, `questionContent`, `questionEditorData`, `submitCode`, `submissionDetails`, `userProfileQuestions`. Add integration tests that validate against live API (skipped in CI). **Must complete before TUI work begins** per spec requirement.

4. **Problem browser TUI** — Build paginated problem list with ratatui. Columns: number, title, difficulty, acceptance %, status. Implement filtering by difficulty/status, search by title/number (activated with `/`), sorting. Vim-style navigation: j/k to move, Enter to select, q to quit. State persistence for last viewed problem and filter state.

5. **Problem detail view** — Render problem HTML description using `html2text` crate. Display title with difficulty badge, tags, constraints, examples. Keybindings: `o` opens problem in browser, `y` copies URL to clipboard, `e` opens solution file, Esc returns to browser.

6. **Code editing integration** — Solution files stored at `~/.config/leetcode-tui/solutions/{problem_id}/{problem_slug}.{ext}`. On first open, fetch code stub from LeetCode via `questionEditorData` and populate file. Launch `$EDITOR` via std::process::Command, block until editor closes, return to TUI. Configurable default language with per-problem override.

7. **Submit and test flow** — Keybindings: `t` runs example test cases, `s` submits. Both actions send code via `submitCode` mutation and poll `submissionDetails` until complete. Display results: status (AC/WA/TLE/etc), runtime, memory, percentile. Show compilation/runtime errors inline in a popup or split pane.

8. **Progress dashboard** — Add dashboard view accessible from browser via keybinding. Show: total solved by difficulty (Easy/Medium/Hard bar chart using ratatui widgets), recent submissions list, streak counter. Fetch data via `userProfileQuestions` query.

## Dependencies

- LeetCode GraphQL endpoint (undocumented, validated in step 3)
- External crates: ratatui, crossterm, reqwest, tokio, serde, serde_json, anyhow, thiserror, directories, html2text, arboard (clipboard), webbrowser

## Risks

1. **API changes**: LeetCode's GraphQL schema is undocumented. Integration tests in step 3 must validate all required queries. If queries are missing, this plan needs revision.
2. **Rate limiting**: Aggressive rate limiting may require backoff/retry logic. Monitor during API spike.
3. **HTML rendering complexity**: `html2text` may not handle LeetCode's HTML well. Fallback to simplified rendering if needed.
4. **Editor integration**: Some editors (e.g., tmux with specific configs) may not suspend/restore TUI correctly. Test common editors (vim, nvim, emacs, code).

## Validation

- All API queries return expected data (validated by integration tests in step 3)
- Can authenticate and browse problems without browser
- Can open, edit, and submit solutions for a problem
- Dashboard shows accurate progress metrics
- Session persists: last viewed problem, filters, scroll position survive restart
