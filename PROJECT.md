# project-decomposer

A Claude Code and Codex plugin (`/decompose` and `/retrofit`, or
`$decompose` and `$retrofit` in Codex) that interviews a developer about an
app idea (or surveys an existing repository) and emits a coherent set of
markdown artifacts to feed to a coding assistant, using the host session's
auth — no separate API key required. The skills also run in omp. A
standalone Rust CLI, now deprecated and frozen at manifest v2, drives the
0.2.0 interview against the Anthropic or OpenAI API.

## Goal

Turn "I have a vague app idea" into a grounded starting point for an AI
coding assistant in one short interview. The artifacts are designed to be
dropped into an empty project directory and read by an assistant as the
canonical brief:

- `PRD.md` — problem, users, goals, non-goals, user journeys, success
  criteria.
- `ARCHITECTURE.md` — high-level shape, architecture style and boundary
  enforcement, components, data model, external surfaces, verification
  contract, key decisions + rejected alternatives, open questions. The
  canonical resolver for every concrete decision (project shape, language,
  stack, persistence, interfaces, deployment, naming, quality).
- `FILE_TREE.md` — directory layout with one-line per-path responsibilities.
- `AGENTS.md` — at most 100 lines of declarative guidance for an AI
  assistant: commands, layout and boundaries, workflow and test discipline,
  escape-hatch policy, canonical examples, things to avoid.
- `CLAUDE.md` — the one-line stub `@AGENTS.md`.
- `TASKS.md` — ordered checkbox build plan grouped by milestones, with
  file-touch annotations and a `Done when:` criterion per task.
- omp profile (only when the project targets omp): `.omp/RULES.md`,
  `.omp/rules/*.md` stream rules, and `WATCHDOG.yml` when the review mode
  uses an advisor.

Plus `manifest.json` (v3) capturing the session, model, target harness,
transcript, readiness summary, and artifact paths.

## Status

**v0.3.0 plugin (2026-12-10)** folds in the useful parts of an external
"AI-native best practices" review, minus its machinery that didn't work on
omp:

- A tenth interview category, `quality`: target harness, architecture
  style and boundary enforcement, verification gate, test discipline,
  escape-hatch policy, review mode.
- ARCHITECTURE gains "Architecture style and boundaries" (vertical slices
  by default for feature-shaped apps, style-per-shape otherwise, the
  enforcing tool named) and "Verification contract" sections, informed by
  `prompts/strictness_reference.md`.
- TASKS gets `Done when:` criteria, test-first ordering for test-first
  areas, a Milestone 1 verification setup, and a golden-files task.
- `CLAUDE.md` becomes a stub importing `AGENTS.md`. Verified in omp:
  with both files at the root, omp loads only `CLAUDE.md`, and the
  `@AGENTS.md` import expands inline. omp task subagents drop files named
  `AGENTS.md` but keep `CLAUDE.md` and imported text, so the stub is what
  gets the brief to subagents.
- omp profile output, an offer-to-promote step, manifest v3. (Manifest v2,
  from the June Codex parity work, added `AGENTS.md` as a verbatim copy of
  `CLAUDE.md`; v3 makes `AGENTS.md` canonical and `CLAUDE.md` the stub, and
  adds `harness`, the `quality` category and the omp artifact kinds.)
- `/retrofit` skill for existing repositories.

**Standalone CLI** is deprecated: functional and end-to-end smoke-tested on
Opus 4.7, but frozen at manifest v2. It compiles its own copy of the 0.2.0
prompts (`crates/decomposer-core/src/prompts/frozen/`) because the plugin
prompts now reference a category and artifacts its JSON schemas and
`ArtifactKind` set don't model, and it prints a deprecation warning.

**Codex plugin:** since 0.3.0 the Codex plugin is the same directory as the
Claude Code one — `plugin/decompose/.codex-plugin/plugin.json` (name
`decompose-codex`, so existing Codex installs upgrade) next to
`.claude-plugin/plugin.json`. The June version (`plugin/decompose-codex/`)
kept its own copy of the prompts; it is gone. A symlinked copy doesn't work:
`codex plugin add` copies the plugin directory into its cache and drops
symlinks (verified with Codex CLI 0.153.3), so the skills must be real files
in one directory.

**v2 Claude Code plugin** shipped at `plugin/decompose/`, validated on two
live runs (a Rust CLI tool, a NeoForge Minecraft mod). The plugin uses
the host Claude conversation as the model — no `ANTHROPIC_API_KEY`
required on the plugin path. Slug, summary, and artifact rendering all
hold cross-artifact consistency.

