# Agent Instructions

## Architecture Invariants

- Keep `six86-isa` independent of object file formats, CLI parsing, and MS-DOS executable layout.
- Route all communication between `asix86` and `ldsix86` through the in-memory object IR in `six86-obj`.
- Keep Beck (`H`/`T`/`M`/`D`/`R`/`E`) and Intel OMF-86 serialization isolated inside `six86-obj` codecs.

## Documentation Pattern

While `six86` remains a small-to-medium workspace (a handful of crates, under ~10k LOC), place each fact in one canonical location instead of adding Markdown files:

| Kind of fact | Canonical location |
| :--- | :--- |
| Repo overview and crate index | [README.md](README.md) |
| Workspace invariants and agent rules | [AGENTS.md](AGENTS.md) |
| Course specification (use instead of PDFs in `data/`) | [docs/spec.md](docs/spec.md) |
| Toolchain, verification layers, and Windows packaging | [docs/build-instructions.md](docs/build-instructions.md) |
| Script-runner commands and usage | Inline comments in [justfile](justfile) (`just --list`) |
| Per-crate contracts, invariants, and test strategies | Each crate's `Cargo.toml` and `//!` crate-level docs |

- Do not duplicate facts across these locations, and do not mirror `justfile` recipes in Markdown.
- Do not commit scratch plans, notes, per-crate `README.md` files, or per-feature Markdown files (`PLAN.md`, `NOTES.md`, `TODO.md`).
- Only add another Markdown file (such as `ARCHITECTURE.md` or a nested `AGENTS.md`) when the workspace outgrows this scale and an existing location can no longer hold the facts cleanly.

## Workflow Rules

- Load `.agents/skills/technical-writing/SKILL.md` for prose and comments, and `.agents/skills/git-commit/SKILL.md` before committing.
- Follow `.agents/skills/issue-writing/SKILL.md` when creating, splitting, or revising GitHub issues.
- Follow `.agents/skills/pr-workflow/SKILL.md` before opening, updating, or undrafting a pull request.
- Use `.agents/skills/dev-setup/SKILL.md` when onboarding a machine or installing missing local tools.
- Run `just check` before committing.
- Keep build and test outputs inside `target/`; do not write temporary files to `/tmp`.
