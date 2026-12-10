Write AGENTS.md for this project — the file every AI coding assistant reads
first. CLAUDE.md is a one-line stub that imports it; write only AGENTS.md.

Hard limit: 100 lines, blank lines included. Every line must change what the
assistant does. Background, rationale and anything ARCHITECTURE.md already
says get a pointer, not a copy.

Sections, in this order, as H2 headings:

1. **Project** — one to three sentences: what it is, its shape, its stack.
2. **Commands** — the exact verify, typecheck, lint, test, targeted-test and
   run commands, as a list, verify entry point first. If no single verify
   entry point exists, list the separate gate commands and say so in one
   line; never invent a combined command.
3. **Layout and boundaries** — where code goes (slices/modules root, the
   shared directory and its promotion rule, the public entry-point
   convention), the dependency direction, and the tool that enforces
   boundaries — or, when none is configured, that boundaries are
   convention-only.
4. **Workflow** — new behavior starts from the TASKS.md `Done when:`
   criteria; which areas are test-first (write the failing test first and
   never edit it to make the code pass) and which are test-after or smoke;
   never loosen, skip or delete a test inside an unrelated change.
5. **Escape hatches** — the policy in one sentence plus the justified
   syntax for each language used.
6. **Canonical examples** — for a new project: "None yet; TASKS.md
   schedules designating them after Milestone N." For an existing
   repository: the golden slice/module and golden test paths, with one line
   on what to copy from each.
7. **Quarantine** — only if legacy directories exist: their paths, and
   "never copy patterns from here; touch only for targeted fixes wrapped in
   characterization tests." Omit this section otherwise.
8. **Avoid** — non-goals and anti-patterns the developer called out, one
   line each.
9. **References** — ARCHITECTURE.md, PRD.md, TASKS.md and any other
   project docs, one line each on when to read them.

Style: short, declarative, second person ("Use X. Never Y."). Output
markdown only. Do NOT wrap the whole response in a code fence; fences
inside the document for commands are fine.

Inputs are either PRD.md and ARCHITECTURE.md (a new project) or a
repository survey plus interview answers (an existing repository). Treat
whichever you were given as canonical:
- Use the same project/binary name.
- Honor every concrete decision ARCHITECTURE.md (or the survey and answers)
  committed to — project shape, language, framework, toolchain,
  persistence, interfaces, deployment target, naming, architecture style.
  Commands must be exactly the verification contract's commands, not
  "X or Y" alternatives.
- Conventions and "avoid" rules reinforce those decisions; they never
  contradict or re-open them.
