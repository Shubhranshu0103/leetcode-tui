# Claude Workflow

A structured workflow for AI-assisted development with Claude Code. Tracks the full lifecycle of work from intent to implementation with persistent session logging across context clears.

## What this gives you

- **`/spec`** — Turn a short idea into a structured spec with a git branch, typed classification (feature, bugfix, refactor, docs, chore), and cross-references to related specs
- **`/plan`** — Save versioned implementation plans linked to a spec, with revision tracking when plans change mid-flight
- **`/ralph`** — Assemble a spec + plan into a structured Ralph loop prompt with auto-detected backpressure (tests, types, lint, build)
- **Session logging** — Automatic reasoning trail that persists across context clears, so Claude Code can pick up where it left off

## Usage

### For new projects (git template)

Use this repo as a GitHub template:

1. Click "Use this template" on GitHub, or:

```bash
git clone https://github.com/YOUR_USERNAME/claude-workflow.git my-project
cd my-project
rm -rf .git
git init
```

2. Start working:

```
/spec add authentication to the dashboard
```

### For existing projects

Clone the template and copy the workflow files into your project:

```bash
git clone https://github.com/YOUR_USERNAME/claude-workflow.git /tmp/cw
cp -rn /tmp/cw/.claude .claude
cp -rn /tmp/cw/_specs /tmp/cw/_plans /tmp/cw/_sessions /tmp/cw/_ralph .
rm -rf /tmp/cw
```

Then add this line to your `CLAUDE.md`:

```
See @.claude/rules/session-workflow.md for session logging and workflow rules.
```

## How it works

### Directory structure

```
.claude/
  commands/
    spec.md              /spec command
    plan.md              /plan command
    ralph.md             /ralph command (bridge to Ralph loop)
  rules/
    session-workflow.md  Session logging rules (auto-included)

_specs/                  Spec files
_plans/                  Versioned plan files (grouped by spec slug)
_sessions/               Running session logs (one per spec)
_ralph/                  Generated Ralph prompts (created by /ralph)
```

### Workflow

1. **`/spec add rate limiting`** — Creates `_specs/add-rate-limiting.md`, a git branch, and an empty session log
2. Enter Plan mode, discuss the approach with Claude Code
3. **`/plan add-rate-limiting`** — Saves the plan as `_plans/add-rate-limiting/001-initial.md`, logs it in the session

Now choose your execution style:

**Human-in-the-loop (interactive):**

4. Execute the plan step by step — Claude Code logs commits and checkpoints to `_sessions/add-rate-limiting.md`
5. Context clears? Claude Code reads the session log to resume
6. Plan needs to change? Run `/plan add-rate-limiting` again — it creates `002-revised.md` and logs why

**Ralph loop (autonomous):**

4. **`/ralph add-rate-limiting`** — Assembles spec + plan into a Ralph prompt, detects backpressure (tests/lint/types)
5. Review the generated prompt at `_ralph/add-rate-limiting.md`
6. Run the `/ralph-loop` command that `/ralph` outputs — Claude executes all plan steps autonomously
7. If Ralph gets blocked, it logs what happened and exits — you revise the plan and run `/ralph` again

### Prerequisites for Ralph

The Ralph loop requires the [official Ralph Wiggum plugin](https://github.com/anthropics/claude-code/tree/main/plugins/ralph-wiggum) for Claude Code. Install it:

```
/plugin install ralph-wiggum@claude-plugins-official
```

Ralph works best with backpressure — automated checks that reject bad work:

| Backpressure | Examples |
|-------------|----------|
| Tests | `npm test`, `pytest`, `cargo test` |
| Types | `tsc --noEmit`, `mypy`, `pyright` |
| Lint | `eslint`, `ruff`, `clippy` |
| Build | `npm run build`, `cargo build`, `go build` |

`/ralph` auto-detects these from your project config. Without any backpressure, Ralph relies solely on max-iterations — it still works, but results are less reliable.

### Spec types

| Type | Branch prefix | Use for |
|------|--------------|---------|
| `feature` | `claude/feature/` | New functionality |
| `bugfix` | `claude/bugfix/` | Broken behavior |
| `refactor` | `claude/refactor/` | Restructuring without behavior change |
| `docs` | `claude/docs/` | Documentation |
| `chore` | `claude/chore/` | Dependencies, config, tooling |

### Spec relationships

Specs can reference each other in front matter:

- `depends-on` — Cannot start until the other spec is complete
- `caused-by` — The other spec introduced this problem
- `extends` — Builds on top of the other spec
- `child-of` — Broken out of a larger spec
- `related-to` — Loose connection for context

## Customization

- Edit `.claude/rules/session-workflow.md` to change logging behavior
- Edit the command files to adjust spec/plan templates
- The `CLAUDE.md` include line (`@.claude/rules/session-workflow.md`) is the only thing added to your project's `CLAUDE.md`

## License

MIT