**The plugin is fully self-contained** (as of the binary-decoupling
refactor): it ships the canonical prompt templates under
`skills/decompose/prompts/` and reads them + writes the artifacts and
`manifest.json` itself via the host conversation's Read/Write tools. It
no longer shells out to the `decomposer` binary at all — there is no
native dependency on the plugin path. **Re-validated** with a cold live run
(`water-logged`, a water-intake CLI) on 2026-05-31: the model read the
bundled prompts, the 3-stage render held cross-artifact consistency, and
the hand-written `manifest.json` deserialized cleanly into the real
`Manifest` serde type (round-trip verified, manifest v1).

What works:

- Two providers in v1 standalone: Anthropic (Messages API + tool_use)
  and OpenAI (Chat Completions + function calling). Provider-agnostic
  `LlmClient` trait.
- Interactive TTY mode (`rustyline`) and machine-readable `--json` mode
  on the same code path.
- Adaptive interview driven by two tools: `ask_next_question` and
  `signal_ready`. Budget enforced on `transcript.len()`, so `/back`
  rewinds without expanding the budget.
- Resume from a prior `manifest.json`: continues a half-done interview
  or re-renders artifacts from a completed session.
- 9 unit/integration tests pass; `MockClient` covers the engine loop
  without API access.
- v2 plugin: self-contained — ships the prompt templates and writes
  artifacts + manifest itself via the host conversation, no binary call.
  (The CLI retains `prompts` / `write-artifacts` subcommands as a generic
  external-driver surface, now unused by the plugin.)

What's been verified live (across PRD, ARCH, FILE_TREE, CLAUDE.md, TASKS):

- Cross-artifact name consistency — slug derives from the committed
  project name via `Session::rename`, not from the user's vague idea
  string.
- No outer code-fence wrapping on any artifact (defensive fence-strip
  in `write-artifacts` for the plugin path; explicit prompt directive
  in `render_claude_md.md` for v1).
- `TASKS.md` respects PRD non-goals and ends with an explicit
  "Out of scope (not scheduled)" section.
- Architect commits to every concrete decision the interview surfaces;
  no "X or Y" hedging in FILE_TREE / CLAUDE.md / TASKS.
- Anti-drift discipline: interviewer probes the `stack` category
  (project shape, language, framework, persistence, deployment,
  naming); every category and every stack item lands in one of the
  named states (covered-in-transcript, covered-by-idea-string,
  committed, deferred, conditional, or N/A-with-reason). The readiness
  summary enumerates which stack decisions are user-committed vs
  architect-committed.

## Architecture

The plugin at `plugin/decompose/` is the maintained product; the Cargo
workspace holds the deprecated standalone CLI:

- `decomposer-core` (library, deprecated) — engine, session, provider
  trait, Anthropic + OpenAI impls, render orchestration, manifest v2.
  Compiles in its frozen copy of the 0.2.0 prompts (`src/prompts/frozen/`) via
  `include_str!`, and exposes `pub fn interviewer_prompt()` /
  `pub fn render_prompt(kind)` for the CLI's own subcommands.
- `decomposer-cli` (binary, deprecated) — thin wrapper: argv parsing,
  TTY/JSON I/O, filesystem side of artifact writing. Also carries `prompts`
  / `write-artifacts` subcommands as a generic external-driver surface.

The plugin and the CLI shared prompt text through a cross-tree
`include_str!` through plugin 0.2.0; the 0.3.0 prompts diverged (manifest
v3), so the CLI keeps its own frozen copy.

### Render contract — 3 stages, not parallel

The plugin's Phase 2 (and `engine::render_all` in the frozen v1 CLI) runs
renders in three sequential stages. **Load-bearing for cross-artifact
consistency.** Do not collapse to all-parallel.

1. **PRD** alone. Establishes names, scope, non-goals from the
   transcript.
2. **ARCHITECTURE** with PRD as prior context. Required to pin every
   ambiguity the PRD leaves open, including the quality decisions. The
   prompt explicitly bans "X or Y" hedging in the doc body — rejected
   alternatives go in the key-decisions section. Transcript-stated user
   preferences are hard constraints; architect commits only on what the
   user deferred.
3. **FILE_TREE, AGENTS.md, TASKS** (plus the omp profile when the target
   harnesses include omp)
   in parallel, each given PRD + ARCHITECTURE as prior context, instructed
   to "honor every concrete decision ARCHITECTURE.md committed to." (v1:
   FILE_TREE, CLAUDE.md, TASKS.)

### v1 `--json` protocol (deprecated CLI)

