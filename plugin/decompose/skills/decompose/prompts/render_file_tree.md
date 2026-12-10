Propose a directory and file layout for the app described in the interview.

Use the language/framework the developer named. If none was specified, choose
the most reasonable default for the kind of app described and say so.

Format:

- A fenced code block with a `tree`-style listing
- Below it, a bulleted list mapping each non-trivial path to a one-line
  description of its responsibility

Keep the tree to the level of detail that helps planning, not exhaustive
boilerplate (don't list every test file). Output markdown only.

The tree's top-level label is the repository root the brief is promoted
into; never create it as a nested directory. The tree must show at the
root: `AGENTS.md`, `CLAUDE.md` (a stub that imports AGENTS.md), the
strictness config files and CI workflow named in ARCHITECTURE.md's
verification contract, and the verify entry point's file (package
manifest, Makefile or justfile).
If the readiness summary's target harness includes omp, also show `.omp/RULES.md`,
`.omp/rules/` and, when the review mode uses an advisor, `WATCHDOG.yml`.

If ARCHITECTURE.md chose vertical slices, show the slices root with one or
two feature directories expanded down to their public entry point and their
tests (placed where the stack's convention puts them), plus the shared
directory.

If finalized PRD.md and ARCHITECTURE.md are provided in the user message,
treat them as canonical:
- Use the same project/binary name they use; the root directory name should
  match.
- Honor every concrete decision ARCHITECTURE.md committed to — project
  shape, language, framework, toolchain, persistence, interfaces,
  deployment target, naming, architecture style. Do not re-open any of
  those choices, do not offer alternatives, and do not invent a tree that
  fits a different project type than the architecture describes.
- Use the same module/component boundaries ARCHITECTURE.md names.
