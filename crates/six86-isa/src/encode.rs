//! 16-bit Intel 8086 encoder: opcode, optional ModR/M byte, and one optional trailing field.

use crate::error::EncodeError;
use crate::instruction::{Instruction, Operation};
use crate::operand::{Immediate, Memory, Operand};
use crate::register::{Reg8, Register, Width};

const MAX_LEN: usize = 4;

/// 16-bit address or immediate field; the assembler relocates it for relocatable symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fixup {
    /// Byte offset from the first byte of the instruction.
    pub offset: usize,
}

/// Machine code of one instruction, 1 to 4 bytes long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodedInstruction {
    bytes: [u8; MAX_LEN],
    len: usize,
    fixup: Option<Fixup>,
}

impl EncodedInstruction {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }

    #[must_use]
    pub const fn fixup(&self) -> Option<Fixup> {
        self.fixup
    }
}

impl Instruction {
    /// Uses the `nasm` forms: `A0`..`A3` for `AL`/`AX` direct moves, `88`/`89` for register moves.
    ///
    /// # Errors
    ///
    /// Returns an [`EncodeError`] when the operand count, a register width, an addressing mode,
    /// or an immediate value is invalid for the operation.
    pub fn encode(&self) -> Result<EncodedInstruction, EncodeError> {
        layout(self).map(|layout| layout.emit())
    }

    /// The length is independent of direct addresses and [`Immediate::Symbolic`] values, so Pass 1
    /// can pass placeholder `0`s for them.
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
    Word(u16),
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
            Tail::Word(_) => 2,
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
        let mut fixup = None;
        match self.tail {
            Tail::None => {}
            Tail::Byte(value) => {
                bytes[len] = value;
                len += 1;
            }
            Tail::Word(value) => {
                fixup = Some(Fixup { offset: len });
                bytes[len..len + 2].copy_from_slice(&value.to_le_bytes());
                len += 2;
            }
        }
        EncodedInstruction { bytes, len, fixup }
    }
}

fn layout(instruction: &Instruction) -> Result<Layout, EncodeError> {
    let operation = instruction.operation;
    let operands = instruction.operands.as_slice();
    match operation {
        Operation::LoadByte => load(
            operation,
            fixed_width(instruction, Width::Byte)?,
            operands_of(operation, operands)?,
        ),
        Operation::LoadWord => load(
            operation,
            fixed_width(instruction, Width::Word)?,
            operands_of(operation, operands)?,
        ),
        Operation::StoreByte => store(
            operation,
            fixed_width(instruction, Width::Byte)?,
            operands_of(operation, operands)?,
        ),
        Operation::StoreWord => store(
            operation,
            fixed_width(instruction, Width::Word)?,
            operands_of(operation, operands)?,
        ),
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
            let Operand::Immediate(vector) = vector else {
                return Err(EncodeError::UnsupportedAddressing {
                    operation,
                    index: 0,
                });
            };
            let value = vector.value();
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
        Operation::Push => {
            fixed_width(instruction, Width::Word)?;
            stack(
                operation,
                0x50,
                (0xFF, 6),
                operands_of(operation, operands)?,
            )
        }
        Operation::Pop => {
            fixed_width(instruction, Width::Word)?;
            stack(
                operation,
                0x58,
                (0x8F, 0),
                operands_of(operation, operands)?,
            )
        }
        Operation::Add => arithmetic(instruction, 0, operands_of(operation, operands)?),
        Operation::Or => arithmetic(instruction, 1, operands_of(operation, operands)?),
        Operation::And => arithmetic(instruction, 4, operands_of(operation, operands)?),
        Operation::Subtract => arithmetic(instruction, 5, operands_of(operation, operands)?),
        Operation::Xor => arithmetic(instruction, 6, operands_of(operation, operands)?),
        Operation::Not => single(instruction, 0xF6, 2, operands_of(operation, operands)?),
        Operation::Multiply => single(instruction, 0xF6, 4, operands_of(operation, operands)?),
        Operation::Divide => single(instruction, 0xF6, 6, operands_of(operation, operands)?),
        Operation::Increment => single(instruction, 0xFE, 0, operands_of(operation, operands)?),
        Operation::Decrement => single(instruction, 0xFE, 1, operands_of(operation, operands)?),
        Operation::RotateLeft => shift(instruction, 0, operands_of(operation, operands)?),
        Operation::RotateRight => shift(instruction, 1, operands_of(operation, operands)?),
        Operation::RotateCarryLeft => shift(instruction, 2, operands_of(operation, operands)?),
        Operation::RotateCarryRight => shift(instruction, 3, operands_of(operation, operands)?),
        // `SAL` and `SHL` share `/4`; `/6` is undocumented.
        Operation::ShiftLeft | Operation::ShiftArithmeticLeft => {
            shift(instruction, 4, operands_of(operation, operands)?)
        }
        Operation::ShiftRight => shift(instruction, 5, operands_of(operation, operands)?),
        Operation::ShiftArithmeticRight => shift(instruction, 7, operands_of(operation, operands)?),
    }
}

