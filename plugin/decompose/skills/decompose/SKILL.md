---
name: decompose
description: |
  Turn a vague app idea into a coherent starting brief — PRD, Architecture, File Tree, AGENTS.md (with a CLAUDE.md stub), and Tasks markdown, plus omp enforcement files when the project targets omp — via a focused interview. Use when the user is starting a new project, scaffolding from an idea, asks to decompose or plan a project, or explicitly invokes /decompose or $decompose.
---

# project-decomposer

Run a short interview, then render the canonical artifacts (PRD.md,
ARCHITECTURE.md, FILE_TREE.md, AGENTS.md, CLAUDE.md, TASKS.md), the omp
enforcement files when the target harness includes omp, and
`manifest.json` into `./decomposed/{slug}/`. Then offer to promote the live
files to the repo root. **You** (the host conversation — Claude Code, Codex
or omp) do all the work: the prompt templates ship as files inside this
skill, and you read them, run the interview, render the bodies, and write
the files yourself. No external binary and no separate API key are
required.

The prompt files live in the `prompts/` directory next to this SKILL.md.
Read each one when its step comes; treat its contents as your instructions
for that step, not as text to echo to the user.

| Prompt file | Used in |
|---|---|
| `interviewer.md` | Phase 1 |
| `render_prd.md` | Phase 2, Stage 1 |
| `render_architecture.md` | Phase 2, Stage 2 (with `strictness_reference.md`) |
| `render_file_tree.md`, `render_agents_md.md`, `render_tasks.md` | Phase 2, Stage 3 |
| `render_omp_profile.md` | Phase 2, Stage 3, only when the target harnesses include omp (with `strictness_reference.md`) |
| `strictness_reference.md` | Reference input, never rendered on its own |

## Preflight

1. Confirm the current working directory is where `./decomposed/{slug}/`
   should land. If the directory already contains a project, ask before
   proceeding.
2. Get the user's one-line app idea. If they haven't given one, ask for it
   in a single sentence.
3. Check that you can read the prompt files: read `prompts/interviewer.md`
   now. If it can't be read (for example a headless Claude Code run that
   has no access to the plugin directory — rerun with
   `--add-dir <plugin dir>`), stop and tell the user. Never improvise the
   brief without the prompt files.

## Phase 1 — Interview

1. Read `prompts/interviewer.md` and treat its contents as your
   instructions for how to interview. It enumerates the ten categories
   (`problem`, `users`, `scope`, `non_goals`, `data_model`, `interfaces`,
   `stack`, `constraints`, `risks`, `quality`) and explains the anti-drift
   discipline.
2. Ask **one question at a time** in the conversation. Wait for the user's
   answer before the next question. Keep a running list of
   `{category, question, answer}` triples — you will serialize it later.
   If the user revises a previous answer mid-interview, update the entry
   in place rather than appending.
