//! SiX86 instruction set architecture (ISA) definitions and 16-bit Intel 8086 encoder.
//!
//! This crate owns the SiX86 register file, mnemonic catalog, addressing modes, and binary
//! encoding rules:
//!
//! - 8-bit registers: `AH`, `AL`, `BH`, `BL`, `CH`, `CL`, `DH`, `DL`.
//! - 16-bit registers: `AX`, `BX`, `CX`, `DX`, `SI`, `DI`, `BP`, `SP`.
//! - Addressing modes: direct, immediate, register, and register indirect (`[BX]`, `[SI]`, `[DI]`).
//! - Variable-length 1-byte to 4-byte little-endian instructions using standard 8086 opcode,
//!   ModR/M, displacement, and immediate fields. SiX86 omits instruction prefixes and SIB bytes.
//!
//! # Contracts
//!
//! - [`Operation`] names each instruction semantically. The private `mnemonic` module holds the
//!   only mapping from SiX86 mnemonic spellings to operations, because the course opcode table
//!   is TBA.
//! - [`Instruction`] lists operands in 8086 order: destination first, then source. The
//!   operation, not the operand, fixes the width of memory and immediate operands.
//! - [`Instruction::encoded_len`] and [`Instruction::encode`] share one field layout, so Pass 1
//!   lengths always match Pass 2 output.
//! - [`EncodedInstruction::fixup`] reports the offset of the 16-bit direct address or immediate
//!   field, which the assembler relocates when the operand refers to a relocatable symbol.
//!
//! # Verification
//!
//! Unit tests decode every emitted byte sequence in-process with `iced-x86` to verify opcode,
//! ModR/M, displacement, and immediate fields. Differential tests cross-check edge cases against
//! `nasm` and `ndisasm -b 16`.

mod encode;
mod error;
mod instruction;
mod mnemonic;
mod operand;
mod register;

pub use encode::{EncodedInstruction, Fixup};
pub use error::EncodeError;
pub use instruction::{Instruction, Operation};
pub use operand::{IndirectReg, Memory, Operand};
pub use register::{Reg8, Reg16, Register, Width};
