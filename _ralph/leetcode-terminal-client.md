# Task: LeetCode Terminal Client - API Migration to V2

## Context

A terminal-based LeetCode client built with Rust and ratatui. The application allows users to browse, solve, and submit LeetCode problems directly from the terminal using an unofficial GraphQL API integration.

**Current Issue**: LeetCode deprecated the `problemsetQuestionList` query and replaced it with `problemsetQuestionListV2`. The application currently fails with error 400 Bad Request because it still uses the old V1 query. The problem browser cannot load, making the application non-functional.

## Plan

Plan 002: API Migration to V2 (supersedes Plan 001)
Approach: Migrate the `get_problem_list` function from V1 to V2 GraphQL query. V2 uses `categorySlug: "all-code-essentials"` and returns data through `problemsetQuestionListV2.questions.data`. All other queries appear to still work.

## Steps to implement

1. **Migrate to problemsetQuestionListV2** — Update `get_problem_list` in `src/api/mod.rs` to use the V2 query.
   - Change the GraphQL query string from `problemsetQuestionList` to `problemsetQuestionListV2`
   - Add `categorySlug` parameter with value `"all-code-essentials"`
   - Update variables to include `categorySlug`
   - Update response parsing to handle the new nested data structure (`problemsetQuestionListV2.questions.data`)
   - Update deserialization types (`ProblemSetQuestionListData`, `ProblemSetQuestionList`) to match V2 schema
   - Ensure the `Problem` struct fields still deserialize correctly
   - Spec requirement: API Layer - GraphQL client that authenticates and fetches problem list

2. **Update integration tests** — Run `cargo test` to verify the V2 query works against the live API.
   - Verify `test_get_problem_list` passes with valid credentials
   - Check if other queries (`questionContent`, `questionEditorData`, etc.) still work
   - Fix any additional issues if LeetCode changed other queries
   - Spec requirement: API Layer - Integration tests that validate against live API

3. **End-to-end validation** — Run the full application and verify it works.
   - Run `cargo run -- auth` to verify auth still works (if needed)
   - Run `cargo run` and verify problem browser loads correctly
   - Test navigating to a problem detail view
   - Test dashboard view with 'd' keybinding
   - Spec requirement: All requirements (Problem Browser, Problem View, Dashboard)

## Backpressure — run after EVERY step

After implementing each step, run these commands and fix any failures before moving to the next step:

- `cargo build` — must compile without errors
- `cargo test` — all tests must pass (integration tests require valid LeetCode credentials; they skip gracefully if not available)
- `cargo clippy -- -D warnings` — no lint warnings
- `cargo fmt -- --check` — code must be formatted correctly

## Completion criteria

All of the following must be true:
- All 3 steps above are implemented
- All backpressure checks pass with zero errors
- `problemsetQuestionListV2` query returns valid problem data
- Problem browser displays the list of problems correctly
- Can navigate to problem detail view
- Dashboard shows progress data
- No placeholder or stub implementations — full implementations only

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
