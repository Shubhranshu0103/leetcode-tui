# Session Logging Rules

## When working on any spec, maintain its session log

Every spec has a session log at `_sessions/<spec-slug>.md`. This file is your
persistent memory across context clears. Treat it as your notebook.

### When to append to the session log

1. **After creating or revising a plan** — summarize the approach and why it
   was chosen. If revising, explain what changed and why.

2. **Before a context clear** — write a "checkpoint" entry:
   - What has been completed so far
   - What is in progress (partially done work)
   - What is pending (not yet started)
   - Any decisions or discoveries made during this session
   - The current plan number and step you are on

3. **After each commit** — one line entry:
   - Commit description
   - Which plan step this addresses
   - Which spec requirement it satisfies

4. **When a plan is abandoned or revised** — explain:
   - Why the plan did not work
   - What was learned
   - What commits from the old plan are still valid
   - What needs to be reverted or changed

### When resuming after a context clear

Before doing any work, read these files in order:
1. `_specs/<spec-slug>.md` — to understand what you are building
2. `_sessions/<spec-slug>.md` — to understand where you left off
3. The latest plan in `_plans/<spec-slug>/` — to know your current approach

### Session log entry format

```markdown
## <Event type> (<YYYY-MM-DD HH:MM>)

<Content>
```

Event types: `Plan created`, `Plan revised`, `Checkpoint`, `Commit`,
`Plan abandoned`, `Bug discovered`, `Decision`, `Question resolved`,
`Ralph loop started`, `Ralph loop completed`, `Ralph loop blocked`

### Rules

- Always append, never edit previous entries
- Keep entries concise — a few lines, not paragraphs
- Timestamp every entry
- If you discover a bug or make a decision that affects the plan, log it
  immediately, do not wait until the next natural checkpoint
- The session log is for your own use across context clears. Write it
  the way you would want to read it when resuming cold

## Ralph loop execution

When executing a plan via `/ralph`, the loop runs autonomously. During
a Ralph loop, follow these additional rules:

### Commit discipline

Each plan step gets its own commit with this message format:
`[<spec-slug>] step <N>: <short description>`

This makes it easy to trace which commits belong to which plan step
and allows reverting individual steps cleanly.

### Backpressure first

After implementing each step, run ALL backpressure checks (tests, types,
lint, build) before moving to the next step. Fix failures in the current
step before proceeding. Do not accumulate broken steps.

### Progress logging during Ralph

After each successful step (backpressure passes + committed), append
to the session log:

```
## Commit (<YYYY-MM-DD HH:MM>) — step N: <description>
```

### When Ralph completes

After outputting the completion promise, append:

```
## Ralph loop completed (<YYYY-MM-DD HH:MM>)

Plan: <plan number>
Steps completed: <list>
Total commits: <N>
All backpressure passing: yes/no
```

### When Ralph gets stuck

If blocked after multiple iterations on the same step, append:

```
## Ralph loop blocked (<YYYY-MM-DD HH:MM>)

Blocked on: step <N> — <description>
Attempts: <N iterations spent>
Tried: <what approaches were attempted>
Suggestion: <what might unblock this>
```

Then output the blocked promise so the loop exits. The user can review
the session log, make a decision, and either revise the plan with `/plan`
or resume with `/ralph`.

## File structure

```
_specs/<slug>.md                    Spec: what and why
_plans/<slug>/001-initial.md        Plans: how (versioned)
_plans/<slug>/002-<revision>.md
_sessions/<slug>.md                 Session log: running narrative
_ralph/<slug>.md                    Assembled Ralph prompt (generated)
```

## Spec relationships

Specs can reference each other in their front matter using:

- `depends-on` — cannot start until the other spec is complete
- `caused-by` — the other spec introduced this problem
- `extends` — builds on top of the other spec
- `child-of` — broken out of a larger spec
- `related-to` — loose connection for context

When you discover a relationship during work (e.g. you find a bug caused
by another spec), add it to the current spec's front matter AND log the
discovery in the session log.
