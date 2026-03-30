---
description: Execute a plan using Ralph loop — assembles spec + plan into a structured prompt
argument-hint: "spec slug (e.g. dashboard-auth)"
allowed-tools: Read, Write, Glob, Bash(date:*), Bash(ls:*), Bash(cat:*), Bash(npm test:*), Bash(npm run:*)
---

You are preparing to execute a plan using the Ralph loop technique. Your job is to read the spec and latest plan, assemble a precise prompt, and hand off to `/ralph-loop`. Always adhere to any rules specified in the CLAUDE.md file when responding.

User Input: `$ARGUMENTS`

## High Level Behavior

Your job is to:
- Find the spec and its latest plan
- Identify the backpressure mechanisms available in this project
- Assemble a structured Ralph prompt from the plan steps
- Update the session log with a "Ralph loop started" entry
- Output the assembled prompt and the exact `/ralph-loop` command to run

You do NOT start the loop yourself. You prepare everything and give the user the command to run.

## Step 1. Locate the spec and latest plan

Find `_specs/$ARGUMENTS.md`. If not found, list available specs and ask the user to pick one.

Then glob `_plans/$ARGUMENTS/*.md` and select the latest plan by number. Read both files fully — you need the spec requirements and the plan steps.

## Step 2. Check the session log for prior progress

Read `_sessions/$ARGUMENTS.md`. If there are previous commits logged against this plan, identify which plan steps are already complete. The Ralph prompt should only cover remaining steps.

If the plan was partially executed before, note which steps to skip.

## Step 3. Detect backpressure

Scan the project to identify available backpressure mechanisms. Check for:

- **Test runner**: Does `package.json` have a test script? Is there a `pytest.ini`, `Cargo.toml` with test config, `Makefile` with test target?
- **Type checker**: Is there `tsconfig.json`, `mypy.ini`, `pyrightconfig.json`?
- **Linter**: Is there `.eslintrc`, `ruff.toml`, `.flake8`, `clippy`?
- **Build**: Can the project be built? `npm run build`, `cargo build`, `go build`?

List what you find. These become the "run after each step" commands in the Ralph prompt.

If no backpressure mechanisms exist, warn the user:

```
⚠ No tests, linter, or build found. Ralph works best with backpressure.
Consider adding tests before running the loop.
Proceed anyway? (Ralph will rely on max-iterations as the only safety net)
```

## Step 4. Assemble the Ralph prompt

Build a prompt file at `_ralph/$ARGUMENTS.md` using this structure:

```markdown
# Task: <spec title>

## Context
<Brief context from the spec — what and why>

## Plan
<The current plan number and approach summary>

## Steps to implement
<Remaining plan steps, numbered. For each step include:>
1. **<Step title>** — <What to do. Which files to create/modify.>
   Spec requirement: <which requirement this addresses>

## Backpressure — run after EVERY step
After implementing each step, run these commands and fix any failures
before moving to the next step:

<list of detected backpressure commands, e.g.:>
- `npm test` — all tests must pass
- `npx tsc --noEmit` — no type errors
- `npx eslint . --max-warnings 0` — no lint warnings

## Completion criteria
All of the following must be true:
- All steps above are implemented
- All backpressure checks pass with zero errors
- No placeholder or stub implementations — full implementations only
<add any spec-specific acceptance criteria>

## Progress tracking
After completing each step:
1. Commit with message: `[<spec_slug>] step N: <description>`
2. Append to `_sessions/<spec_slug>.md`:
   `## Commit (<timestamp>) — step N: <description>`

## If stuck
After 10 iterations on the same step:
- Document what is blocking progress in `_sessions/<spec_slug>.md`
- List what was attempted
- Suggest alternative approaches
- Output <promise>BLOCKED</promise>

When ALL steps are complete and ALL checks pass:
Output <promise>COMPLETE</promise>
```

## Step 5. Determine loop parameters

Based on the number of remaining steps and complexity:

- **Simple** (1-3 steps, clear requirements): `--max-iterations 15`
- **Medium** (4-6 steps, some ambiguity): `--max-iterations 25`
- **Complex** (7+ steps, or refactor/bugfix): `--max-iterations 40`

## Step 6. Update the session log

Append to `_sessions/$ARGUMENTS.md`:

```markdown
## Ralph loop started (<YYYY-MM-DD HH:MM>)

Plan: <plan number>
Steps remaining: <list of step numbers>
Backpressure: <list of check commands>
Max iterations: <N>
Prompt file: _ralph/<spec_slug>.md
```

## Step 7. Final output

Show the user:

```
Ralph prompt assembled.

Spec: _specs/<spec_slug>.md
Plan: _plans/<spec_slug>/<latest_plan>.md
Prompt: _ralph/<spec_slug>.md
Backpressure: <test command>, <type check>, <lint>
Max iterations: <N>

Review the prompt at _ralph/<spec_slug>.md then run:

/ralph-loop:ralph-loop "<prompt summary>" --max-iterations <N> --completion-promise "COMPLETE"

Or for the full prompt from file:

cat _ralph/<spec_slug>.md | claude --print | /ralph-loop:ralph-loop --max-iterations <N> --completion-promise "COMPLETE"
```

Tell the user to review the prompt file before running. Ralph is autonomous — once it starts, it runs until completion or max iterations.
