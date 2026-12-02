# SiX86

Assembler (`asix86`) and linking loader (`ldsix86`) for the Simplified Instructional X86 (SiX86) architecture targeting 16-bit MS-DOS (Windows XP NTVDM).

## Workspace Layout

Each crate defines its interface and verification contract in its `Cargo.toml` description and crate-level `//!` documentation:

- `crates/six86-isa` — ISA definitions and 16-bit 8086 encoder.
- `crates/six86-obj` — Format-independent object module IR and wire codecs.
- `crates/asix86` — Two-pass assembler CLI.
- `crates/ldsix86` — Linking loader CLI.

## Format Strategy

- Object files: `six86-obj` isolates an in-memory object IR from wire codecs, emitting Beck `H`/`T`/`M`/`D`/`R`/`E` records by default and optional Intel OMF-86 (`.OBJ`) for Open Watcom interoperability.
- Executables: `ldsix86` emits flat MS-DOS `.COM` images by default and optional MZ `.EXE` images.

## Docs and Tooling

- Course specification: [docs/spec.md](docs/spec.md) summarizes the SiX86 ISA, directives, memory layout, and grading tiers from the course PDF.
- Build and verification: [docs/build-instructions.md](docs/build-instructions.md) covers the headless verification toolchain (`iced-x86`, `nasm`, `emu2`, `dosemu2`) and Windows host packaging.
- Script runner: This repository uses `just` (`justfile`) as its script runner; run `just --list` for available commands.
- Agent skills: Shared skills for technical prose, documentation, and semantic commits live in `.agents/skills/` (`technical-writing` and `git-commit`).
