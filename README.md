# SiX86

Assembler (`asix86`) and linking loader (`ldsix86`) for the Simplified Instructional X86 (SiX86) architecture.
SiX86 targets a 16-bit Intel 8086 CPU running in MS-DOS, including Windows XP NTVDM.

Course specification reference: `data/07-AY115A-E247400-Course_Project /E247400-AY115A-TGP-(SiX86)-R0.pdf` (`data/` is gitignored).

## Target Runtime Contract

- **Host vs. target:** `asix86` and `ldsix86` run on Linux or Windows. Only the linked 8086 binary executes in MS-DOS or Windows XP NTVDM.
- **Address space:** Single 64 KiB segment (`0x0000` to `0xFFFF`), little-endian, 2's complement integers.
- **Memory layout:**
  - `0x0000..=0x00FF`: MS-DOS Program Segment Prefix (PSP).
  - `0x0100..=0x010F`: SiX86 reserved area (16 bytes for the startup trampoline).
  - `0x0110..=0xFFFF`: User program area (maximum 65,263 bytes).
- **System interface:** User programs invoke MS-DOS `INT 0x21` for I/O and execute `RET` to terminate.

## Workspace Layout

Each crate documents its own responsibilities, interfaces, and test contracts in its `Cargo.toml` description and crate-level `//!` documentation:

| Crate | Path | Responsibility |
| :--- | :--- | :--- |
| `six86-isa` | `crates/six86-isa` | Register file, mnemonic table, addressing modes, and 8086 encoder. |
| `six86-obj` | `crates/six86-obj` | Format-independent object module IR and Beck / OMF-86 codecs. |
| `asix86` | `crates/asix86` | Two-pass assembler CLI emitting `.obj` and `.lst` files. |
| `ldsix86` | `crates/ldsix86` | Linking loader CLI emitting MS-DOS `.COM` (and optional MZ `.EXE`) binaries. |

## Format Strategy

- **Object files:** The assembler and linker operate on the `six86-obj` in-memory IR. Beck `H`/`T`/`M`/`D`/`R`/`E` text records are the default wire format for the course rubric. An optional Intel OMF-86 (`.OBJ`) codec supports two-way interoperability tests with Open Watcom `wlink` and `wasm`.
- **Executables:** Flat `.COM` output is the default because the SiX86 memory layout matches MS-DOS `.COM` loading directly. Optional MZ `.EXE` output adds a 32-byte header and a startup stub in `0x0100..=0x010F`.

## Headless Toolchain and Verification

Development and GitHub Actions CI run headlessly on Linux without a GUI virtual machine.

| Verification layer | Tool | Role |
| :--- | :--- | :--- |
| Instruction encoding | `iced-x86` (Rust dev-dependency) | Decodes emitted 16-bit 8086 bytes in-process during `cargo test`. |
| Independent oracle | `nasm` / `ndisasm -b 16` | Cross-checks reference encodings and disassembles linked binaries. |
| Daily CLI and CI execution | [`emu2`](https://github.com/dmsc/emu2) | Runs `.COM` and MZ `.EXE` binaries in the terminal with Unix pipes and exit codes. Use `EMU2_DEBUG=cpu,dos,int` for execution traces. |
| FreeDOS kernel check | `dosemu2 -dumb -quiet` | Optional headless check against a real FreeDOS kernel for PSP and loader fidelity. |
| OMF-86 interoperability | Open Watcom v2 (`wlink`, `wasm`, `wdis`) | Optional check linking `asix86` OMF objects with `wlink` and `wasm` objects with `ldsix86`. |
| Windows XP NTVDM parity | Windows XP VM | Final smoke test before course checkpoints and the Week 18 demo. |

### Windows Host Packaging

- To build standalone 64-bit Windows host binaries for demo day, run `just build-win` (requires `cargo zigbuild`).
- Current Rust toolchains target Windows 10 or newer by default. If a course requirement mandates running `asix86.exe` inside a 32-bit Windows XP VM, link Windows XP thunks (`yy-thunks`) or build a C/Zig host shim.

## Development Workflow

Run common tasks through `just` (see `justfile`):

```bash
just check      # Format check, clippy with -D warnings, tests, and rustdoc check
just test       # Run workspace unit, snapshot, and integration tests
just disasm out.com   # Disassemble a 16-bit binary with ndisasm
just run out.com      # Execute a 16-bit binary under emu2
just build-win  # Cross-compile standalone Windows x64 binaries with cargo zigbuild
```

## Documentation and Agentic Conventions

- **Shared agent skills:** Project skills for technical prose, documentation, and semantic commits live under `.agents/skills/` (`technical-writing` and `git-commit`).
- **Single source of truth:** Define each cross-cutting fact once in `README.md`, and define crate-specific contracts in each crate's `Cargo.toml` and crate-level `//!` doc. Avoid extra Markdown files unless those locations cannot hold the information.
- **Code comments:** Write no comment by default. Add a one-line comment only when a fact (constraint, invariant, or non-obvious reason) is absent from names, types, and signatures.
- **Formatting and lints:** Format all Rust code with `cargo fmt` (`rustfmt.toml`) and keep `cargo clippy --all-targets -- -D warnings` clean. Workspace lints forbid `unsafe` code.
- **Test artifacts:** Keep temporary build outputs inside `/target` (never `/tmp`). Use `insta` snapshots for `.obj` and `.lst` golden outputs.