/// Returns `width`, from the operation or a register, if [`Instruction::width`] agrees with it.
fn fixed_width(instruction: &Instruction, width: Width) -> Result<Width, EncodeError> {
    match instruction.width {
        Some(found) if found != width => Err(EncodeError::ExplicitWidthMismatch {
            operation: instruction.operation,
            expected: width,
            found,
        }),
        _ => Ok(width),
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

fn load(
    operation: Operation,
    width: Width,
    [dst, src]: [Operand; 2],
) -> Result<Layout, EncodeError> {
    let dst = register(operation, 0, dst, width)?;
    let w = w_bit(width);
    match src {
        Operand::Register(_) => {
            let src = register(operation, 1, src, width)?;
            Ok(Layout {
                opcode: 0x88 | w,
                modrm: Some(modrm(0b11, src.encoding(), dst.encoding())),
                tail: Tail::None,
            })
        }
        Operand::Immediate(value) => Ok(Layout {
            opcode: 0xB0 | (w << 3) | dst.encoding(),
            modrm: None,
            tail: immediate(value.value(), width)?,
        }),
        Operand::Memory(Memory::Direct(address)) if dst.is_accumulator() => Ok(Layout {
            opcode: 0xA0 | w,
            modrm: None,
            tail: Tail::Word(address),
        }),
        Operand::Memory(memory) => {
            let (modrm, tail) = memory_modrm(dst.encoding(), memory);
            Ok(Layout {
                opcode: 0x8A | w,
                modrm: Some(modrm),
                tail,
            })
        }
    }
}

fn store(
    operation: Operation,
    width: Width,
    [dst, src]: [Operand; 2],
) -> Result<Layout, EncodeError> {
    let Operand::Memory(memory) = dst else {
        return Err(EncodeError::UnsupportedAddressing {
            operation,
            index: 0,
        });
    };
    let src = register(operation, 1, src, width)?;
    let w = w_bit(width);
    match memory {
        Memory::Direct(address) if src.is_accumulator() => Ok(Layout {
            opcode: 0xA2 | w,
            modrm: None,
            tail: Tail::Word(address),
        }),
        _ => {
            let (modrm, tail) = memory_modrm(src.encoding(), memory);
            Ok(Layout {
                opcode: 0x88 | w,
                modrm: Some(modrm),
                tail,
            })
        }
    }
}

/// Encodes a word register as `register_base + reg` and a word in memory as `opcode /digit`.
fn stack(
    operation: Operation,
    register_base: u8,
    (opcode, digit): (u8, u8),
    [operand]: [Operand; 1],
) -> Result<Layout, EncodeError> {
    match operand {
        Operand::Register(_) => {
            let reg = register(operation, 0, operand, Width::Word)?;
            Ok(Layout {
                opcode: register_base | reg.encoding(),
                modrm: None,
                tail: Tail::None,
            })
        }
        Operand::Memory(memory) => {
            let (modrm, tail) = memory_modrm(digit, memory);
            Ok(Layout {
                opcode,
                modrm: Some(modrm),
                tail,
            })
        }
        // `PUSH imm` first appears in the 80186.
        Operand::Immediate(_) => Err(EncodeError::UnsupportedAddressing {
            operation,
            index: 0,
        }),
    }
}

/// Width from the register operands in `operands`, or else from [`Instruction::width`].
fn operand_width(instruction: &Instruction, operands: &[Operand]) -> Result<Width, EncodeError> {
    let operation = instruction.operation;
    let mut width = None;
    for (index, operand) in operands.iter().enumerate() {
        let Operand::Register(reg) = *operand else {
            continue;
        };
        match width {
            None => width = Some(reg.width()),
            Some(expected) if expected != reg.width() => {
                return Err(EncodeError::WidthMismatch {
                    operation,
                    index,
                    expected,
                    found: reg.width(),
                });
            }
            Some(_) => {}
        }
    }
    match width {
        Some(width) => fixed_width(instruction, width),
        None => instruction
            .width
            .ok_or(EncodeError::UnknownWidth { operation }),
    }
}

/// Encodes a two-operand ALU operation; `digit` is its `/digit` in the `80`..`83` immediate group.
fn arithmetic(
    instruction: &Instruction,
    digit: u8,
    [dst, src]: [Operand; 2],
) -> Result<Layout, EncodeError> {
    let operation = instruction.operation;
    let width = || operand_width(instruction, &[dst, src]);
    // The register and accumulator forms carry the same `digit` in opcode bits 3 to 5.
    let base = digit << 3;
    match (dst, src) {
        (Operand::Immediate(_), _) => Err(EncodeError::UnsupportedAddressing {
            operation,
            index: 0,
        }),
        (_, Operand::Register(reg)) => {
            let w = w_bit(width()?);
            let (modrm, tail) = rm_modrm(operation, 0, reg.encoding(), dst)?;
            Ok(Layout {
                opcode: base | w,
                modrm: Some(modrm),
                tail,
            })
        }
        (Operand::Register(reg), Operand::Memory(memory)) => {
            let w = w_bit(width()?);
            let (modrm, tail) = memory_modrm(reg.encoding(), memory);
            Ok(Layout {
                opcode: base | 0b10 | w,
                modrm: Some(modrm),
                tail,
            })
        }
        (Operand::Register(reg), Operand::Immediate(value)) => arithmetic_immediate(
            digit,
            width()?,
            modrm(0b11, digit, reg.encoding()),
            reg.is_accumulator(),
            value,
        ),
        (Operand::Memory(Memory::Indirect(base)), Operand::Immediate(value)) => {
            arithmetic_immediate(digit, width()?, modrm(0b00, digit, base.rm()), false, value)
        }
        // 8086 has no memory-to-memory form; a direct address with an immediate needs 5 or 6 bytes.
        (Operand::Memory(_), Operand::Memory(_) | Operand::Immediate(_)) => {
            Err(EncodeError::UnsupportedAddressing {
                operation,
                index: 1,
            })
        }
    }
}

/// Picks the shortest of `04`/`05`, `80 /digit ib`, `81 /digit iw`, and `83 /digit ib`.
fn arithmetic_immediate(
    digit: u8,
    width: Width,
    modrm: u8,
    accumulator: bool,
    value: Immediate,
) -> Result<Layout, EncodeError> {
    let w = w_bit(width);
    let tail = immediate(value.value(), width)?;
    // `83 /digit ib` sign-extends its byte to a word; `nasm` prefers it to `05 iw` for `AX` too.
    if let (Immediate::Constant(_), Tail::Word(word)) = (value, &tail)
        && let Ok(byte) = i8::try_from(word.cast_signed())
    {
        return Ok(Layout {
            opcode: 0x83,
            modrm: Some(modrm),
            tail: Tail::Byte(byte.cast_unsigned()),
        });
    }
    if accumulator {
        return Ok(Layout {
            opcode: (digit << 3) | 0b100 | w,
            modrm: None,
            tail,
        });
    }
    Ok(Layout {
        opcode: 0x80 | w,
        modrm: Some(modrm),
        tail,
    })
}

/// Encodes `opcode /digit` with the `w` bit set for words; `INC` and `DEC` of a word register use
/// the 1-byte `40 + reg` and `48 + reg` forms.
fn single(
    instruction: &Instruction,
    opcode: u8,
    digit: u8,
    [operand]: [Operand; 1],
) -> Result<Layout, EncodeError> {
    let (modrm, tail) = rm_modrm(instruction.operation, 0, digit, operand)?;
    let width = operand_width(instruction, &[operand])?;
    if let (0xFE, Operand::Register(Register::Word(reg))) = (opcode, operand) {
        return Ok(Layout {
            opcode: 0x40 | (digit << 3) | reg.encoding(),
            modrm: None,
            tail: Tail::None,
        });
    }
    Ok(Layout {
        opcode: opcode | w_bit(width),
        modrm: Some(modrm),
        tail,
    })
}

/// Encodes `D0`/`D1 /digit` for a count of 1 and `D2`/`D3 /digit` for a count in `CL`.
fn shift(
    instruction: &Instruction,
    digit: u8,
    [target, count]: [Operand; 2],
) -> Result<Layout, EncodeError> {
    let operation = instruction.operation;
    let (modrm, tail) = rm_modrm(operation, 0, digit, target)?;
    let w = w_bit(operand_width(instruction, &[target])?);
    let opcode = match count {
        Operand::Immediate(Immediate::Constant(1)) => 0xD0,
        Operand::Register(Register::Byte(Reg8::Cl)) => 0xD2,
        // Other counts need the 80186 `C0`/`C1 /digit ib` forms.
        _ => return Err(EncodeError::ShiftCount { operation }),
    };
    Ok(Layout {
        opcode: opcode | w,
        modrm: Some(modrm),
        tail,
    })
}

/// ModR/M byte and trailing field for a register or memory operand in the `r/m` field.
fn rm_modrm(
    operation: Operation,
    index: usize,
    reg: u8,
    operand: Operand,
) -> Result<(u8, Tail), EncodeError> {
    match operand {
        Operand::Register(rm) => Ok((modrm(0b11, reg, rm.encoding()), Tail::None)),
        Operand::Memory(memory) => Ok(memory_modrm(reg, memory)),
        Operand::Immediate(_) => Err(EncodeError::UnsupportedAddressing { operation, index }),
    }
}

fn register(
    operation: Operation,
    index: usize,
    operand: Operand,
    width: Width,
) -> Result<Register, EncodeError> {
    match operand {
        Operand::Register(reg) if reg.width() == width => Ok(reg),
        Operand::Register(reg) => Err(EncodeError::WidthMismatch {
            operation,
            index,
            expected: width,
            found: reg.width(),
        }),
        Operand::Immediate(_) | Operand::Memory(_) => {
            Err(EncodeError::UnsupportedAddressing { operation, index })
        }
    }
}

/// Accepts both the signed and the unsigned range of `width`.
fn immediate(value: i32, width: Width) -> Result<Tail, EncodeError> {
    let tail = match width {
        Width::Byte => u8::try_from(value)
            .ok()
            .or_else(|| i8::try_from(value).ok().map(i8::cast_unsigned))
            .map(Tail::Byte),
        Width::Word => u16::try_from(value)
            .ok()
            .or_else(|| i16::try_from(value).ok().map(i16::cast_unsigned))
            .map(Tail::Word),
    };
    tail.ok_or(match width {
        Width::Byte => EncodeError::ImmediateOutOfRange {
            value,
            min: i8::MIN.into(),
            max: u8::MAX.into(),
        },
        Width::Word => EncodeError::ImmediateOutOfRange {
            value,
            min: i16::MIN.into(),
            max: u16::MAX.into(),
        },
    })
}

const fn w_bit(width: Width) -> u8 {
    match width {
        Width::Byte => 0,
        Width::Word => 1,
    }
}

const fn modrm(mode: u8, reg: u8, rm: u8) -> u8 {
    (mode << 6) | (reg << 3) | rm
}

fn memory_modrm(reg: u8, memory: Memory) -> (u8, Tail) {
    match memory {
        // MOD = 00 with R/M = 110 selects a 16-bit direct address instead of `[BP]`.
        Memory::Direct(address) => (modrm(0b00, reg, 0b110), Tail::Word(address)),
        Memory::Indirect(base) => (modrm(0b00, reg, base.rm()), Tail::None),
    }
}

#[cfg(test)]
mod tests;
