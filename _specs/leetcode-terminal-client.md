---
title: Leetcode Terminal Client
slug: leetcode-terminal-client
type: feature
branch: claude/feature/leetcode-terminal-client
created: 2026-03-30
status: draft
related: []
session: _sessions/leetcode-terminal-client.md
---

# Leetcode Terminal Client

## Context

LeetCode is the dominant platform for coding interview prep, but its web interface requires context-switching away from the terminal. Developers who live in the terminal (vim/neovim users, CLI-first workflows) lose flow when they have to switch to a browser to browse problems, read descriptions, and submit solutions.

There is no official LeetCode API or first-party CLI tool. However, LeetCode exposes an undocumented GraphQL endpoint at `https://leetcode.com/graphql` that can be used with session cookies.

## Goal

A fully functional terminal-based LeetCode client built in Rust with ratatui. Users can browse problems, read descriptions, edit solutions in their `$EDITOR`, submit code, and track progress — all without leaving the terminal.

## Requirements

### API Layer
- GraphQL client that authenticates via session cookie + CSRF token copied from browser dev tools
- Credentials stored in `~/.config/leetcode-tui/session.json`
- Interactive `leetcode-tui auth` command to set credentials
- Support these queries: `problemsetQuestionList`, `questionContent`, `questionEditorData`, `submitCode`, `submissionDetails`, `userProfileQuestions`
- API spike with integration tests must be done before any TUI work begins

### Problem Browser
- Paginated list with columns: number, title, difficulty, acceptance %, status (solved/attempted/unsolved)
- Filter by difficulty, status, and tag/topic
- Search by title or number (activated with `/`)
- Sort by number, difficulty, or acceptance rate
- Vim-style navigation (j/k, Enter to select, Esc to go back)

### Problem View
- Render problem HTML description as styled terminal text
- Display title, difficulty badge, tags, constraints, and examples
- `o` to open in browser, `y` to copy URL to clipboard

### Code Editing
- `e` opens solution file in `$EDITOR`
- Solution files at `~/.config/leetcode-tui/solutions/{problem_id}/{problem_slug}.{ext}`
- Auto-populate with LeetCode code stub on first open
- Configurable default language, overridable per problem

### Submit & Test
- `t` to run example test cases, `s` to submit
- Poll for results and display: status, runtime, memory, percentile
- Show compilation and runtime errors inline

### Progress Dashboard
- Total solved breakdown by difficulty (Easy/Medium/Hard)
- Recent submissions list
- Streak counter (consecutive days with at least one AC)
- Bar chart of difficulty distribution using ratatui widgets

### Configuration
- Config at `~/.config/leetcode-tui/config.json` with: `default_language`, `editor`, `theme`
- Session persistence: last viewed problem, filter state, scroll position

### Technical Stack
- Rust with ratatui + crossterm for TUI
- reqwest (async) + tokio for HTTP
- serde/serde_json for serialization
- Linux and macOS support (no Windows in v1)

## Out of Scope

- Built-in code editor (delegate to `$EDITOR`)
- LeetCode premium features
- Windows support
- Contest integration
- Spaced repetition, daily challenge, heatmap calendar
- Offline problem cache
- Study plan presets (Blind 75, Neetcode 150)
- Notes per problem

## Open Questions

- Does LeetCode's GraphQL schema still expose all the required queries? The API spike must validate this before committing to the architecture.
- What is the best Rust crate for converting HTML to styled terminal text? Candidates: `html2text`, custom parser with `scraper`.
- How aggressively does LeetCode rate-limit unauthenticated or automated requests? May need backoff/retry logic.
