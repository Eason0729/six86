//! SiX86 operations and instructions before encoding.

use crate::operand::Operand;

/// SiX86 operation, independent of its mnemonic spelling (see [`Operation::from_mnemonic`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
}

/// Operands are in 8086 order, destination first; the operation fixes memory and immediate widths.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Instruction {
    pub operation: Operation,
    pub operands: Vec<Operand>,
}

impl Instruction {
    #[must_use]
    pub fn new(operation: Operation, operands: impl Into<Vec<Operand>>) -> Self {
        Self {
            operation,
            operands: operands.into(),
        }
    }
}
