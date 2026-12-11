use iced_x86::{Code, ConstantOffsets, Decoder, DecoderOptions, OpKind, Register as Iced};

use crate::{
    EncodeError, EncodedInstruction, Immediate, IndirectReg, Instruction, Memory, Operand,
    Operation, Reg8, Reg16, Register, Width,
};

const REG8: [Reg8; 8] = [
    Reg8::Al,
    Reg8::Cl,
    Reg8::Dl,
    Reg8::Bl,
    Reg8::Ah,
    Reg8::Ch,
    Reg8::Dh,
    Reg8::Bh,
];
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
const INDIRECT: [IndirectReg; 3] = [IndirectReg::Bx, IndirectReg::Si, IndirectReg::Di];
const ADDRESS: u16 = 0x1234;
const MEMORY: [Memory; 4] = [
    Memory::Direct(ADDRESS),
    Memory::Indirect(IndirectReg::Bx),
    Memory::Indirect(IndirectReg::Si),
    Memory::Indirect(IndirectReg::Di),
];

fn registers(width: Width) -> Vec<Register> {
    match width {
        Width::Byte => REG8.map(Register::Byte).to_vec(),
        Width::Word => REG16.map(Register::Word).to_vec(),
    }
}

fn iced_register(reg: Register) -> Iced {
    match reg {
        Register::Byte(reg) => match reg {
            Reg8::Al => Iced::AL,
            Reg8::Cl => Iced::CL,
            Reg8::Dl => Iced::DL,
            Reg8::Bl => Iced::BL,
            Reg8::Ah => Iced::AH,
            Reg8::Ch => Iced::CH,
            Reg8::Dh => Iced::DH,
            Reg8::Bh => Iced::BH,
        },
        Register::Word(reg) => match reg {
            Reg16::Ax => Iced::AX,
            Reg16::Cx => Iced::CX,
            Reg16::Dx => Iced::DX,
            Reg16::Bx => Iced::BX,
            Reg16::Sp => Iced::SP,
            Reg16::Bp => Iced::BP,
            Reg16::Si => Iced::SI,
            Reg16::Di => Iced::DI,
        },
    }
}

fn iced_base(base: IndirectReg) -> Iced {
    match base {
        IndirectReg::Bx => Iced::BX,
        IndirectReg::Si => Iced::SI,
        IndirectReg::Di => Iced::DI,
    }
}

const fn load_op(width: Width) -> Operation {
    match width {
        Width::Byte => Operation::LoadByte,
        Width::Word => Operation::LoadWord,
    }
}

const fn store_op(width: Width) -> Operation {
    match width {
        Width::Byte => Operation::StoreByte,
        Width::Word => Operation::StoreWord,
    }
}

const fn bits(width: Width) -> &'static str {
    match width {
        Width::Byte => "8",
        Width::Word => "16",
    }
}

struct Decoded {
    encoded: EncodedInstruction,
    instruction: iced_x86::Instruction,
    offsets: ConstantOffsets,
}

fn decode(operation: Operation, operands: &[Operand]) -> Decoded {
    decode_instruction(&Instruction::new(operation, operands))
}

/// Encodes, checks `encoded_len`, and decodes the bytes as one complete 16-bit instruction.
fn decode_instruction(instruction: &Instruction) -> Decoded {
    let encoded = instruction.encode().expect("valid instruction");
    let bytes = encoded.bytes();
    assert!((1..=4).contains(&bytes.len()), "{bytes:02X?}");
    assert_eq!(instruction.encoded_len(), Ok(bytes.len()));

    let mut decoder = Decoder::with_ip(16, bytes, 0, DecoderOptions::NONE);
    let iced = decoder.decode();
    assert!(!iced.is_invalid(), "{bytes:02X?}");
    assert_eq!(iced.len(), bytes.len(), "{bytes:02X?}");
    let offsets = decoder.get_constant_offsets(&iced);
    Decoded {
        encoded,
        instruction: iced,
        offsets,
    }
}

impl Decoded {
    fn assert_no_fields(&self) {
        assert!(!self.offsets.has_displacement());
        assert!(!self.offsets.has_immediate());
        assert_eq!(self.encoded.fixup(), None);
    }

