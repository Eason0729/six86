//! Instruction operands for the four SiX86 addressing modes.

use crate::error::EncodeError;
use crate::register::{Reg8, Reg16, Register};

/// Base register of a register indirect operand (`[BX]`, `[SI]`, or `[DI]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IndirectReg {
    Bx,
    Si,
    Di,
}

impl IndirectReg {
    /// 3-bit ModR/M `r/m` field value for `MOD = 00`.
    #[must_use]
    pub const fn rm(self) -> u8 {
        match self {
            Self::Si => 0b100,
            Self::Di => 0b101,
            Self::Bx => 0b111,
        }
    }
}

impl TryFrom<Reg16> for IndirectReg {
    type Error = EncodeError;

    /// Fails with [`EncodeError::UnsupportedIndirectRegister`] for registers other than
    /// `BX`, `SI`, and `DI`.
    fn try_from(reg: Reg16) -> Result<Self, Self::Error> {
        match reg {
            Reg16::Bx => Ok(Self::Bx),
            Reg16::Si => Ok(Self::Si),
            Reg16::Di => Ok(Self::Di),
            _ => Err(EncodeError::UnsupportedIndirectRegister(reg)),
        }
    }
}

/// Memory operand; the instruction's operation determines the access width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Memory {
    /// 16-bit offset in the single SiX86 segment.
    Direct(u16),
    Indirect(IndirectReg),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operand {
    Register(Register),
    /// Signed or unsigned value; the encoder checks it against the operation's operand width.
    Immediate(i32),
    Memory(Memory),
}

impl From<Register> for Operand {
    fn from(reg: Register) -> Self {
        Self::Register(reg)
    }
}

impl From<Reg8> for Operand {
    fn from(reg: Reg8) -> Self {
        Self::Register(reg.into())
    }
}

impl From<Reg16> for Operand {
    fn from(reg: Reg16) -> Self {
        Self::Register(reg.into())
    }
}

impl From<Memory> for Operand {
    fn from(mem: Memory) -> Self {
        Self::Memory(mem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REG16: [Reg16; 8] = [
        Reg16::Ax,
        Reg16::Cx,
        Reg16::Dx,
        Reg16::Bx,
        Reg16::Sp,
        Reg16::Bp,
        Reg16::Si,
        Reg16::Di,
    ];

    #[test]
    fn indirect_register_accepts_only_bx_si_di() {
        for reg in REG16 {
            let expected = match reg {
                Reg16::Bx => Ok(IndirectReg::Bx),
                Reg16::Si => Ok(IndirectReg::Si),
                Reg16::Di => Ok(IndirectReg::Di),
                _ => Err(EncodeError::UnsupportedIndirectRegister(reg)),
            };
            assert_eq!(IndirectReg::try_from(reg), expected);
        }
    }
}
