//! Format-independent object module intermediate representation (IR) and wire codecs.
//!
//! The assembler (`asix86`) and linker (`ldsix86`) communicate through an in-memory object
//! representation containing control sections, program blocks, symbol definitions, `EXTDEF` and
//! `EXTREF` tables, relocation entries, and the execution entry address.
//!
//! Wire serialization is pluggable behind this IR:
//!
//! - **Beck format (default):** Text records (`H`, `T`, `M`, `D`, `R`, `E`) adapted from Leland L.
//!   Beck's *System Software* (3rd ed.) for 16-bit little-endian x86 addressing.
//! - **Intel OMF-86 (optional):** Standard 16-bit MS-DOS `.OBJ` format for two-way
//!   interoperability with Open Watcom `wlink` and `wasm`.
//!
//! # Verification
//!
//! Unit tests verify encode/decode round-trips for each codec. Snapshot tests with `insta` lock
//! Beck record formatting.
