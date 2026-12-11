//! General-purpose 8-bit and 16-bit registers.

use std::fmt;

/// Operand size in bits: 8 or 16.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Width {
    Byte,
    Word,
}

impl fmt::Display for Width {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Byte => "byte",
            Self::Word => "word",
        })
    }
}

/// 8-bit register; the discriminant is the 3-bit 8086 register field value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reg8 {
    Al = 0b000,
    Cl = 0b001,
    Dl = 0b010,
    Bl = 0b011,
    Ah = 0b100,
    Ch = 0b101,
    Dh = 0b110,
    Bh = 0b111,
}

impl Reg8 {
    #[must_use]
    pub const fn encoding(self) -> u8 {
        self as u8
    }
}

impl fmt::Display for Reg8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const NAMES: [&str; 8] = ["AL", "CL", "DL", "BL", "AH", "CH", "DH", "BH"];
        f.write_str(NAMES[usize::from(self.encoding())])
    }
}

/// 16-bit register; the discriminant is the 3-bit 8086 register field value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reg16 {
    Ax = 0b000,
    Cx = 0b001,
    Dx = 0b010,
    Bx = 0b011,
    Sp = 0b100,
    Bp = 0b101,
    Si = 0b110,
    Di = 0b111,
}

impl Reg16 {
    #[must_use]
    pub const fn encoding(self) -> u8 {
        self as u8
    }
}

impl fmt::Display for Reg16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const NAMES: [&str; 8] = ["AX", "CX", "DX", "BX", "SP", "BP", "SI", "DI"];
        f.write_str(NAMES[usize::from(self.encoding())])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Register {
    Byte(Reg8),
    Word(Reg16),
}

impl Register {
    #[must_use]
    pub const fn width(self) -> Width {
        match self {
            Self::Byte(_) => Width::Byte,
            Self::Word(_) => Width::Word,
        }
    }

    #[must_use]
    pub const fn encoding(self) -> u8 {
        match self {
            Self::Byte(reg) => reg.encoding(),
            Self::Word(reg) => reg.encoding(),
        }
    }

    /// Returns true for `AL` and `AX`, which have short `MOV` forms for direct addresses.
    #[must_use]
    pub const fn is_accumulator(self) -> bool {
        matches!(self, Self::Byte(Reg8::Al) | Self::Word(Reg16::Ax))
    }
}

impl From<Reg8> for Register {
    fn from(reg: Reg8) -> Self {
        Self::Byte(reg)
    }
}

impl From<Reg16> for Register {
    fn from(reg: Reg16) -> Self {
        Self::Word(reg)
    }
}
