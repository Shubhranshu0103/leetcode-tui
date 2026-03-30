---
description: Save a plan for an existing spec, with revision tracking
argument-hint: "spec slug (e.g. dashboard-auth)"
allowed-tools: Read, Write, Glob, Bash(date:*), Bash(ls:*), Bash(cat:*), Bash(mkdir:*)
---

You are helping to save and track implementation plans for an existing spec. Always adhere to any rules specified in the CLAUDE.md file when responding.

User Input: `$ARGUMENTS`

## High Level Behavior

Your job is to:
- Find the spec matching the given slug
- Check for existing plans under that spec
- If prior plans exist, ask why a new plan is needed
- Write a versioned plan file under `_plans/<spec_slug>/`
- Update the session log at `_sessions/<spec_slug>.md`
- Print a short summary

## Step 1. Locate the spec

Look for `_specs/$ARGUMENTS.md`. If it does not exist, glob `_specs/*.md`, list available specs, and ask the user to pick one or correct the slug. DO NOT PROCEED without a valid spec.

Read the spec file. You will need the title, type, requirements, and any open questions to write a good plan.

## Step 2. Check for existing plans

Glob `_plans/$ARGUMENTS/*.md`.

### If no plans exist

This is the first plan. Set:
- `plan_number`: `001`
- `supersedes`: none
- `revision_reason`: none

Proceed to Step 4.

### If plans exist

Show the user the latest plan with its number and a one-line summary. Ask why a new plan is needed:

- **Bug found** — a defect was discovered during execution that requires a different approach
- **Approach too complex** — the current plan is overengineered or impractical
- **Requirements changed** — the spec has been updated or the user wants something different
- **Extending** — the current plan is fine but incomplete, this adds more scope
- **Splitting** — breaking a large plan into a smaller focused piece

Capture the user's answer as `revision_reason`.

Set:
- `plan_number`: next sequential number (002, 003, ...)
- `supersedes`: the previous plan number

Then ask: "What from the previous plan should carry forward?" This becomes the `carries_forward` field.

## Step 3. Read the conversation context

Use the current Plan mode conversation to understand what approach the user and Claude have settled on. The plan should reflect the decisions made during this conversation, not invent new ones.

If the conversation does not contain enough detail to write a plan, ask the user to describe the approach before proceeding.

## Step 4. Write the plan

Create the directory `_plans/$ARGUMENTS/` if it does not exist.

Derive `plan_slug` — a 2-4 word kebab-case description of the approach.
- First plan: `001-initial.md`
- Revisions: `<plan_number>-<plan_slug>.md`
  - Examples: `002-session-based-auth.md`, `003-fix-concurrent-writes.md`

Write the plan file with this structure:

### Front matter

```yaml
---
spec: <spec_slug>
spec_title: <from spec front matter>
plan: <plan_number>
supersedes: <previous plan number or null>
revision_reason: <reason or null>
carries_forward: <what from previous plan is still valid, or null>
created: <YYYY-MM-DD>
status: draft
---
```

### Plan body structure

```markdown
# Plan <plan_number>: <short plan title>

## Approach

High-level description of the implementation strategy.
What pattern, architecture, or technique will be used?
Why this approach over alternatives?

## Steps

Ordered list of implementation steps. Each step should be:
- Small enough to be a single commit
- Clear enough that Execute mode can carry it out without ambiguity
- Traceable to a requirement in the spec

Format:
1. **Step title** — What to do and why. Which files are affected.
2. **Step title** — ...

## Dependencies

External libraries, APIs, services, or other specs that this plan requires.
If none, say "None."

## Risks

What could go wrong? What assumptions are we making?
What would force another plan revision?

## Validation

How do we know the plan worked? What should be tested or verified
after execution? Tie back to the spec requirements.
```

### Writing guidelines

- Each step should map to roughly one commit
- Steps should be ordered so each one builds on the previous
- Do not include inline code — this is a plan, not implementation
- If a step is complex enough to need sub-steps, it should be split into multiple steps
- Reference spec requirements by name so the link is clear
- Be opinionated about the approach — a plan that hedges is not useful

## Step 5. Update the session log

Append to `_sessions/$ARGUMENTS.md`:

### If this is the first plan:

```markdown
## Plan 001 — initial (<YYYY-MM-DD HH:MM>)

Approach: <one-line summary of the approach>
Spec requirements addressed: <list which requirements this plan covers>
```

### If this is a revision:

```markdown
## Plan <number> — <plan_slug> (<YYYY-MM-DD HH:MM>)

Supersedes: <previous plan number>
Reason: <revision_reason>
Carries forward: <what is retained from previous plan>
Approach: <one-line summary of the new approach>
```

## Step 6. Final output

After all files are saved, respond with a short summary:

```
Plan: _plans/<spec_slug>/<filename>
Supersedes: <previous plan number or "none (first plan)">
Reason: <revision reason or "n/a">
Session: _sessions/<spec_slug>.md
```

Do not repeat the full plan in the chat output unless the user explicitly asks to see it.
