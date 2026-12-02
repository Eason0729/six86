set shell := ["bash", "-euo", "pipefail", "-c"]

# Run the full local CI check sequence (format, clippy, test, rustdoc).
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Execute a 16-bit DOS binary under emu2.
run bin *args:
    emu2 "{{bin}}" {{args}}

# Execute a 16-bit DOS binary under emu2 with CPU and DOS interrupt tracing.
trace bin *args:
    EMU2_DEBUG=cpu,dos,int emu2 "{{bin}}" {{args}}

# Disassemble a 16-bit flat binary (default origin 0x0100 for .COM images).
disasm bin origin="0x0100":
    ndisasm -b 16 -o "{{origin}}" "{{bin}}"

# Cross-compile standalone 64-bit Windows host binaries.
build-win:
    cargo zigbuild --release --target x86_64-pc-windows-gnu --bins
