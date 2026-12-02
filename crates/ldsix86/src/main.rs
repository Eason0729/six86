//! SiX86 linking loader command-line interface.
//!
//! # Responsibilities
//!
//! - Loads one or more `six86-obj` modules and optional function libraries, resolves `EXTDEF` and
//!   `EXTREF` symbols, and applies 16-bit little-endian relocations.
//! - Emits a single-segment MS-DOS 8086 executable bounded to the 65,263-byte user area
//!   (`0x0110..=0xFFFF`).
//! - **`.COM` output (default):** Emits a flat binary loaded at `0x0100`, placing the SiX86
//!   startup trampoline in the reserved `0x0100..=0x010F` region before user code at `0x0110`.
//!   Under MS-DOS and Windows XP NTVDM, `RET` in the main program returns to `0x0000` (`INT 20h`
//!   in the PSP).
//! - **MZ `.EXE` output (optional):** Prepends a 32-byte MZ header and a startup stub in
//!   `0x0100..=0x010F` that calls the user entry point and exits via `INT 21h` (`AH = 4Ch`).
//!
//! # Verification
//!
//! End-to-end integration tests assemble fixture programs with `asix86`, link them with `ldsix86`,
//! run the resulting binary under `emu2` with piped stdin, and assert stdout and exit status.

fn main() {
    unimplemented!("ldsix86 CLI not yet implemented");
}
