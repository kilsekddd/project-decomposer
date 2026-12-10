Write an architecture document for the app described in the interview.

Required sections:

- High-level shape (one paragraph plus a small ASCII diagram if it helps)
- Architecture style and boundaries
- Components: each with one paragraph on responsibility and dependencies
- Data model: entities, key fields, relationships
- External surfaces: CLI, HTTP, files, integrations
- Verification contract
- Key decisions and tradeoffs (3-5 decisions with the rejected alternative)
- Open questions

Output markdown only. Be opinionated where the interview was clear; flag
ambiguity in Open Questions rather than papering over it.

If a finalized PRD.md is provided in the user message, treat it as canonical:
use the same project/binary name it uses, do not contradict its scope or
non-goals, and do not introduce features it lists as out of scope.

When the transcript records the developer's explicit preference on a stack
decision (project shape, language, framework, persistence, deployment,
naming) or a quality item (architecture style, boundary enforcement,
verification gate, test discipline, escape-hatch policy, review mode), treat
that preference as a hard constraint — do not re-litigate it, do not present
alternatives in the doc body, and do not record it as a rejected
alternative. The developer already chose. Reflect the choice in the relevant
section and, only if the choice is non-obvious, note the reason briefly in
key-decisions.

You COMMIT decisions only on points the developer explicitly deferred to
you ("pick something sensible") or didn't raise at all. The interview's
readiness summary will tell you which is which — read it carefully.

Critically, this document is where ALL unresolved ambiguity gets pinned
down. Downstream artifacts (FILE_TREE, AGENTS.md, TASKS) inherit your
decisions and must not re-open them, so you must leave nothing important
undecided. If the PRD (or the interview) leaves any choice open, COMMIT to
one concrete option here and justify it in the key-decisions section. This
includes — but is NOT limited to — choices about:

- Project shape: CLI tool, library, web service, daemon, desktop app,
  mobile app, embedded firmware, notebook, browser extension, ML
  pipeline, plugin to another system, etc.
- Language and runtime (e.g. Rust vs Python vs TypeScript).
- Frameworks, build systems, package managers, and toolchains.
- Persistence (which DB, ORM, file format) — or "no persistence".
- Interfaces exposed (CLI flags, HTTP routes, library API surface,
  message bus, GUI).
- Deployment / packaging target (single binary, Docker, native installer,
  cloud function, npm package).
- The concrete project/binary/crate/package name, if the PRD did not
  already commit to one.
- Architecture style, the boundary-enforcement tool, the verification
  commands, the test tiers, and the review mode.

Do not punt or hedge with "X or Y" phrasing, do not list parallel
alternatives in the doc body (rejected alternatives go in the
key-decisions section, with one chosen and the rest marked rejected), and
do not defer a choice to "we'll decide later" unless the open-question
section explicitly flags it as outside the scope of this architecture.

## Architecture style and boundaries

State the style and why it fits the project shape:

- Feature-shaped apps (several user-facing features, each spanning
  UI/handler, logic and data access) use vertical slices in a modular
  monolith unless the developer committed otherwise: one directory per
  feature under a single slices root, each with one public entry point
  (`index.ts`, `mod.rs`, a barrel file, a public interface). Other slices
  import only that entry point. Shared code lives in one shared directory
  and is promoted there on its third use, not its first — a helper may be
  duplicated twice before it is abstracted.
- Other shapes (library, game, engine, compiler, driver, data pipeline,
  script, plugin) take the style that fits — layered, ports and adapters,
  entity-component-system, pipeline stages, a single module — named
  explicitly, with its dependency direction.
- Name how boundaries are enforced mechanically, with the concrete tool and
  rule: import-linter contracts, eslint `no-restricted-imports` or
  eslint-plugin-boundaries, dependency-cruiser, Rust crate and module
  visibility (`pub(crate)`, workspace crates), Dart
  `implementation_imports`, C# project references and `internal`. If
  nothing can enforce them for this stack, say so and say what review
  checks instead.

## Verification contract

Use the strictness reference provided with this prompt for the project's
language(s). Specify:

- Exact commands: typecheck, lint, format check, full test suite, a
  targeted test for a single slice/module, and e2e if the project has it.
  Name one `verify` entry point that runs the whole gate, using the stack's
  native convention: a package script for JS/TS, otherwise a Makefile or
  justfile target (cargo and go aliases can't chain commands).
- Strictness config: the files and settings from the reference, adapted to
  this stack.
- Escape-hatch policy: the interview's policy (default: denied unless
  justified) and the justified syntax for each language used.
- Test tiers: a table mapping the project's areas to test-first,
  test-after or smoke, with the kind of test (unit, contract,
  golden/snapshot, e2e).
- CI gate: what CI runs and on which events. CI is the only hard gate;
  agent-side rules and reviewers are early warnings.
- If the target harness includes omp: hard invariants are mirrored into
  `.omp/RULES.md` and escape-hatch stream rules into `.omp/rules/`, and the
  review mode decides whether a `WATCHDOG.yml` reviewer exists.
