use iced_x86::{Code, ConstantOffsets, Decoder, DecoderOptions};

use crate::{EncodeError, Instruction, Memory, Operand, Operation, Reg16};

const ADDRESS: u16 = 0x1234;

struct Decoded {
    instruction: iced_x86::Instruction,
    offsets: ConstantOffsets,
}

/// Encodes, checks `encoded_len`, and decodes the bytes as one complete 16-bit instruction.
fn decode(operation: Operation, operands: &[Operand]) -> Decoded {
    let instruction = Instruction::new(operation, operands);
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
        instruction: iced,
        offsets,
    }
}

impl Decoded {
    fn assert_no_fields(&self) {
        assert!(!self.offsets.has_displacement());
        assert!(!self.offsets.has_immediate());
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
        let decoded = decode(Operation::Interrupt, &[Operand::Immediate(vector)]);
        assert_eq!(decoded.instruction.code(), Code::Int_imm8);
        assert_eq!(i32::from(decoded.instruction.immediate8()), vector);
        assert_eq!(decoded.offsets.immediate_size(), 1);
    }
}

/// Reference encodings from `nasm -f bin` in 16-bit mode.
#[test]
fn matches_nasm_reference_bytes() {
    let cases: [(Operation, Vec<Operand>, &[u8]); 2] = [
        (Operation::Return, vec![], &[0xC3]),
        (
            Operation::Interrupt,
            vec![Operand::Immediate(0x21)],
            &[0xCD, 0x21],
        ),
    ];
    for (operation, operands, bytes) in cases {
        let encoded = Instruction::new(operation, operands).encode().unwrap();
        assert_eq!(encoded.bytes(), bytes);
    }
}

fn assert_error(operation: Operation, operands: &[Operand], expected: EncodeError) {
    let instruction = Instruction::new(operation, operands);
    assert_eq!(instruction.encode(), Err(expected));
    assert_eq!(instruction.encoded_len(), Err(expected));
}

#[test]
fn rejects_wrong_operand_count() {
    let imm = Operand::Immediate(0x21);
    for (operation, operands, expected) in [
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
fn rejects_unsupported_addressing() {
    let ax = Operand::Register(Reg16::Ax.into());
    let direct = Operand::Memory(Memory::Direct(ADDRESS));
    for (operation, operands, index) in [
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
    for (operation, operands, value, min, max) in [
        (Operation::Interrupt, vec![], 256, 0, 255),
        (Operation::Interrupt, vec![], -1, 0, 255),
    ] {
        let mut operands = operands;
        operands.push(Operand::Immediate(value));
        assert_error(
            operation,
            &operands,
            EncodeError::ImmediateOutOfRange { value, min, max },
        );
    }
}
