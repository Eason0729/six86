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
    /// [`Instruction::width`](crate::Instruction::width) differs from the width that the operation
    /// or a register operand fixes.
    ExplicitWidthMismatch {
        operation: Operation,
        expected: Width,
        found: Width,
    },
    /// No register operand, the operation, or [`Instruction::width`](crate::Instruction::width)
    /// gives the operand width.
    UnknownWidth {
        operation: Operation,
    },
    UnsupportedAddressing {
        operation: Operation,
        index: usize,
    },
    ImmediateOutOfRange {
        value: i32,
        min: i32,
        max: i32,
    },
    UnsupportedIndirectRegister(Reg16),
    /// The shift or rotate count is neither the constant 1 nor `CL`.
    ShiftCount {
        operation: Operation,
    },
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
            Self::ExplicitWidthMismatch {
                operation,
                expected,
                found,
            } => write!(
                f,
                "{} operands are {expected}, but the instruction width is {found}",
                operation.mnemonic()
            ),
            Self::UnknownWidth { operation } => write!(
                f,
                "{} needs a register operand or an explicit operand width",
                operation.mnemonic()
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
            Self::ShiftCount { operation } => {
                write!(f, "{} count must be 1 or CL", operation.mnemonic())
            }
        }
    }
}

impl std::error::Error for EncodeError {}
