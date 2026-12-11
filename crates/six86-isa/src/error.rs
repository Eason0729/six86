//! Errors for invalid operand combinations.

use std::fmt;

use crate::register::Reg16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    /// Register indirect addressing accepts only `BX`, `SI`, and `DI`.
    UnsupportedIndirectRegister(Reg16),
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnsupportedIndirectRegister(reg) => write!(
                f,
                "register indirect addressing accepts BX, SI, or DI, found {reg}"
            ),
        }
    }
}

impl std::error::Error for EncodeError {}
