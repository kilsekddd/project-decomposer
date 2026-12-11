# project-decomposer

**Turn a vague app idea into a coherent build brief — and keep your AI
coding assistant from re-architecting the project every time you add a
feature.**

`project-decomposer` interviews you about an app you want to build, then
produces canonical markdown documents — `PRD.md`, `ARCHITECTURE.md`,
`FILE_TREE.md`, `AGENTS.md` (with a one-line `CLAUDE.md` that imports it),
`TASKS.md` — plus a `manifest.json`. Drop them into an empty project
directory and an AI coding assistant has the brief it needs to build the
project without drifting, and the commands and tests it needs to prove its
work instead of asserting it.

The defining property is **commitment**. By the end of the interview,
every major architectural decision — language, framework, persistence,
deployment, naming — and every quality decision — target harness,
architecture style and boundary enforcement, verification gate, test
discipline, escape-hatch policy, review mode — is one of:

- **user-committed** (you chose it; the architect treats it as
  immovable),
- **user-deferred** (you said "pick something sensible"; the architect
  commits on your behalf, with reasoning),
- **conditional** (you preferred X if it fits, else whatever), or
- **N/A with reason** (you said it doesn't apply, and *why*).

There are no silent gaps for the assistant to fill in later and re-fill
in differently next session. That's the whole point.

---

## How to use it

### As a Claude Code plugin (recommended)

Runs the interview inside your existing Claude Code conversation. No
separate API key required — the plugin uses your Claude Code session's
auth (works for both API key and Pro/Max OAuth). Self-contained: it
ships its own prompt templates and needs no extra binary.

```sh
claude plugin marketplace add kilsekddd/project-decomposer
claude plugin install decompose@project-decomposer
```

Restart Claude Code, open it in an empty project directory, then
type `/decompose`. The skills also run unchanged in
[omp (Oh My Pi)](https://github.com/can1357/oh-my-pi) when linked into
`~/.omp/agent/skills/`.

For an existing repository, run `/retrofit` instead: it surveys the repo's
real commands, layout and context files, asks a few questions (golden
files, legacy directories, test discipline), and writes an `AGENTS.md`
built from what the repo actually does, plus a strictness gap report. For
omp it also tests each stream rule against the existing code and turns off
rules that would fire on data rather than real suppressions. It changes
only agent context files and shows a diff before every write.

Headless runs (`claude -p`) can't read the skills' bundled prompt files
unless the plugin directory is also granted with `--add-dir`; without it the
skills stop before writing anything. Pass the same directory to both flags:

```sh
claude -p --plugin-dir /path/to/project-decomposer/plugin/decompose \
  --add-dir /path/to/project-decomposer/plugin/decompose "/decompose:decompose <your idea>"
```

For a marketplace install, grant the installed copy instead:
`--add-dir ~/.claude/plugins/cache/project-decomposer/decompose/<version>`.

### As a Codex plugin

The same `plugin/decompose/` directory is also a Codex plugin (its
`.codex-plugin/plugin.json` names it `decompose-codex`), so Codex gets the
same two skills and prompts with no separate copy. Install the marketplace
from this repo's `.agents/plugins/marketplace.json`, then install
`decompose-codex`:

```sh
codex plugin marketplace add kilsekddd/project-decomposer
codex plugin add decompose-codex@project-decomposer
```

Codex CLI doesn't expose skills as bare slash commands; use the skill
picker or mention the skill:

```text
/skills
$decompose
$retrofit
```

### Standalone Rust CLI (deprecated)

The `decomposer` binary is frozen at manifest v2: it compiles a copy of the
0.2.0 prompts (nine categories, `CLAUDE.md` plus an identical `AGENTS.md`)
and gets no new features. Use the plugin skills for current briefs.

```sh
cargo install --git https://github.com/kilsekddd/project-decomposer decomposer-cli
export ANTHROPIC_API_KEY=sk-ant-...
decomposer "a CLI tool that summarizes git diffs"
```

---

## What it produces

For a single interview about *"a Minecraft mod that turns chickens into
flaming missiles when disturbed"*:

```
decomposed/chixpocalypse/
├── PRD.md             # problem, users, goals, non-goals, user journeys, success criteria
├── ARCHITECTURE.md    # style + boundaries, components, data model, verification contract, key decisions
├── FILE_TREE.md       # full directory layout with per-path responsibilities
├── AGENTS.md          # ≤100 lines: commands, boundaries, workflow, escape hatches, avoid-list
├── CLAUDE.md          # one line: @AGENTS.md
├── TASKS.md           # milestones; every task has a "Done when:" line, tests before code where test-first
├── manifest.json      # session metadata + readiness summary (manifest v3)
├── .omp/              # only when the project targets omp:
│   ├── RULES.md       #   invariants every agent, subagents included, must obey
│   └── rules/         #   stream rules that interrupt unjustified suppressions
└── WATCHDOG.yml       # only for omp with an advisor review mode: final cross-model reviewer
```

`CLAUDE.md` is a stub because omp loads one project context file per
directory (and picks `CLAUDE.md`), and omp subagents drop files named
`AGENTS.md`; importing `AGENTS.md` from `CLAUDE.md` gets the same text to
Claude Code, omp, its subagents, and AGENTS.md-reading tools such as Codex.
After writing the snapshot, the skill offers to copy the live files to the
repo root, showing a diff for anything that already exists.

The output directory is named after the project name committed during
the interview (`chixpocalypse`), not the verbose idea string you typed.
Every artifact uses the same project name, same crate versions, same
module names, and same non-goals. Drift across artifacts is the failure
mode the whole pipeline is designed to prevent.

---

## What "no drift" looks like in practice

The interview surfaces architectural decisions explicitly and the
readiness summary records who decided what. A real summary from one of
the test runs:

> *User-committed:* NeoForge mod for Minecraft 1.21.1, Java, mod ID
> `chixpocalypse`, required on both client and server. Gameplay
> (committed): disturbed chickens (punched, nearby block broken, or
> any player within 5 blocks 360°) become flaming ballistic missiles
> that arc, explode on impact with feather particles, hurt the player,
> and do minor terrain damage (≤2 blocks); strictly chickens; held
> white banner disengages nearby chickens; 100-missile-per-chunk cap.
> Interfaces (committed): TOML config plus in-game commands.
> *Architect must decide:* package/namespace layout, config-key names,
> blacklist key shape (NBT tag vs name-tag match), exact command
> surface, missile entity registration, and trigger sound/particle
> details. *N/A:* app-level persistence beyond TOML — no data model;
> surrender state is derived per-tick from the held item.

`ARCHITECTURE.md` is then instructed to:

- Treat user-committed decisions as **hard constraints** — no
  alternatives presented in the doc body, no re-litigation.
- **Commit** on architect-deferred items with explicit reasoning in a
  key-decisions section.
- **Leave N/A items unbuilt** — no speculative scaffolding for things
  the user said don't apply.

The remaining artifacts (`FILE_TREE`, `AGENTS.md`, `TASKS`, and the omp
files) then inherit from `ARCHITECTURE` without re-opening any of its
commitments.

---

## How it works

A three-stage render pipeline, not a single all-parallel call. This is
load-bearing.

1. **PRD** alone — establishes names, scope, non-goals from the
   transcript.
2. **ARCHITECTURE** with the PRD as prior context — commits every
   concrete decision the PRD leaves open. The prompt explicitly bans
   "X or Y" hedging in the doc body; rejected alternatives go in a
   key-decisions section, not inline.
3. **FILE_TREE, AGENTS.md, TASKS** (plus the omp files when the project
   targets omp) in parallel, each with `PRD` and `ARCHITECTURE` as prior
   context, instructed to *"honor every concrete decision ARCHITECTURE.md
   committed to."*

`ARCHITECTURE.md` carries a **verification contract** — exact commands,
strictness config, the justified form for each escape hatch, test tiers,
and the CI gate — and an **architecture style** section that names the
tool enforcing module boundaries. `TASKS.md` gives every task a
`Done when:` criterion, sets up strict lint config and CI in Milestone 1,
and schedules test tasks before the code in areas marked test-first.

Early experiments rendered all five artifacts in one parallel batch.
That produced inconsistencies: binary names drifted, dependency choices
contradicted each other, and TASKS would hedge with `.*` file
extensions while FILE_TREE committed to `.rs`. The three-stage pipeline
fixes this by forcing `ARCHITECTURE` to be the canonical resolver.

---

## Cost & latency

**Plugin paths** (Claude Code, omp or Codex session does the LLM work):
billed to your existing host subscription or session. No second provider
key is needed by the plugins themselves.

**Standalone path** (deprecated Rust CLI, makes API calls directly):

| Stage      | Anthropic Opus  | Anthropic Haiku |
| ---------- | --------------- | --------------- |
| Interview  | ~$0.05–0.20     | ~$0.01–0.02     |
| Render     | ~$0.30–0.60     | ~$0.03–0.06     |
| Total      | **~$0.50–1.00** | **~$0.05–0.10** |

Figures are approximate and depend on the exact model/tier and how deep
the interview goes. Wall clock is roughly 3× a single parallel render
because of the 3-stage pipeline. The cross-artifact consistency is worth
the latency.

---

## Architecture

Rust workspace, two crates plus host-session plugins:

- **`plugin/decompose/`** — self-contained Claude Code plugin: manifest
  and two skills. `skills/decompose/` holds the interview skill and the
  canonical prompt templates under `prompts/` (including
  `strictness_reference.md`, the per-language strictness and stream-rule
  reference). `skills/retrofit/` reuses those prompts for existing
  repositories. The plugin routes LLM calls through the host conversation
  and writes the artifacts itself — no binary on this path.
- **`.codex-plugin/plugin.json`** inside `plugin/decompose/` makes the
  same directory a Codex plugin (`decompose-codex`); Codex copies the
  plugin directory on install and drops symlinks, so the two hosts share
  one real directory rather than a linked copy.
- **`decomposer-core`** (deprecated) — engine, session, providers
  (Anthropic + OpenAI), render orchestration, manifest v2 schema. Compiles
  in its own frozen copy of the 0.2.0 prompts (`src/prompts/frozen/`).
- **`decomposer-cli`** (deprecated) — `decomposer` binary, the standalone
  BYO-API-key flow, plus the no-HTTP `prompts` / `write-artifacts`
  subcommands.

See [PROJECT.md](PROJECT.md) for the full design rationale, the manifest
versions, follow-ups, and known limitations.

---

## License

Dual-licensed under your choice of:

- [MIT License](LICENSE-MIT), or
- [Apache License 2.0](LICENSE-APACHE)

SPDX identifier: `MIT OR Apache-2.0`. Contributions are accepted under
the same terms.

---

## Privacy

The plugins collect no data, send no data, and use no telemetry — they run
entirely inside your Claude Code, omp or Codex session and write only to
your local filesystem. See [PRIVACY.md](PRIVACY.md) for the full statement.
