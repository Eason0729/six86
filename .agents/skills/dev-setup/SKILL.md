---
name: dev-setup
description: >-
  Check and set up the local development environment for six86 (rustup, cargo,
  rustfmt, clippy, just, nasm, emu2, gh, and optional Windows cross-compile tools)
  using each tool's official README and installation docs. Use when onboarding a
  new machine or teammate, or when a required build or verification tool is missing.
---

# Development environment setup

Read `docs/build-instructions.md` first for the canonical list of prerequisites and verification layers.

## 1. Detect the platform and installed tools

Run one read-only check to inspect the host platform and every required tool:

```bash
uname -s -m
for cmd in rustup rustc cargo just nasm ndisasm emu2 gh zig; do
  if command -v "$cmd" >/dev/null 2>&1; then
    printf '%-10s found   %s\n' "$cmd" "$(command -v "$cmd")"
  else
    printf '%-10s missing\n' "$cmd"
  fi
done
rustup component list --installed 2>/dev/null | grep -E 'rustfmt|clippy' || true
cargo zigbuild --version 2>/dev/null || true
gh auth status 2>/dev/null || true
```

If the host is native Windows rather than Linux, macOS, or Windows Subsystem for Linux (WSL), inform the user that `emu2` and `justfile` recipes target a Unix shell and recommend WSL2 for headless DOS verification.

Report the results as a short status table (`Tool | Status | Scope`).

## 2. Install missing tools from official docs

Do not guess package names or copy outdated one-liners.
For each missing tool, consult its official README or installation page and present the exact command to the user before running it:

| Tool | Scope | Official README or install docs |
| :--- | :--- | :--- |
| `rustup` and `cargo` (`rustc` edition 2024, `rustfmt`, `clippy`) | Required | https://rustup.rs and https://github.com/rust-lang/rustup#installation |
| `just` | Required | https://github.com/casey/just#installation |
| `emu2` (headless 16-bit DOS runner) | Required for DOS runs | https://github.com/dmsc/emu2 |
| `gh` (GitHub CLI for `pr-workflow`) | Required for PR workflow | https://github.com/cli/cli#installation |
| `nasm` and `ndisasm` | Optional locally (used in CI) | https://www.nasm.us |
| `zig` and `cargo-zigbuild` | Optional (`just build-win`) | https://ziglang.org/learn/getting-started/ and https://github.com/rust-cross/cargo-zigbuild#installation |

Follow these installation rules:

- Ask the user before running `sudo`, a system package manager, a remote shell script (`curl | sh`), or edits to shell startup files (`~/.bashrc`, `~/.zshrc`).
- After installing `rustup`, ensure the toolchain supports Rust edition 2024 and install `rustfmt` and `clippy`:
  ```bash
  rustup update stable
  rustup component add rustfmt clippy
  ```
- When building `emu2` from source, clone into `target/tools/emu2-src` instead of `/tmp`, compile with `make`, and install the binary into `~/.local/bin/emu2`.
  ```bash
  mkdir -p target/tools "$HOME/.local/bin"
  git clone --depth 1 https://github.com/dmsc/emu2.git target/tools/emu2-src
  make -C target/tools/emu2-src
  install -m 0755 target/tools/emu2-src/emu2 "$HOME/.local/bin/emu2"
  ```
- If `~/.local/bin` is not on `PATH`, show the user the exact export line for their shell profile instead of editing dotfiles silently.
- If `gh` is not authenticated, ask the user to run `gh auth login` in their own terminal with their own GitHub account.

## 3. Verify the workspace and repository labels

Run the full workspace verification gate:

```bash
just check
```

Confirm that `emu2` resolves on `PATH` and `gh auth status` succeeds.

If the user is initializing the shared GitHub repository for the first time, check whether the PR workflow labels exist with `gh label list`:
- `follows-pattern`
- `design-first`
- `new-pattern`
- `needs-human-escalation`

If any workflow label is missing, provide the `gh label create` commands or create them after user confirmation.
