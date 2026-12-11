---
name: retrofit
description: |
  Bring an existing repository's agent context up to the decompose brief's standard — an AGENTS.md (with a CLAUDE.md stub) under 100 lines built from the repo's real commands, golden files and quarantine dirs, a strictness gap report, and omp enforcement files when the repo targets omp. Use when the user wants to retrofit, onboard, or standardize AI-assistant context for an existing project, or invokes /retrofit or $retrofit.
---

# retrofit

Survey an existing repository, run a short interview, then write agent
context that matches what the repository actually does: its real commands,
its existing architecture, its best files to imitate and its legacy areas
to avoid. **You** (this conversation) do all the work. No binary, no API
key.

This skill reuses prompt files from the sibling `decompose` skill:
`render_agents_md.md`, `render_omp_profile.md` and
`strictness_reference.md` in `../decompose/prompts/` (relative to this
SKILL.md). Read them when their step comes and treat them as instructions.
Before the survey, check that `../decompose/prompts/render_agents_md.md` is
readable; if it isn't (for example a headless Claude Code run without
`--add-dir <plugin dir>`), stop and tell the user rather than improvising.

Ground rules:

- Survey with commands and file reads. Never guess a command, path or tool.
- Change only agent context files (AGENTS.md, CLAUDE.md, `.omp/`,
  `WATCHDOG.yml`, `docs/agents/`). Source code, lint config and CI stay
  untouched; strictness changes are proposed in a report.
- Show a diff and get a yes before writing, moving or replacing any file.
- Describe the architecture the repository has; don't impose a new one.
  New work follows it, and legacy areas are replaced gradually (new code
  beside the old, old code wrapped in characterization tests when fixed).
- Never edit `decomposed/` snapshot directories.

## Phase 1 — Survey (no questions yet)

Work from the repository root (`git rev-parse --show-toplevel`; if this is
not a git repository, ask where the root is). If the working tree has
uncommitted changes, say so before continuing. Skip vendored and generated
directories throughout (`node_modules`, `target`, `vendor`, `third_party`,
`dist`, `build`, `.venv`, `decomposed`).

1. **Stacks.** Find manifests at the root and up to three levels down:
   `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`,
   `pubspec.yaml`, `*.csproj`/`*.sln`, `CMakeLists.txt`/`meson.build`,
   `project.godot`, `Project.toml`. A monorepo has several; record each
   stack with its directory.
2. **Commands.** Read package scripts, Makefile/justfile targets, cargo
   aliases (`.cargo/config.toml`), tool sections in `pyproject.toml`, and
   what CI runs (`.github/workflows/*.yml`, `.gitlab-ci.yml`). A command
   counts only if it is defined in one of those. Commands CI runs are the
   gate.
3. **Context files.** List every `AGENTS.md`, `CLAUDE.md`,
   `.claude/CLAUDE.md`, `.omp/` directory (`AGENTS.md`, `RULES.md`,
   `rules/`) and `WATCHDOG.md`/`WATCHDOG.yml` at any depth, with line
   counts. Flag shadowing: omp loads one project context file per
   directory level — `.omp/AGENTS.md` beats `.claude/CLAUDE.md`, which beats
   a standalone `CLAUDE.md` or `AGENTS.md`, and between those two
   `CLAUDE.md` wins in current omp.
4. **Strictness baseline.** Per language, which settings from
   `strictness_reference.md` are present and which are missing. Count
   unjustified suppressions with `rg`, using the conditions of that
   language's rules in the reference's "omp stream rules" section (count
   per pattern, plus the five files with the most). Exclude fixture,
   snapshot and sample-input directories (e.g. `tests/fixtures/`) and
   generated code (e.g. `*.g.dart`, `*.freezed.dart`, flutter_rust_bridge or
   protobuf output): a match there is not a suppression anyone wrote.
5. **Architecture.** Top-level directories and the dominant organization
   (by feature, by layer, ports and adapters, entity-component-system,
   pipeline stages), any boundary enforcement already in place
   (import-linter, eslint boundaries, dependency-cruiser, crate
   visibility), the test layout and the test runner.
6. **Golden-file candidates.** Two or three candidates each for the
   cleanest module/slice and the cleanest test suite: follows the dominant
   pattern, has tests, few suppressions, recently maintained (`git log`).
7. **Quarantine candidates.** Directories named legacy/old/deprecated/v1,
   with suppression density far above the repository median, or excluded
   from lint or type-check config.

Show the survey as a compact table before asking anything.

## Phase 2 — Interview

Ask one question at a time, each under 25 words, at most eight in total.
Where the survey already settles an item, ask for confirmation instead of
an open question; skip it only when nothing is in doubt.

1. **Target harnesses:** any combination of Claude Code, Codex and omp.
2. **Architecture:** "New work follows the existing <surveyed
   organization> — confirm?" A feature-shaped app with no clear
   organization may adopt vertical slices for new features only.