    fn assert_direct(&self, operand: u32) {
        let instruction = &self.instruction;
        assert_eq!(instruction.op_kind(operand), OpKind::Memory);
        assert_eq!(instruction.memory_base(), Iced::None);
        assert_eq!(instruction.memory_index(), Iced::None);
        assert_eq!(instruction.memory_displacement32(), u32::from(ADDRESS));
        assert!(!self.offsets.has_immediate());
        assert_eq!(self.offsets.displacement_size(), 2);
        let fixup = self.encoded.fixup().expect("direct address fixup");
        assert_eq!(fixup.offset, self.offsets.displacement_offset());
        let field = &self.encoded.bytes()[fixup.offset..fixup.offset + 2];
        assert_eq!(field, ADDRESS.to_le_bytes());
    }

    /// Asserts the `iced-x86` [`Code`], whose `Debug` name is the mnemonic followed by `form`.
    fn assert_form(&self, operation: Operation, form: &str) {
        let mnemonic = match operation {
            Operation::Add => "Add",
            Operation::Subtract => "Sub",
            Operation::And => "And",
            Operation::Or => "Or",
            Operation::Xor => "Xor",
            Operation::Not => "Not",
            Operation::Multiply => "Mul",
            Operation::Divide => "Div",
            Operation::Increment => "Inc",
            Operation::Decrement => "Dec",
            // `iced-x86` decodes `SAL` (`/4`) as `SHL`; it reserves the `Sal` code for `/6`.
            Operation::ShiftLeft | Operation::ShiftArithmeticLeft => "Shl",
            Operation::ShiftRight => "Shr",
            Operation::ShiftArithmeticRight => "Sar",
            Operation::RotateLeft => "Rol",
            Operation::RotateRight => "Ror",
            Operation::RotateCarryLeft => "Rcl",
            Operation::RotateCarryRight => "Rcr",
            _ => unreachable!("{operation:?} has no form-named test"),
        };
        let code = format!("{:?}", self.instruction.code());
        assert_eq!(code, format!("{mnemonic}_{form}"));
    }

    fn assert_memory(&self, operand: u32, memory: Memory) {
        match memory {
            Memory::Direct(_) => self.assert_direct(operand),
            Memory::Indirect(base) => self.assert_indirect(operand, base),
        }
    }

    fn assert_indirect(&self, operand: u32, base: IndirectReg) {
        let instruction = &self.instruction;
        assert_eq!(instruction.op_kind(operand), OpKind::Memory);
        assert_eq!(instruction.memory_base(), iced_base(base));
        assert_eq!(instruction.memory_index(), Iced::None);
        self.assert_no_fields();
    }
}

#[test]
fn load_register_from_register() {
    for width in [Width::Byte, Width::Word] {
        for dst in registers(width) {
            for src in registers(width) {
                let decoded = decode(load_op(width), &[dst.into(), src.into()]);
                let expected = match width {
                    Width::Byte => Code::Mov_rm8_r8,
                    Width::Word => Code::Mov_rm16_r16,
                };
                assert_eq!(decoded.instruction.code(), expected);
                assert_eq!(decoded.instruction.op0_register(), iced_register(dst));
                assert_eq!(decoded.instruction.op1_register(), iced_register(src));
                decoded.assert_no_fields();
            }
        }
    }
}

#[test]
fn load_byte_register_from_immediate() {
    for dst in registers(Width::Byte) {
        for (value, byte) in [
            (0, 0x00),
            (0x7F, 0x7F),
            (255, 0xFF),
            (-1, 0xFF),
            (-128, 0x80),
        ] {
            let decoded = decode(
                Operation::LoadByte,
                &[dst.into(), Operand::Immediate(Immediate::Constant(value))],
            );
            assert_eq!(decoded.instruction.code(), Code::Mov_r8_imm8);
            assert_eq!(decoded.instruction.op0_register(), iced_register(dst));
            assert_eq!(decoded.instruction.immediate8(), byte);
            assert!(!decoded.offsets.has_displacement());
            assert_eq!(decoded.offsets.immediate_size(), 1);
            assert_eq!(decoded.encoded.fixup(), None);
        }
    }
}

