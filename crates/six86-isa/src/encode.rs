//! 16-bit Intel 8086 encoder: opcode, optional ModR/M byte, and one optional trailing field.

use crate::error::EncodeError;
use crate::instruction::{Instruction, Operation};
use crate::operand::Operand;

const MAX_LEN: usize = 4;

/// Machine code of one instruction, 1 to 4 bytes long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodedInstruction {
    bytes: [u8; MAX_LEN],
    len: usize,
}

impl EncodedInstruction {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl Instruction {
    /// Encodes the instruction as 16-bit 8086 machine code.
    ///
    /// # Errors
    ///
    /// Returns an [`EncodeError`] when the operand count, an addressing mode, or an immediate
    /// value is invalid for the operation.
    pub fn encode(&self) -> Result<EncodedInstruction, EncodeError> {
        layout(self).map(|layout| layout.emit())
    }

    /// Byte length of [`Instruction::encode`]'s output.
    ///
    /// The length depends only on the operation and the operand kinds, registers, and widths, not
    /// on direct address or immediate values. Pass 1 can therefore use placeholder values for
    /// unresolved symbols.
    ///
    /// # Errors
    ///
    /// Returns the same [`EncodeError`] as [`Instruction::encode`].
    pub fn encoded_len(&self) -> Result<usize, EncodeError> {
        layout(self).map(|layout| layout.len())
    }
}

enum Tail {
    None,
    Byte(u8),
}

/// Field layout shared by [`Instruction::encode`] and [`Instruction::encoded_len`].
struct Layout {
    opcode: u8,
    modrm: Option<u8>,
    tail: Tail,
}

impl Layout {
    fn len(&self) -> usize {
        let tail_len = match self.tail {
            Tail::None => 0,
            Tail::Byte(_) => 1,
        };
        1 + usize::from(self.modrm.is_some()) + tail_len
    }

    fn emit(&self) -> EncodedInstruction {
        let mut bytes = [0; MAX_LEN];
        bytes[0] = self.opcode;
        let mut len = 1;
        if let Some(modrm) = self.modrm {
            bytes[len] = modrm;
            len += 1;
        }
        match self.tail {
            Tail::None => {}
            Tail::Byte(value) => {
                bytes[len] = value;
                len += 1;
            }
        }
        EncodedInstruction { bytes, len }
    }
}

fn layout(instruction: &Instruction) -> Result<Layout, EncodeError> {
    let operation = instruction.operation;
    let operands = instruction.operands.as_slice();
    match operation {
        Operation::Return => {
            let [] = operands_of(operation, operands)?;
            Ok(Layout {
                opcode: 0xC3,
                modrm: None,
                tail: Tail::None,
            })
        }
        Operation::Interrupt => {
            let [vector] = operands_of(operation, operands)?;
            let Operand::Immediate(value) = vector else {
                return Err(EncodeError::UnsupportedAddressing {
                    operation,
                    index: 0,
                });
            };
            let vector = u8::try_from(value).map_err(|_| EncodeError::ImmediateOutOfRange {
                value,
                min: 0,
                max: u8::MAX.into(),
            })?;
            Ok(Layout {
                opcode: 0xCD,
                modrm: None,
                tail: Tail::Byte(vector),
            })
        }
    }
}

fn operands_of<const N: usize>(
    operation: Operation,
    operands: &[Operand],
) -> Result<[Operand; N], EncodeError> {
    operands.try_into().map_err(|_| EncodeError::OperandCount {
        operation,
        expected: N,
        found: operands.len(),
    })
}

#[cfg(test)]
mod tests;