3. The `stack` category is load-bearing — it's how the brief avoids drift
   when features get added later. For each major stack decision (project
   shape, language, framework, persistence, deployment, naming), get one
   of four answer shapes: **committed** ("must be Rust"), **deferred**
   ("pick something sensible"), **conditional** ("Rust if it fits, else
   whatever"), or **N/A with reason** ("no framework — it's a single-file
   script"). Silent absence is a bug.
4. The `quality` category decides how the project proves its own work. Its
   seven items (target harness, architecture style, boundary enforcement,
   verification gate, test discipline, escape-hatch policy, review mode)
   take the same four answer shapes. The **target harnesses** (any
   combination of Claude Code, Codex and omp) must be stated by the user or
   by the idea — they decide which files you write.
5. **Before stopping, walk the commitment checklist deliberately** — don't
   assume any item is irrelevant just because it didn't come up:
   - For each of the ten categories, you should be able to point to
     either: (a) a transcript entry, (b) the user's original one-line idea
     if it already covers the category (e.g. "problem: covered by the
     idea — chickens turn into flaming missiles when disturbed"), or
     (c) an explicit N/A with reason ("data_model N/A — stateless CLI
     over git"). These are the **only three** valid resolutions —
     "the architect will address this" is **not** valid at the category
     level. If a category (e.g. `risks`) is unresolved, ask one more
     question or get the user to mark it N/A with reason. Record the
     resolution in the readiness summary.
   - For each major stack decision and each quality item, confirm it's
     committed / deferred / conditional / N/A-with-reason. Don't assume
     "framework isn't needed" without the user actually saying so.
   - If you find a gap during this review, ask one more question.
6. Aim for 10–14 questions; the hard cap is 18. Staying inside it depends
   on the interviewer's rule that one question may cover several items of
   the same category, and on the idea covering what it already states. Stop
   when the checklist above passes. Produce a **3–6 sentence readiness
   summary** that names
   the target harness and explicitly lists user-committed decisions,
   decisions the architect must make on the user's behalf, and any N/A
   items with reason. **Keep this summary verbatim — it goes into
   `manifest.json` (`session.summary`) and the render prompts in Phase 2
   read it.**
7. **Identify the project name.** If the user committed a concrete name
   during the `stack` interview (e.g. "diffrep"), remember it for the slug.
   If they deferred naming, the ARCHITECTURE render in Phase 2 will commit
   one — pull it from there. The committed name (not the user's vague
   one-line idea) drives the output directory.

## Phase 2 — Render (3 stages, strict order)

The 3-stage render is load-bearing for cross-artifact consistency — do not
collapse to a single parallel batch. Each stage's prompt is a file in
`prompts/`; read it and treat it as the rendering instruction. Every stage
also gets the readiness summary. Produce each markdown body as **plain
markdown with no outer code fences** (don't wrap the whole document in
```` ```markdown ... ``` ````).

**Stage 1 — PRD.** Read `prompts/render_prd.md`. Render the PRD body from
the transcript alone.

**Stage 2 — ARCHITECTURE.** Read `prompts/render_architecture.md` and
`prompts/strictness_reference.md`. Render the ARCHITECTURE body using the
PRD body from Stage 1 as prior context, plus the readiness summary. The
architecture prompt forbids "X or Y" hedging in the doc body; commit to
choices and put rejected alternatives in the key-decisions section. It must
include the "Architecture style and boundaries" and "Verification contract"
sections.

**Stage 3 (parallel) — FILE_TREE, AGENTS.md, TASKS, and the omp profile.**
Read `prompts/render_file_tree.md`, `prompts/render_agents_md.md`, and
`prompts/render_tasks.md`; when the target harnesses include omp, also
read `prompts/render_omp_profile.md` (with `prompts/strictness_reference.md`).
Render each body using **both** the PRD and ARCHITECTURE bodies as prior
context. Each prompt says to honor every concrete decision ARCHITECTURE.md
committed to — follow that. These renders are independent; run them in
parallel where possible (a subagent per body is a good fit for long
interviews where context bloat is a concern — pass it the prompt, the
readiness summary and the PRD/ARCHITECTURE bodies, and have it return the
rendered body).

AGENTS.md has a hard limit of 100 lines. Count them; if the body is longer,
re-render it tighter (replace detail with pointers to ARCHITECTURE.md) —
never truncate it.

## Phase 3 — Write artifacts

Compute the **slug** from the committed project name (Phase 1 step 7) by
lowercasing it, replacing every run of non-alphanumeric characters with a
single hyphen, and trimming leading/trailing hyphens (e.g. `diffrep` →
`diffrep`, `Stripe Webhook Relay` → `stripe-webhook-relay`). If no name was
ever committed, fall back to slugifying the user's one-line idea the same
way. The output directory is `./decomposed/{slug}/`.

Write each file:

- `./decomposed/{slug}/PRD.md`
- `./decomposed/{slug}/ARCHITECTURE.md`
- `./decomposed/{slug}/FILE_TREE.md`
- `./decomposed/{slug}/AGENTS.md`
- `./decomposed/{slug}/CLAUDE.md` — exactly one line, `@AGENTS.md`, and
  nothing else. Claude Code and omp both expand the import. Never put
  content here: omp loads one project context file per directory, picks
  CLAUDE.md over AGENTS.md, and its task subagents drop files named
  AGENTS.md, so they receive AGENTS.md's text only through this import.
- `./decomposed/{slug}/TASKS.md`
- Target harnesses include omp: split the omp profile body at its
  `===== FILE: <path> =====` lines and write each file to
  `./decomposed/{slug}/<path>` (`.omp/RULES.md`, `.omp/rules/<name>.md`,
  and `WATCHDOG.yml` when the review mode uses an advisor).

Then write `./decomposed/{slug}/manifest.json` with exactly this shape (it
is the on-disk contract — keep the field names, the snake_case
category/kind values, and `version: 3`):

```json
{
  "version": 3,
  "slug": "<slug>",
  "idea": "<the user's original one-line idea>",
  "provider": "<host running this skill: claude-code, codex or omp>",
  "model": "<model id if you know it, else the same value as provider>",
  "created_at": "<current UTC time, RFC 3339, e.g. 2026-05-31T17:45:00Z>",
  "harness": ["<each target harness from the interview: claude-code, codex, omp>"],
  "session": {
    "idea": "<same one-line idea>",
    "slug": "<slug>",
    "budget": { "min": 6, "max": 18 },
    "phase": "done",
    "transcript": [
      { "category": "problem", "question": "...", "answer": "..." },
      { "category": "quality", "question": "...", "answer": "..." }
    ],
    "summary": "<the verbatim readiness summary from Phase 1 step 6>"
  },
  "artifacts": [
    { "kind": "prd",           "path": "decomposed/<slug>/PRD.md" },
    { "kind": "architecture",  "path": "decomposed/<slug>/ARCHITECTURE.md" },
    { "kind": "file_tree",     "path": "decomposed/<slug>/FILE_TREE.md" },
    { "kind": "agents_md",     "path": "decomposed/<slug>/AGENTS.md" },
    { "kind": "claude_md",     "path": "decomposed/<slug>/CLAUDE.md" },
    { "kind": "tasks",         "path": "decomposed/<slug>/TASKS.md" },
    { "kind": "omp_rules_md",  "path": "decomposed/<slug>/.omp/RULES.md" },
    { "kind": "omp_ttsr_rule", "path": "decomposed/<slug>/.omp/rules/ts-suppression.md" },
    { "kind": "omp_ttsr_rule", "path": "decomposed/<slug>/.omp/rules/rust-allow-attribute.md" },
    { "kind": "watchdog",      "path": "decomposed/<slug>/WATCHDOG.yml" }
  ]
}
```

Category values in `transcript` must be snake_case from the set: `problem`,
`users`, `scope`, `non_goals`, `data_model`, `interfaces`, `stack`,
`constraints`, `risks`, `quality`. List only artifacts you actually wrote:
the `omp_*` and `watchdog` entries appear only when `harness` includes
`omp`, with one
`omp_ttsr_rule` entry per rule file (the template shows a TypeScript + Rust
project). The `artifacts[].path` values are relative to the current
working directory.

Show the user the manifest path and the list of files written.

## Phase 4 — Promote (offer, never assume)

Ask whether to copy the live files to the repo root (the current working
directory): PRD.md, ARCHITECTURE.md, FILE_TREE.md, AGENTS.md, CLAUDE.md,
TASKS.md, and, when the target harnesses include omp, the `.omp/` files and
`WATCHDOG.yml`. If the user
agrees, for each file:

- Target absent: copy it.
- Target identical: skip it.
- Target differs: show the diff and ask — overwrite, keep the existing
  file, or merge (you combine them, then show the result before writing).
- If `.claude/CLAUDE.md` or `.omp/AGENTS.md` exists, warn before copying:
  either one takes precedence over the root context files (omp keeps one
  project context file per directory level, and those providers rank
  higher), so the promoted AGENTS.md would be ignored. Ask how to proceed.

In the root AGENTS.md only (never the snapshot), add one line under
References: "`decomposed/{slug}/` is the frozen original brief; edit the
root copies." Keep the file within 100 lines.

If omp files were promoted and `omp` is on the
PATH, run `omp ttsr list --json` from the repo root and confirm each
project rule's `path` is under `.omp/rules/` (a user-level copy of the same
rule shares its name, so the plain listing can't tell them apart). Report what was
copied, skipped and merged, then offer to read AGENTS.md so the rest of the
conversation can pick up from the brief.

## Notes

- This skill is fully self-contained: it reads the bundled prompt files and
  writes the artifacts itself. There is no `decomposer` binary on the plugin
  path and no provider API key requirement. The same plugin directory
  serves Claude Code (`.claude-plugin/`) and Codex (`.codex-plugin/`).
- The standalone Rust CLI in the same repo is deprecated and frozen: it
  compiles a copy of the 0.2.0 prompts (nine categories, CLAUDE.md plus an
  identical AGENTS.md, manifest v2) and is not involved here.
- omp loads project stream rules only from the `.omp/` directory of the
  directory it was started in, so start omp from the repo root.
  `.omp/RULES.md` is found from any subdirectory.
- If the user wants to revise after seeing the output, the simplest path is
  to re-run from scratch — there is no in-place editing flow.
- The `manifest.json` exists for traceability and so a future tool could
  resume or re-render from a completed session; keep its shape stable.
  Version 2 added `agents_md` as a verbatim copy of CLAUDE.md. Version 3
  makes AGENTS.md canonical and `claude_md` the stub, and adds `harness`,
  the `quality` category, and the omp artifact kinds.
