use super::*;

const SINGLE: [Operation; 5] = [
    Operation::Not,
    Operation::Multiply,
    Operation::Divide,
    Operation::Increment,
    Operation::Decrement,
];

#[test]
fn single_register() {
    for operation in SINGLE {
        for width in [Width::Byte, Width::Word] {
            for reg in registers(width) {
                let decoded = decode(operation, &[reg.into()]);
                let short = matches!(operation, Operation::Increment | Operation::Decrement)
                    && width == Width::Word;
                let form = if short {
                    "r16"
                } else {
                    &format!("rm{}", bits(width))
                };
                decoded.assert_form(operation, form);
                assert_eq!(decoded.encoded.bytes().len(), if short { 1 } else { 2 });
                assert_eq!(decoded.instruction.op0_register(), iced_register(reg));
                decoded.assert_no_fields();
            }
        }
    }
}

#[test]
fn single_memory() {
    for operation in SINGLE {
        for width in [Width::Byte, Width::Word] {
            for memory in MEMORY {
                let instruction = Instruction::new(operation, [memory.into()]).with_width(width);
                let decoded = decode_instruction(&instruction);
                decoded.assert_form(operation, &format!("rm{}", bits(width)));
                decoded.assert_memory(0, memory);
            }
        }
    }
}

/// Reference encodings from `nasm -f bin` in 16-bit mode.
#[test]
fn single_matches_nasm_reference_bytes() {
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    let direct = Operand::Memory(Memory::Direct(ADDRESS));
    for (instruction, bytes) in [
        (
            Instruction::new(Operation::Increment, [Reg16::Ax.into()]),
            &[0x40][..],
        ),
        (
            Instruction::new(Operation::Increment, [Reg8::Al.into()]),
            &[0xFE, 0xC0],
        ),
        (
            Instruction::new(Operation::Increment, [bx]).with_width(Width::Word),
            &[0xFF, 0x07],
        ),
        (
            Instruction::new(Operation::Multiply, [bx]).with_width(Width::Byte),
            &[0xF6, 0x27],
        ),
        (
            Instruction::new(Operation::Divide, [direct]).with_width(Width::Word),
            &[0xF7, 0x36, 0x34, 0x12],
        ),
        (
            Instruction::new(Operation::Not, [direct]).with_width(Width::Word),
            &[0xF7, 0x16, 0x34, 0x12],
        ),
    ] {
        assert_eq!(instruction.encode().unwrap().bytes(), bytes);
    }
}

#[test]
fn single_rejects_invalid_operands() {
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for operation in SINGLE {
        assert_error(
            operation,
            &[Immediate::Constant(1).into()],
            EncodeError::UnsupportedAddressing {
                operation,
                index: 0,
            },
        );
        assert_error(operation, &[bx], EncodeError::UnknownWidth { operation });
        assert_instruction_error(
            &Instruction::new(operation, [Reg16::Cx.into()]).with_width(Width::Byte),
            EncodeError::ExplicitWidthMismatch {
                operation,
                expected: Width::Word,
                found: Width::Byte,
            },
        );
        assert_error(
            operation,
            &[bx, bx],
            EncodeError::OperandCount {
                operation,
                expected: 1,
                found: 2,
            },
        );
    }
}
