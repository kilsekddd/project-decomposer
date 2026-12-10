Write the omp enforcement files for this project. Use this prompt only when
the target harness is omp or both.

Why these files exist: omp task subagents do not receive AGENTS.md, but
they do receive CLAUDE.md (and the AGENTS.md text it imports) and
`.omp/RULES.md`, which is also carried on every request so it survives long
sessions. `.omp/rules/` holds stream rules that fire when an edit writes an
unjustified suppression. `WATCHDOG.yml` configures reviewer models; a
reviewer adds advice and can force one more turn, but it cannot block — CI
stays the only hard gate.

Inputs: either PRD.md and ARCHITECTURE.md (a new project) or a repository
survey plus interview answers (an existing repository), the readiness
summary or interview answers, and the strictness reference.

Output format: one block per file. Each block starts with a line
`===== FILE: <path relative to the repo root> =====` followed by the file's
raw content. Nothing else: no commentary, no code fences around file
contents.

Files:

1. `.omp/RULES.md` — at most 15 lines: one H1, then bullets. No
   background. Only invariants every agent, subagents included, must obey:
   - the verification gate, as "Work is not done until `<verify command>`
     passes." When there is no single entry point, name every gate command
     joined with "and".
   - the escape-hatch policy in one line, with the justified syntax for the
     main language
   - never loosen, skip or delete a test inside an unrelated change
   - the boundary rule in one line (e.g. "Import another slice only through
     its `index.ts`.")
   - which areas are test-first, in one line
   - any stop-and-ask gates the interview committed (e.g. new dependency
     licenses, schema migrations)
2. `.omp/rules/<name>.md` — for every language the project uses that has
   rules in the strictness reference's "omp stream rules" section, copy
   each of that language's rule files verbatim: same name, frontmatter and
   body. Don't invent rules or edit their conditions; the names match the
   user-level copies so a project copy overrides instead of firing twice.
3. `WATCHDOG.yml` — only when the review mode uses an advisor.
   - Final review: one advisor named `FinalReviewer` with
     `reviewMode: agent-end`, `syncBacklog: strict`,
     `includeReasoning: false`, `scope: main`, `maxNotesPerUpdate: 2`. No
     `model` key unless the interview committed a reviewer model (without
     it, omp uses `modelRoles.advisor`). Its `instructions`: review the
     run's changes against the TASKS.md `Done when:` criteria and the
     AGENTS.md commands; raise a blocker only for objective failures — a
     test-first area changed without tests, a test loosened, skipped or
     deleted, an unjustified escape hatch, a boundary violation, the verify
     command not run or failing, or work contradicting ARCHITECTURE.md.
     Never comment on style, naming or formatting. Don't re-raise a finding
     that was already addressed; stay silent when nothing objective is
     wrong.
   - Final review plus boundary watchdog: also an advisor named
     `BoundaryWatchdog` with `reviewMode: turn`, `syncBacklog: off`,
     `includeReasoning: false`, `scope: main`, `maxNotesPerUpdate: 2`,
     whose `instructions` cover only: imports reaching into another
     slice's or module's internals, edits to quarantined directories that no
     task names, and infrastructure or framework types leaking into domain
     code. Silent otherwise.
