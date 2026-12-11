use super::*;

const SHIFT: [Operation; 8] = [
    Operation::ShiftLeft,
    Operation::ShiftRight,
    Operation::ShiftArithmeticLeft,
    Operation::ShiftArithmeticRight,
    Operation::RotateLeft,
    Operation::RotateRight,
    Operation::RotateCarryLeft,
    Operation::RotateCarryRight,
];

fn counts() -> [(Operand, &'static str); 2] {
    [
        (Immediate::Constant(1).into(), "1"),
        (Reg8::Cl.into(), "CL"),
    ]
}

#[test]
fn shift_register() {
    for operation in SHIFT {
        for width in [Width::Byte, Width::Word] {
            for reg in registers(width) {
                for (count, suffix) in counts() {
                    let decoded = decode(operation, &[reg.into(), count]);
                    decoded.assert_form(operation, &format!("rm{}_{suffix}", bits(width)));
                    assert_eq!(decoded.instruction.op0_register(), iced_register(reg));
                    assert_eq!(decoded.encoded.bytes().len(), 2);
                    assert_eq!(decoded.encoded.fixup(), None);
                }
            }
        }
    }
}

#[test]
fn shift_memory() {
    for operation in SHIFT {
        for width in [Width::Byte, Width::Word] {
            for memory in MEMORY {
                for (count, suffix) in counts() {
                    let instruction =
                        Instruction::new(operation, [memory.into(), count]).with_width(width);
                    let decoded = decode_instruction(&instruction);
                    decoded.assert_form(operation, &format!("rm{}_{suffix}", bits(width)));
                    decoded.assert_memory(0, memory);
                }
            }
        }
    }
}

/// Reference encodings from `nasm -f bin` in 16-bit mode.
#[test]
fn shift_matches_nasm_reference_bytes() {
    let ax = Operand::Register(Reg16::Ax.into());
    let one = Operand::Immediate(Immediate::Constant(1));
    for (operation, count, bytes) in [
        (Operation::ShiftArithmeticLeft, one, [0xD1, 0xE0]),
        (Operation::ShiftLeft, one, [0xD1, 0xE0]),
        (Operation::ShiftLeft, Reg8::Cl.into(), [0xD3, 0xE0]),
    ] {
        let encoded = Instruction::new(operation, [ax, count]).encode().unwrap();
        assert_eq!(encoded.bytes(), bytes);
    }
}

#[test]
fn shift_rejects_invalid_operands() {
    let ax = Operand::Register(Reg16::Ax.into());
    let one = Operand::Immediate(Immediate::Constant(1));
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for operation in SHIFT {
        for count in [
            Immediate::Constant(0).into(),
            Immediate::Constant(2).into(),
            Immediate::Symbolic(1).into(),
            Reg8::Bl.into(),
            Reg16::Cx.into(),
            bx,
        ] {
            assert_error(
                operation,
                &[ax, count],
                EncodeError::ShiftCount { operation },
            );
        }
        assert_error(
            operation,
            &[one, one],
            EncodeError::UnsupportedAddressing {
                operation,
                index: 0,
            },
        );
        assert_error(
            operation,
            &[bx, one],
            EncodeError::UnknownWidth { operation },
        );
        assert_error(
            operation,
            &[ax],
            EncodeError::OperandCount {
                operation,
                expected: 2,
                found: 1,
            },
        );
    }
}