3. **Verification gate:** confirm the command list. If there is no single
   verify entry point, propose one in the report rather than creating it.
4. **Golden files:** choose among the candidates.
5. **Quarantine:** confirm or edit the candidate list (or none).
6. **Test discipline:** which areas are test-first.
7. **Escape-hatch policy:** the default (denied unless justified, as in
   the reference) or the user's choice.
8. **Review mode:** CI only, human PR review, a final omp reviewer, or a
   final reviewer plus a boundary watchdog (offer the advisor options only
   for omp).

Record each answer as `{item, question, answer}`.

## Phase 3 — Render

1. **AGENTS.md.** Read `../decompose/prompts/render_agents_md.md` and
   render it from the survey and the answers. Carry over every rule from
   the existing context files that is still true; merge, don't drop. If the
   result exceeds 100 lines, move the overflow into
   `docs/agents/<topic>.md` files, each referenced by one line ("Read
   docs/agents/<topic>.md before changing <area>.") — never truncate.
2. **omp files** (target harnesses include omp). Read
   `../decompose/prompts/render_omp_profile.md` and
   `../decompose/prompts/strictness_reference.md`, and render from the
   survey and the answers. Then test every stream rule before installing
   it: write the rendered rule files to a temporary directory and, from the
   repository root, run `omp ttsr scan --json --rule <tmp>/<name>.md .` for
   each one (`--rule` evaluates that file alone, ignoring installed rules
   and config). Read each matched file and classify the hits:
   - **Generated, fixture or sample files** (e.g. flutter_rust_bridge or
     freezed output, `tests/fixtures/`): ignore them; agents don't hand-edit
     them.
   - **Real suppressions** (an actual `#[allow(`, a bare `# noqa`): keep the
     rule. They belong to the baseline, and the rule's body already tells
     the agent to leave existing lines it re-emits alone.
   - **Data** (the token sits in a string literal, regex, test input or
     documentation because the code is *about* suppressions, as in a linter
     or a defect detector): the rule would interrupt legitimate edits there.
     Drop that rule's project copy and add its name to `ttsr.disabledRules`
     in `.omp/config.yml` (merged into any existing config), with a
     one-line comment saying why. That also silences a user-level copy of
     the same rule in this repository.

   If `omp` isn't on the PATH, skip the scan and say so.
3. **Strictness gap report.** Per language: the missing settings from the
   reference as exact config snippets, the suppression baseline counts,
   and a ratchet plan — turn new rules on as warnings, record the baseline,
   make CI fail when the count rises, then fix area by area. Show it in the
   conversation; write it to `docs/agents/strictness-gaps.md` only if the
   user asks.

## Phase 4 — Apply (with approval)

Show each change as a diff and apply only what the user approves. When
committing, stage only the files this skill wrote or changed by path, never
with `git add -A`; leave other untracked files (e.g. a `.omp/config.yml`)
alone, and commit a pre-existing untracked file you merged into (e.g.
`WATCHDOG.yml`) only if the user says so.

- `CLAUDE.md` exists and `AGENTS.md` doesn't: `git mv CLAUDE.md AGENTS.md`
  and offer to commit that pure rename on its own first — git follows a
  rename only while the file stays mostly similar, so a rewrite in the same
  commit loses `git log --follow` history. Then write the rendered
  AGENTS.md over it and write `CLAUDE.md` containing exactly one line:
  `@AGENTS.md`.
- Both exist: write the merged AGENTS.md and replace CLAUDE.md with the
  stub.
- Only AGENTS.md, or neither: write AGENTS.md and the stub.
- `.claude/CLAUDE.md` or `.omp/AGENTS.md` exists: it shadows the root
  files. Propose merging its content into AGENTS.md and removing it; if
  the user keeps it, the stub arrangement won't take effect — say so.
- Nested context files deeper in the tree stay where they are; list them
  under References in AGENTS.md.
- omp files: write `.omp/RULES.md`, the `.omp/rules/*.md` files that
  passed the scan, and any `ttsr.disabledRules` entry in `.omp/config.yml`. Merge into an
  existing `WATCHDOG.yml` (keep its advisors, add or update `FinalReviewer`
  / `BoundaryWatchdog`) instead of replacing it.

## Phase 5 — Verify

- `wc -l AGENTS.md` is 100 or less.
- Every command in AGENTS.md resolves to a defined script, target or
  binary. Offer to run the quick ones (typecheck, lint); never start a full
  test suite without asking.
- omp: `omp ttsr list --json`, run from the repository root, lists each
  project rule with a `path` under `.omp/rules/` (user-level copies share
  the names, so the plain listing can't tell them apart) and lists no rule
  named in `ttsr.disabledRules`.
- Report the files written and moved, and the strictness gaps left for a
  follow-up.