#[test]
fn load_word_register_from_immediate() {
    for dst in registers(Width::Word) {
        for (immediate, word) in [
            (Immediate::Constant(0), 0x0000),
            (Immediate::Constant(0x1234), 0x1234),
            (Immediate::Constant(65535), 0xFFFF),
            (Immediate::Constant(-32768), 0x8000),
            (Immediate::Symbolic(5), 0x0005),
        ] {
            let decoded = decode(Operation::LoadWord, &[dst.into(), immediate.into()]);
            assert_eq!(decoded.instruction.code(), Code::Mov_r16_imm16);
            assert_eq!(decoded.instruction.op0_register(), iced_register(dst));
            assert_eq!(decoded.instruction.immediate16(), word);
            assert!(!decoded.offsets.has_displacement());
            assert_eq!(decoded.offsets.immediate_size(), 2);
            let fixup = decoded.encoded.fixup().expect("immediate fixup");
            assert_eq!(fixup.offset, decoded.offsets.immediate_offset());
        }
    }
}

#[test]
fn load_register_from_direct_address() {
    let memory = Operand::Memory(Memory::Direct(ADDRESS));
    for width in [Width::Byte, Width::Word] {
        for dst in registers(width) {
            let decoded = decode(load_op(width), &[dst.into(), memory]);
            let expected = match (width, dst.is_accumulator()) {
                (Width::Byte, true) => Code::Mov_AL_moffs8,
                (Width::Word, true) => Code::Mov_AX_moffs16,
                (Width::Byte, false) => Code::Mov_r8_rm8,
                (Width::Word, false) => Code::Mov_r16_rm16,
            };
            assert_eq!(decoded.instruction.code(), expected);
            assert_eq!(decoded.instruction.op0_register(), iced_register(dst));
            decoded.assert_direct(1);
        }
    }
}

#[test]
fn load_register_from_register_indirect() {
    for width in [Width::Byte, Width::Word] {
        for dst in registers(width) {
            for base in INDIRECT {
                let memory = Operand::Memory(Memory::Indirect(base));
                let decoded = decode(load_op(width), &[dst.into(), memory]);
                let expected = match width {
                    Width::Byte => Code::Mov_r8_rm8,
                    Width::Word => Code::Mov_r16_rm16,
                };
                assert_eq!(decoded.instruction.code(), expected);
                assert_eq!(decoded.instruction.op0_register(), iced_register(dst));
                decoded.assert_indirect(1, base);
            }
        }
    }
}

#[test]
fn store_register_to_direct_address() {
    let memory = Operand::Memory(Memory::Direct(ADDRESS));
    for width in [Width::Byte, Width::Word] {
        for src in registers(width) {
            let decoded = decode(store_op(width), &[memory, src.into()]);
            let expected = match (width, src.is_accumulator()) {
                (Width::Byte, true) => Code::Mov_moffs8_AL,
                (Width::Word, true) => Code::Mov_moffs16_AX,
                (Width::Byte, false) => Code::Mov_rm8_r8,
                (Width::Word, false) => Code::Mov_rm16_r16,
            };
            assert_eq!(decoded.instruction.code(), expected);
            assert_eq!(decoded.instruction.op1_register(), iced_register(src));
            decoded.assert_direct(0);
        }
    }
}

#[test]
fn store_register_to_register_indirect() {
    for width in [Width::Byte, Width::Word] {
        for src in registers(width) {
            for base in INDIRECT {
                let memory = Operand::Memory(Memory::Indirect(base));
                let decoded = decode(store_op(width), &[memory, src.into()]);
                let expected = match width {
                    Width::Byte => Code::Mov_rm8_r8,
                    Width::Word => Code::Mov_rm16_r16,
                };
                assert_eq!(decoded.instruction.code(), expected);
                assert_eq!(decoded.instruction.op1_register(), iced_register(src));
                decoded.assert_indirect(0, base);
            }
        }
    }
}