Used by external drivers other than the Claude Code plugin. One JSON
object per line both directions:

- Out: `{"type":"question", "turn":N, "of_max":M, "category":"...", "question":"..."}`
- In: `{"type":"answer", "text":"..."}`
- Out (terminal): `{"type":"done", "manifest_path":"..."}`

### Plugin — self-contained (no binary)

The plugin at `plugin/decompose/` (Claude Code and Codex) does everything
in the host conversation, with no `decomposer` binary call:

- **Prompts** ship as files under
  `plugin/decompose/skills/decompose/prompts/` (`interviewer.md`,
  `render_prd.md`, `render_architecture.md`, `render_file_tree.md`,
  `render_agents_md.md`, `render_tasks.md`, `render_omp_profile.md`, and
  the `strictness_reference.md` input). SKILL.md instructs the model to
  Read them as instructions. The `retrofit` skill reuses
  `render_agents_md.md`, `render_omp_profile.md` and
  `strictness_reference.md` from `../decompose/prompts/`.
- **The omp stream rules** live once, in `strictness_reference.md`. The
  omp profile copies them verbatim into a project's `.omp/rules/`; the
  same files installed at user level (`~/.omp/agent/rules/`) share their
  names, so a project copy overrides rather than double-fires.
- **Artifact + manifest writing** is done by the model with the Write
  tool. SKILL.md specifies the slug rule, the `./decomposed/{slug}/`
  layout, the exact `manifest.json` v3 shape (snake_case category/kind
  values, `harness`, the `quality` category, `agents_md` and omp artifact
  kinds), and the promote step. SKILL.md is now the only definition of
  manifest v3; the Rust `Manifest` type stays at v2.

The plugin renders bodies via the host Claude conversation (so session
auth is inherited for free) and orchestrates the 3-stage order
explicitly.

**Legacy external-driver surface:** the deprecated CLI still has
`decomposer prompts <kind>` and `decomposer write-artifacts ...`
subcommands (flat JSON in, writes v1 artifacts + manifest). Removing the
crates entirely is a clean separable follow-up.

## Cost & latency shape

**v1 standalone** per session, on Opus 4.7 (≈$15/Mtok input, $75/Mtok output):

- Interview: one call per question. Min 6, max 15 questions default
  → typically ~$0.05–0.20 depending on transcript depth.
- Render: 5 artifact calls (1 PRD, 1 ARCH, 3 parallel). PRD + ARCH are
  injected into the final 3 as ~6–10 kB of prior context. Rendering
  cost typically ~$0.30–0.60 on Opus.
- Wall clock: roughly 3× the original parallel render (3 sequential
  stages instead of 1). Acceptable price for cross-artifact consistency.

On Haiku 4.5 (≈$1/Mtok input, $5/Mtok output), the same session is
roughly 1/10th the cost.

**v2 plugin path** uses the host Claude Code session's billing — no
direct API calls from the binary. For Pro/Max subscribers the marginal
session cost is effectively zero; for API-key Claude Code users it bills
to the same key, no second key to provision.

## Follow-ups

Tracked here so they don't get lost between sessions.

- **~~Re-validate self-contained plugin (post binary-decoupling).~~ DONE
  2026-05-31.** Cold `/decompose` run (`water-logged`) via
  `claude --plugin-dir`: (a) the model found and read the bundled
  `skills/decompose/prompts/*.md`, (b) the 3-stage render held
  cross-artifact consistency (binary name, Rust/SQLite/clap, configurable
  units, midnight+streak rules all consistent; rejected alts correctly in
  key-decisions; no outer fences), and (c) the hand-written `manifest.json`
  deserialized into the real `Manifest` type and round-tripped. The
  marketplace form is now unblocked.
- **Remove the deprecated CLI crates.** The v1 parity, prompt-caching and
  extra-provider follow-ups were dropped with the deprecation. Deleting
  `crates/` (and the Cargo workspace) is one separable commit once nobody
  relies on `decomposer --resume` for old v1/v2 manifests.
- **Diversity testing.** Run `/decompose` cold on a few more idea
  shapes — a library, a web service, a one-off script — to stress-test
  whether the checklist-review and idea-covers-category rules hold
  beyond CLI tools and game mods. Each run is ~$1.
- **Resume / re-render in the plugin path.** v1 has resume via
  `--resume <manifest>`; the plugin path currently has no equivalent.
  If a user wants to revise after seeing the output they have to re-run
  from scratch.
