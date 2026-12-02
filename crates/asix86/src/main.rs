//! Two-pass SiX86 assembler command-line interface (`ASiX86`).
//!
//! # Usage Contract
//!
//! ```text
//! asix86 <srcfile> <objfile> <lstfile> [--format beck|omf]
//! ```
//!
//! # Responsibilities
//!
//! - Parses fixed-format (required) and free-format (extension) SiX86 assembly source files.
//! - Resolves assembler directives (`START`/`END`, `BYTE`/`RESB`, `WORD`/`RESW`, `ORG`, `EQU`,
//!   `EXTREF`/`EXTDEF`, `CSECT`, `PROC`/`ENDP`), literals, and assembly-time expressions.
//! - Supports absolute programs starting at `0x0110` and relocatable programs starting at `0x0000`.
//! - Emits an object file via `six86-obj` (`beck` by default) and a printable Beck-style listing
//!   file containing source lines, generated machine code, and a symbol cross-reference table.
//!
//! # Verification
//!
//! Integration tests assemble fixture programs and lock `.obj` and `.lst` outputs with `insta`
//! snapshots.

fn main() {
    unimplemented!("asix86 CLI not yet implemented");
}