#[test]
fn return_encodes_near_ret() {
    let decoded = decode(Operation::Return, &[]);
    assert_eq!(decoded.instruction.code(), Code::Retnw);
    decoded.assert_no_fields();
}

#[test]
fn interrupt_encodes_vector() {
    for vector in [0, 0x21, 255] {
        let decoded = decode(
            Operation::Interrupt,
            &[Operand::Immediate(Immediate::Constant(vector))],
        );
        assert_eq!(decoded.instruction.code(), Code::Int_imm8);
        assert_eq!(i32::from(decoded.instruction.immediate8()), vector);
        assert_eq!(decoded.offsets.immediate_size(), 1);
        assert_eq!(decoded.encoded.fixup(), None);
    }
}

/// Reference encodings from `nasm -f bin` in 16-bit mode.
#[test]
fn matches_nasm_reference_bytes() {
    let ax = Operand::Register(Reg16::Ax.into());
    let cases: [(Operation, Vec<Operand>, &[u8]); 10] = [
        (
            Operation::LoadWord,
            vec![ax, Memory::Direct(ADDRESS).into()],
            &[0xA1, 0x34, 0x12],
        ),
        (
            Operation::LoadByte,
            vec![Reg8::Cl.into(), Memory::Direct(ADDRESS).into()],
            &[0x8A, 0x0E, 0x34, 0x12],
        ),
        (
            Operation::LoadWord,
            vec![
                Reg16::Si.into(),
                Operand::Immediate(Immediate::Constant(0x1234)),
            ],
            &[0xBE, 0x34, 0x12],
        ),
        (
            Operation::LoadByte,
            vec![Reg8::Ah.into(), Operand::Immediate(Immediate::Constant(-1))],
            &[0xB4, 0xFF],
        ),
        (
            Operation::LoadWord,
            vec![Reg16::Cx.into(), Memory::Indirect(IndirectReg::Si).into()],
            &[0x8B, 0x0C],
        ),
        (
            Operation::LoadWord,
            vec![ax, Reg16::Bx.into()],
            &[0x89, 0xD8],
        ),
        (
            Operation::StoreWord,
            vec![Memory::Direct(ADDRESS).into(), ax],
            &[0xA3, 0x34, 0x12],
        ),
        (
            Operation::StoreByte,
            vec![Memory::Indirect(IndirectReg::Di).into(), Reg8::Dh.into()],
            &[0x88, 0x35],
        ),
        (Operation::Return, vec![], &[0xC3]),
        (
            Operation::Interrupt,
            vec![Operand::Immediate(Immediate::Constant(0x21))],
            &[0xCD, 0x21],
        ),
    ];
    for (operation, operands, bytes) in cases {
        let encoded = Instruction::new(operation, operands).encode().unwrap();
        assert_eq!(encoded.bytes(), bytes);
    }
}

fn assert_error(operation: Operation, operands: &[Operand], expected: EncodeError) {
    assert_instruction_error(&Instruction::new(operation, operands), expected);
}

fn assert_instruction_error(instruction: &Instruction, expected: EncodeError) {
    assert_eq!(instruction.encode(), Err(expected));
    assert_eq!(instruction.encoded_len(), Err(expected));
}

#[test]
fn rejects_wrong_operand_count() {
    let al = Operand::Register(Reg8::Al.into());
    let imm = Operand::Immediate(Immediate::Constant(0x21));
    for (operation, operands, expected) in [
        (Operation::LoadByte, vec![al], 2),
        (Operation::StoreWord, vec![], 2),
        (Operation::Return, vec![imm], 0),
        (Operation::Interrupt, vec![], 1),
        (Operation::Interrupt, vec![imm, imm], 1),
    ] {
        let found = operands.len();
        assert_error(
            operation,
            &operands,
            EncodeError::OperandCount {
                operation,
                expected,
                found,
            },
        );
    }
}

