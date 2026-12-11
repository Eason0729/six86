//! Errors for invalid operand combinations.

use std::fmt;

use crate::instruction::Operation;
use crate::register::{Reg16, Width};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    OperandCount {
        operation: Operation,
        expected: usize,
        found: usize,
    },
    /// The operand at `index` is a register of the wrong width.
    WidthMismatch {
        operation: Operation,
        index: usize,
        expected: Width,
        found: Width,
    },
    /// The operation does not accept the addressing mode of the operand at `index`.
    UnsupportedAddressing {
        operation: Operation,
        index: usize,
    },
    ImmediateOutOfRange {
        value: i32,
        min: i32,
        max: i32,
    },
    /// Register indirect addressing accepts only `BX`, `SI`, and `DI`.
    UnsupportedIndirectRegister(Reg16),
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OperandCount {
                operation,
                expected,
                found,
            } => write!(
                f,
                "{} takes {expected} operand(s), found {found}",
                operation.mnemonic()
            ),
            Self::WidthMismatch {
                operation,
                index,
                expected,
                found,
            } => write!(
                f,
                "{} operand {} must be a {expected} register, found a {found} register",
                operation.mnemonic(),
                index + 1
            ),
            Self::UnsupportedAddressing { operation, index } => write!(
                f,
                "{} operand {} uses an unsupported addressing mode",
                operation.mnemonic(),
                index + 1
            ),
            Self::ImmediateOutOfRange { value, min, max } => {
                write!(f, "immediate {value} is outside {min}..={max}")
            }
            Self::UnsupportedIndirectRegister(reg) => write!(
                f,
                "register indirect addressing accepts BX, SI, or DI, found {reg}"
            ),
        }
    }
}

impl std::error::Error for EncodeError {}
