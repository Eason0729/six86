//! SiX86 operations and instructions before encoding.

use crate::operand::Operand;
use crate::register::Width;

/// SiX86 operation, independent of its mnemonic spelling (see [`Operation::from_mnemonic`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub enum Operation {
    /// 8086 `MOV` of a byte into a register.
    LoadByte,
    /// 8086 `MOV` of a word into a register.
    LoadWord,
    /// 8086 `MOV` of a byte register into memory.
    StoreByte,
    /// 8086 `MOV` of a word register into memory.
    StoreWord,
    /// 8086 near `RET`.
    Return,
    /// 8086 `INT imm8`.
    Interrupt,
    /// 8086 `PUSH` of a word register or a word in memory.
    Push,
    /// 8086 `POP` into a word register or a word in memory.
    Pop,
    /// 8086 `ADD`.
    Add,
    /// 8086 `SUB`.
    Subtract,
    /// 8086 `AND`.
    And,
    /// 8086 `OR`.
    Or,
    /// 8086 `XOR`.
    Xor,
    /// 8086 `NOT`.
    Not,
    /// 8086 unsigned `MUL` into `AX` or `DX:AX`.
    Multiply,
    /// 8086 unsigned `DIV` of `AX` or `DX:AX`.
    Divide,
    /// 8086 `INC`.
    Increment,
    /// 8086 `DEC`.
    Decrement,
    /// 8086 `SHL`.
    ShiftLeft,
    /// 8086 `SHR`.
    ShiftRight,
    /// 8086 `SAL`, which has the same encoding as `SHL`.
    ShiftArithmeticLeft,
    /// 8086 `SAR`.
    ShiftArithmeticRight,
    /// 8086 `ROL`.
    RotateLeft,
    /// 8086 `ROR`.
    RotateRight,
    /// 8086 `RCL`.
    RotateCarryLeft,
    /// 8086 `RCR`.
    RotateCarryRight,
}

/// Operands are in 8086 order, destination first.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Instruction {
    pub operation: Operation,
    pub operands: Vec<Operand>,
    /// Width for operands without one, such as `[BX]` in `INC [BX]`; `RET` and `INT` ignore it.
    pub width: Option<Width>,
}

impl Instruction {
    #[must_use]
    pub fn new(operation: Operation, operands: impl Into<Vec<Operand>>) -> Self {
        Self {
            operation,
            operands: operands.into(),
            width: None,
        }
    }

    #[must_use]
    pub const fn with_width(mut self, width: Width) -> Self {
        self.width = Some(width);
        self
    }
}
