//! Provider-agnostic system prompts and tool/function schemas.
//!
//! Keep these in one place so the Anthropic and OpenAI impls behave
//! identically up to their respective structured-output mechanisms.
//!
//! Frozen: the standalone CLI is deprecated. `frozen/` is a verbatim copy of
//! the plugin prompts as of plugin 0.2.0 / manifest v2 (nine categories,
//! `CLAUDE.md` plus an identical `AGENTS.md`). The maintained prompts live in
//! the plugin (`plugin/decompose/skills/decompose/prompts/`) and have moved on
//! (a tenth `quality` category, canonical `AGENTS.md`, the omp profile) in
//! ways this engine's JSON schemas and `ArtifactKind` set do not model, so the
//! CLI must not compile them in. Keeping the copy in-crate also makes
//! `include_str!` survive `cargo package`.

#![allow(dead_code)] // wired up by provider impls

pub const INTERVIEWER_SYSTEM: &str = include_str!("frozen/interviewer.md");

pub const RENDER_PRD: &str = include_str!("frozen/render_prd.md");
pub const RENDER_ARCHITECTURE: &str = include_str!("frozen/render_architecture.md");
pub const RENDER_FILE_TREE: &str = include_str!("frozen/render_file_tree.md");
pub const RENDER_CLAUDE_MD: &str = include_str!("frozen/render_claude_md.md");
pub const RENDER_TASKS: &str = include_str!("frozen/render_tasks.md");
