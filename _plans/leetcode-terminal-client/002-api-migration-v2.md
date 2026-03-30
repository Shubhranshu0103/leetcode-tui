---
spec: leetcode-terminal-client
spec_title: Leetcode Terminal Client
plan: "002"
supersedes: "001"
revision_reason: Bug found - LeetCode removed problemsetQuestionList query from GraphQL schema
carries_forward: All TUI layer code (browser, detail view, editing, submit, dashboard) remains valid. Only API query needs updating.
created: "2026-03-31"
status: draft
---

# Plan 002: API Migration to V2

## Approach

LeetCode has deprecated the `problemsetQuestionList` query and replaced it with `problemsetQuestionListV2`. The V2 query has a different schema that uses a `categorySlug` parameter and returns data through a different path.

Instead of querying directly for questions, V2 uses:
- `categorySlug: "all-code-essentials"` to get the full problem set
- Returns data through `problemsetQuestionListV2.questions.data`

All other queries (`questionContent`, `questionEditorData`, `submitCode`, `submissionDetails`, `userProfileQuestions`) appear to still work. Only the problem list query needs migration.

## Steps

1. **Migrate to problemsetQuestionListV2** — Update `get_problem_list` in `src/api/mod.rs` to use the V2 query. Change the GraphQL query string, variables (add categorySlug), and response parsing to handle the new data structure. Update the deserialization types to match V2's nested structure.

2. **Update integration tests** — Run `cargo test` to verify the V2 query works against the live API. Fix any remaining issues with other queries if they also changed.

3. **End-to-end validation** — Run the full application, authenticate, and verify problem browser loads correctly.

## Dependencies

- Valid LeetCode session credentials for testing

## Risks

1. **Other queries may also break** — LeetCode may have changed more than just the problem list query. The integration tests will reveal this.
2. **V2 schema differences** — The V2 query may have different field names or structure beyond what's obvious from the error message.
3. **Rate limiting during testing** — Multiple test runs may trigger rate limiting.

## Validation

- `cargo test` passes with valid credentials
- Problem browser loads and displays problems
- Can navigate to problem detail view
- Dashboard shows progress data
