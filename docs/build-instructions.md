# Build and Verification Instructions

Development and GitHub Actions CI run headlessly on Linux without a GUI virtual machine.

## Prerequisites

- Rust toolchain: `cargo`, `rustc` (edition 2024), `rustfmt`, `clippy`.
- Script runner: `just` (run `just --list` to inspect available recipes).
- 8086 oracle: `nasm` and `ndisasm` (optional for local unit tests; installed in CI).
- Headless DOS runner: [`emu2`](https://github.com/dmsc/emu2) on `PATH`. Build from source with `git clone --depth 1 https://github.com/dmsc/emu2.git && make -C emu2` and install `emu2` to `~/.local/bin/emu2`.
- GitHub CLI: `gh` (authenticated with your own GitHub account for `.agents/skills/pr-workflow/SKILL.md`).

## Headless Verification Layers

| Layer | Tool | Purpose |
| :--- | :--- | :--- |
| Instruction encoding | `iced-x86` (Rust dev-dependency) | Decodes emitted 16-bit 8086 bytes in-process during `cargo test`. |
| Independent oracle | `nasm` / `ndisasm -b 16` | Cross-checks reference encodings and disassembles linked binaries. |
| Daily CLI and CI runner | `emu2` | Executes `.COM` and MZ `.EXE` binaries with Unix stdin/stdout pipes and exit codes. Set `EMU2_DEBUG=cpu,dos,int` for execution traces. |
| FreeDOS kernel check | `dosemu2 -dumb -quiet` | Optional headless check against a real FreeDOS kernel for PSP and loader fidelity. |
| OMF-86 interoperability | Open Watcom v2 (`wlink`, `wasm`, `wdis`) | Optional check linking `asix86` OMF objects with `wlink` and `wasm` objects with `ldsix86`. |
| Windows XP NTVDM parity | Windows XP VM | Final smoke test before course checkpoints and the Week 18 demo. |

## Windows Host Packaging

- To cross-compile standalone 64-bit Windows host binaries (`asix86.exe` and `ldsix86.exe`), install `cargo-zigbuild` and Zig, then run `just build-win`.
- Current Rust toolchains target Windows 10 or newer by default. If a course requirement mandates running `asix86.exe` inside a 32-bit Windows XP VM, link Windows XP thunks (`yy-thunks`) or build a C/Zig host shim.