#[test]
fn rejects_mismatched_register_width() {
    let al = Operand::Register(Reg8::Al.into());
    let ax = Operand::Register(Reg16::Ax.into());
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for (operation, operands, index, expected, found) in [
        (Operation::LoadByte, [ax, bx], 0, Width::Byte, Width::Word),
        (Operation::LoadWord, [al, bx], 0, Width::Word, Width::Byte),
        (Operation::LoadWord, [ax, al], 1, Width::Word, Width::Byte),
        (Operation::StoreByte, [bx, ax], 1, Width::Byte, Width::Word),
        (Operation::StoreWord, [bx, al], 1, Width::Word, Width::Byte),
    ] {
        assert_error(
            operation,
            &operands,
            EncodeError::WidthMismatch {
                operation,
                index,
                expected,
                found,
            },
        );
    }
}

#[test]
fn rejects_unsupported_addressing() {
    let ax = Operand::Register(Reg16::Ax.into());
    let imm = Operand::Immediate(Immediate::Constant(1));
    let direct = Operand::Memory(Memory::Direct(ADDRESS));
    let indirect = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for (operation, operands, index) in [
        (Operation::LoadWord, vec![imm, ax], 0),
        (Operation::LoadWord, vec![direct, ax], 0),
        (Operation::StoreWord, vec![ax, direct], 0),
        (Operation::StoreWord, vec![imm, ax], 0),
        (Operation::StoreWord, vec![direct, imm], 1),
        (Operation::StoreWord, vec![direct, indirect], 1),
        (Operation::Interrupt, vec![ax], 0),
        (Operation::Interrupt, vec![direct], 0),
    ] {
        assert_error(
            operation,
            &operands,
            EncodeError::UnsupportedAddressing { operation, index },
        );
    }
}

#[test]
fn rejects_out_of_range_immediates() {
    let al = Operand::Register(Reg8::Al.into());
    let ax = Operand::Register(Reg16::Ax.into());
    for (operation, operands, value, min, max) in [
        (Operation::LoadByte, vec![al], 256, -128, 255),
        (Operation::LoadByte, vec![al], -129, -128, 255),
        (Operation::LoadWord, vec![ax], 65536, -32768, 65535),
        (Operation::LoadWord, vec![ax], -32769, -32768, 65535),
        (Operation::Interrupt, vec![], 256, 0, 255),
        (Operation::Interrupt, vec![], -1, 0, 255),
    ] {
        let mut operands = operands;
        operands.push(Operand::Immediate(Immediate::Constant(value)));
        assert_error(
            operation,
            &operands,
            EncodeError::ImmediateOutOfRange { value, min, max },
        );
    }
}

#[test]
fn fixed_width_operations_accept_a_matching_explicit_width() {
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for (operation, operands, width) in [
        (Operation::LoadByte, vec![Reg8::Al.into(), bx], Width::Byte),
        (
            Operation::StoreWord,
            vec![bx, Reg16::Ax.into()],
            Width::Word,
        ),
        (Operation::Push, vec![bx], Width::Word),
    ] {
        let instruction = Instruction::new(operation, operands.clone()).with_width(width);
        let plain = Instruction::new(operation, operands);
        assert_eq!(instruction.encode(), plain.encode());
        decode_instruction(&instruction);
    }
}

#[test]
fn fixed_width_operations_reject_another_explicit_width() {
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for (operation, operands, expected, found) in [
        (
            Operation::LoadByte,
            vec![Reg8::Al.into(), bx],
            Width::Byte,
            Width::Word,
        ),
        (
            Operation::LoadWord,
            vec![Reg16::Ax.into(), bx],
            Width::Word,
            Width::Byte,
        ),
        (
            Operation::StoreByte,
            vec![bx, Reg8::Al.into()],
            Width::Byte,
            Width::Word,
        ),
        (
            Operation::StoreWord,
            vec![bx, Reg16::Ax.into()],
            Width::Word,
            Width::Byte,
        ),
        (Operation::Push, vec![bx], Width::Word, Width::Byte),
        (Operation::Pop, vec![bx], Width::Word, Width::Byte),
    ] {
        assert_instruction_error(
            &Instruction::new(operation, operands).with_width(found),
            EncodeError::ExplicitWidthMismatch {
                operation,
                expected,
                found,
            },
        );
    }
}

mod arithmetic;
mod shift;
mod single;
mod stack;
