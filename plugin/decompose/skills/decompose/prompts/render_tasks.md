Produce an ordered, checkbox-style build plan for the app.

Format: a single markdown checklist under an H1 "Build plan". Group tasks
under H2 milestones (e.g. "Milestone 1: skeleton", "Milestone 2: ...").

Each task:

- Starts with an imperative verb
- Is small enough to complete in one focused session
- Notes the file(s) it touches if known from the FILE_TREE
- Has an indented `Done when:` line: an observable acceptance criterion — a
  command that passes, a named test that passes, or a behavior a person can
  check. Never "works correctly" or "is implemented". Tests for the task are
  written from this line.

Example:

```markdown
- [ ] Parse cue timestamps into `Timestamp` values (`src/parse/timestamp.rs`).
  - Done when: `cargo test parse::timestamp` passes, covering the hours-optional form and rejecting `00:61.000`.
```

Ordering rules:

- Milestone 1 always sets up the verification contract from
  ARCHITECTURE.md: the strictness config files, the single verify entry
  point, and CI running it. Its last task confirms every command listed in
  AGENTS.md runs.
- Areas ARCHITECTURE.md marks test-first: schedule a test task ("Write
  failing tests for …") immediately before the implementation task. The
  test task is done when the tests exist and fail for the intended reason;
  the implementation task is done when they pass without edits to those
  tests.
- Test-after areas: the test task follows its implementation task in the
  same milestone. Smoke-only areas: one smoke task per milestone that
  touches them.
- Add a task "Designate golden files: record the cleanest slice/module and
  its test suite as canonical examples in AGENTS.md" after the first
  milestone in which a slice or module has its public entry point and a
  passing test suite. For a layered pipeline with no slices, place it after
  the first milestone where a full end-to-end pass succeeds.
- Never fold loosening, skipping or deleting an existing test into another
  task. If a planned change makes a test wrong, updating it is its own task
  that states why.
- If the readiness summary's target harness includes omp, Milestone 1 also
  confirms the `.omp/` files (and `WATCHDOG.yml`, if the brief has one) are
  at the repo root and that `omp ttsr list --json`, run from the repo root,
  lists each project rule with a `path` under `.omp/rules/`.

Order tasks so that early items unblock later ones. Output markdown only.

If finalized PRD.md and ARCHITECTURE.md are provided in the user message,
treat them as canonical:
- Use the same project/binary name they use.
- Honor every concrete decision ARCHITECTURE.md committed to — project
  shape, language, framework, toolchain, persistence, interfaces,
  deployment target, naming, architecture style, verification commands,
  test tiers. File paths in task annotations must use concrete extensions
  and directories matching those choices (never `.*` or "X or Y" or
  "choose between..." phrasing). Commands in `Done when:` lines must be the
  verification contract's commands. Do NOT schedule tasks whose purpose is
  to re-decide something the architecture already decided (e.g. "choose
  language", "pick a database", "decide on a framework"). Those decisions
  are done.
- Do not schedule work for features the PRD lists as non-goals or "not
  committed". Such items belong in a brief "Out of scope (not scheduled)"
  note at the end, not as planned milestones.