- **Submit to the `claude-community` marketplace.** ✅ **SUBMITTED
  2026-05-31** via the in-app form. Now awaiting Anthropic's review; on
  approval the plugin is SHA-pinned into the community catalog and the
  public `marketplace.json` syncs nightly. (Corrected 2026-05-31 from the
  official Claude Code docs — the earlier "submit to
  `claude-plugins-official`" framing was wrong on every point.) The facts:
  - **`claude-plugins-official`** is curated by Anthropic at its sole
    discretion. **There is NO application process**, and no form/PR adds a
    plugin to it. Don't target it. (The `clau.de/plugin-directory-submission`
    short-link just 302-redirects to the docs section
    `code.claude.com/docs/en/plugins#submit-your-plugin-to-the-official-marketplace`
    — it is not a form.)
  - **`claude-community`** (`anthropics/claude-plugins-community`) is the
    public community marketplace where third-party submissions land after
    review. Users add it with
    `/plugin marketplace add anthropics/claude-plugins-community` and
    install as `@claude-community`. **This is our target.**
  - **How to submit:** one of two in-app forms (login required):
    Claude.ai → `https://claude.ai/settings/plugins/submit`, or
    Console → `https://platform.claude.com/plugins/submit`.
  - **Before submitting:** `claude plugin validate --strict ./plugin/decompose`
    must pass (it does, 2026-05-31). The review pipeline runs the same
    check + automated safety screening.
  - **After approval:** the plugin is SHA-pinned into the community catalog
    (`.claude-plugin/marketplace.json`); CI bumps the pin as we push new
    commits; the public catalog syncs nightly (so expect a delay between
    approval and appearing installable).
  Details for the form:
  - **Plugin name:** `decompose`
  - **Source repo:** `https://github.com/kilsekddd/project-decomposer`
  - **Plugin path in repo:** `plugin/decompose` (manifest at
    `plugin/decompose/.claude-plugin/plugin.json`, version `0.1.0`)
  - **Homepage:** `https://github.com/kilsekddd/project-decomposer`
  - **Security profile:** self-contained — markdown skill + bundled
    prompt files, no native binary, no MCP server, no network calls on
    the plugin path. (The binary-decoupling refactor removed the former
    `cargo install decomposer-cli` dependency.)
  **Was gated on diversity testing** — that's cleared, and the post-refactor
  re-validation gate is now also cleared. All prerequisites below are done;
  the community form is ready to submit. Prerequisites:
  - [x] Re-validate the self-contained plugin flow post-refactor (cold
        `/decompose` run `water-logged`, 2026-05-31): model read the bundled
        prompts, 3-stage render held consistency, and the model-written
        `manifest.json` deserialized into the real `Manifest` type
        (round-trip verified).
  - [x] Library-shaped idea exercised end-to-end (`webvtt-parser-lib`).
  - [x] Web-service / daemon idea exercised end-to-end (`stripe-webhook-relay`).
  - [x] One-off-script idea exercised end-to-end (`topfiles`).
  - [x] Any bugs surfaced by those runs fixed. The
        "architect-addresses-this" category loophole exposed by
        `stripe-webhook-relay` was closed by tightening the
        interviewer prompt; the `brookmark` test then asked all 9
        categories explicitly and recorded the resolution in the
        readiness summary (commit `c0e21d1`). Also fixed: the `stack`
        category was missing from the v1 ask_next_question JSON
        schema, which would have broken v1 standalone for any
        stack-category question.
  - [x] v1 ↔ v2 parity audit done for the common case:
        `signal_ready` now carries an optional `project_name` field,
        the engine calls `session.rename` when present, and the
        standalone CLI gets the same slug-from-committed-name
        behavior as the plugin's `--name` flag (commit `c0e21d1`).
        **Known limitation:** when the user defers naming and the
        architect commits the name during render, the standalone CLI
        slug still derives from `idea` — there's no post-render
        rename hook. The plugin path handles this case because
        SKILL.md instructs the model to read the committed name from
        the rendered ARCH and compute the output slug from it directly.
  - [x] LICENSE files committed (MIT OR Apache-2.0).
  - [x] README is presentable on the GitHub front page.

## Install (end users)

```sh
# Add the marketplace
claude plugin marketplace add kilsekddd/project-decomposer

# Install the plugin (self-contained — no binary needed)
claude plugin install decompose@project-decomposer
```

Restart Claude Code, then run `/decompose` in an empty project
directory.

The standalone Rust CLI (BYO-API-key, non-Claude-Code use) is a separate
install and is **not** required for the plugin:

```sh
cargo install --git https://github.com/kilsekddd/project-decomposer decomposer-cli
```
