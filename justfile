set shell := ["bash", "-euo", "pipefail", "-c"]

# Run all static checks, tests, and doc builds.
check: fmt-check lint test doc

# Format Rust source files.
fmt:
    cargo fmt --all

# Check Rust formatting without modifying files.
fmt-check:
    cargo fmt --all -- --check

# Run Clippy across all workspace targets.
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Run all workspace unit and integration tests.
test:
    cargo test --workspace

# Build workspace rustdoc and fail on warnings.
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Build emu2 locally into .tools/emu2 (requires a C compiler and git).
install-emu2:
    mkdir -p .tools
    if [ ! -d .tools/emu2-src ]; then git clone --depth 1 https://github.com/dmsc/emu2.git .tools/emu2-src; fi
    make -C .tools/emu2-src
    cp .tools/emu2-src/emu2 .tools/emu2

# Run a 16-bit DOS executable under emu2.
run bin *args:
    EMU2_BIN="${EMU2_BIN:-$(command -v emu2 || echo ./.tools/emu2)}"; \
    "$EMU2_BIN" "{{bin}}" {{args}}

# Run a 16-bit DOS executable under emu2 with CPU and DOS interrupt tracing.
trace bin *args:
    EMU2_BIN="${EMU2_BIN:-$(command -v emu2 || echo ./.tools/emu2)}"; \
    EMU2_DEBUG=cpu,dos,int "$EMU2_BIN" "{{bin}}" {{args}}

# Disassemble a 16-bit flat binary (default origin 0x0100 for .COM images).
disasm bin origin="0x0100":
    ndisasm -b 16 -o "{{origin}}" "{{bin}}"

# Cross-compile standalone 64-bit Windows binaries.
build-win:
    cargo zigbuild --release --target x86_64-pc-windows-gnu --bins
