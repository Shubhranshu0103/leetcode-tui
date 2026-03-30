---
description: Create a spec file and branch from a short idea
argument-hint: "Short description of the work"
allowed-tools: Read, Write, Glob, Bash(git switch:*), Bash(git status:*), Bash(git branch:*), Bash(git checkout:*), Bash(date:*)
---

You are helping to spin up a new spec for this application from a short idea provided in the user input below. Always adhere to any rules specified in the CLAUDE.md file when responding.

User Input: `$ARGUMENTS`

## High Level Behavior

Your job is to turn the user input above into:
- A spec type classification
- A human-friendly title in Title Case
- A git-safe slug in kebab-case
- A git branch based on the slug and type
- A detailed markdown spec file under `_specs/`
- An empty session log under `_sessions/`

Then save everything to disk and print a short summary.

## Step 1. Check the current branch

Check the current git branch. Abort if there are any uncommitted, unstaged, or staged changes in the working directory. Ask the user to commit or stash the changes. DO NOT PROCEED FURTHER.

## Step 2. Classify the spec type

Infer the type from the user input. Ask the user to confirm if ambiguous.

- `feature` — new functionality, capability, or user-facing behavior
- `bugfix` — something is broken, incorrect, or behaving unexpectedly
- `refactor` — restructuring code without changing external behavior
- `docs` — documentation, guides, inline comments, READMEs
- `chore` — dependency updates, config changes, CI/CD, tooling

## Step 3. Parse the arguments

From `$ARGUMENTS` extract:

1. `spec_title`
   - A short, human-readable title in Title Case.
   - Example: "Card Component for Dashboard Stats"

2. `spec_slug`
   - A git-safe slug.
   - Rules:
     - Lowercase
     - Kebab-case
     - Only `a-z`, `0-9`, and `-`
     - Replace spaces and punctuation with `-`
     - Collapse multiple `-` into one
     - Trim `-` from start and end
     - Maximum length 40 characters
   - Example: `card-component-dashboard`

3. `branch_name`
   - Format: `claude/<type>/<spec_slug>`
   - Examples:
     - `claude/feature/dashboard-auth`
     - `claude/bugfix/fix-token-expiry`
     - `claude/refactor/extract-auth-middleware`
     - `claude/docs/api-session-guide`
     - `claude/chore/upgrade-redis-client`

If you cannot infer a sensible title and slug, ask the user to clarify instead of guessing.

## Step 4. Check for related specs

Glob `_specs/*.md` and scan their front matter. If any existing spec seems related to the current work, ask the user if they want to link them. Suggest a relationship type:

- `depends-on: <slug>` — this work cannot start until that spec is complete
- `caused-by: <slug>` — that spec introduced the problem this spec addresses
- `extends: <slug>` — this builds on top of that spec's work
- `child-of: <slug>` — this is a smaller piece broken out of a larger spec
- `related-to: <slug>` — loosely connected, for context only

If no related specs exist, or the user declines, leave the `related` field empty. Do not force relationships. Most specs will be standalone.

## Step 5. Switch to a new Git branch

Switch to a new Git branch using `branch_name`. If the branch name is already taken, append a version number: e.g. `claude/feature/card-component-01`

## Step 6. Draft the spec content

Create the spec file at `_specs/<spec_slug>.md`. Adapt the sections based on the spec type — not all sections apply to every type.

### Front matter

```yaml
---
title: <spec_title>
slug: <spec_slug>
type: <feature|bugfix|refactor|docs|chore>
branch: <branch_name>
created: <YYYY-MM-DD>
status: draft
related:
  - <relationship-type>: <related-slug>
session: _sessions/<spec_slug>.md
---
```

### Spec body structure

```markdown
# <spec_title>

## Context

Why does this work need to happen? What is the current state of things?
What problem or opportunity does this address?

For bugfixes: What is the observed behavior vs expected behavior?
When was it introduced and what is the impact?

## Goal

One or two sentences describing the desired end state.
What does "done" look like from the user's or developer's perspective?

## Requirements

Concrete requirements that a plan must address. Each requirement should
be specific enough that you can tell whether it has been met.

For features: What must the feature do? What are the constraints?
For bugfixes: What is the root cause hypothesis? What should the fix achieve?
For refactors: What structural change is needed? What must not break?
For docs: What needs to be documented? Who is the audience?
For chores: What needs to change? What is the expected outcome?

## Out of Scope

What is explicitly NOT part of this work. Prevents scope creep and
helps the plan stay focused.

## Open Questions

Anything unresolved that might affect the plan. These should be answered
before or during planning, not during execution.
```

### Writing guidelines

- Be specific enough that Plan mode can build an accurate implementation plan
- Do not include code examples or technical implementation details
- Focus on WHAT and WHY, not HOW — that is the plan's job
- Each requirement should be testable or verifiable
- Keep it concise — a spec that rambles produces a plan that rambles

## Step 7. Create the session log

Create `_sessions/<spec_slug>.md`:

```markdown
---
spec: <spec_slug>
created: <YYYY-MM-DD>
---

# Session Log: <spec_title>
```

## Step 8. Final output

After all files are saved, respond with a short summary in this exact format:

```
Branch: <branch_name>
Type: <type>
Spec: _specs/<spec_slug>.md
Session: _sessions/<spec_slug>.md
Related: <related specs or "none">
```

Do not repeat the full spec in the chat output unless the user explicitly asks to see it.
