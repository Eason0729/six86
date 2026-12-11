use super::*;

const fn stack_codes(operation: Operation) -> (Code, Code) {
    match operation {
        Operation::Push => (Code::Push_r16, Code::Push_rm16),
        _ => (Code::Pop_r16, Code::Pop_rm16),
    }
}

#[test]
fn stack_word_register() {
    for operation in [Operation::Push, Operation::Pop] {
        for reg in registers(Width::Word) {
            let decoded = decode(operation, &[reg.into()]);
            assert_eq!(decoded.encoded.bytes().len(), 1);
            assert_eq!(decoded.instruction.code(), stack_codes(operation).0);
            assert_eq!(decoded.instruction.op0_register(), iced_register(reg));
            decoded.assert_no_fields();
        }
    }
}

#[test]
fn stack_word_in_memory() {
    for operation in [Operation::Push, Operation::Pop] {
        let code = stack_codes(operation).1;
        let decoded = decode(operation, &[Memory::Direct(ADDRESS).into()]);
        assert_eq!(decoded.instruction.code(), code);
        decoded.assert_direct(0);
        for base in INDIRECT {
            let decoded = decode(operation, &[Memory::Indirect(base).into()]);
            assert_eq!(decoded.instruction.code(), code);
            decoded.assert_indirect(0, base);
        }
    }
}

/// Reference encodings from `nasm -f bin` in 16-bit mode.
#[test]
fn stack_matches_nasm_reference_bytes() {
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for (operation, operand, bytes) in [
        (Operation::Push, Reg16::Ax.into(), &[0x50][..]),
        (Operation::Push, bx, &[0xFF, 0x37]),
        (Operation::Pop, bx, &[0x8F, 0x07]),
    ] {
        let encoded = Instruction::new(operation, [operand]).encode().unwrap();
        assert_eq!(encoded.bytes(), bytes);
    }
}

#[test]
fn stack_rejects_byte_registers_and_immediates() {
    for operation in [Operation::Push, Operation::Pop] {
        assert_error(
            operation,
            &[Reg8::Al.into()],
            EncodeError::WidthMismatch {
                operation,
                index: 0,
                expected: Width::Word,
                found: Width::Byte,
            },
        );
        assert_error(
            operation,
            &[Immediate::Constant(5).into()],
            EncodeError::UnsupportedAddressing {
                operation,
                index: 0,
            },
        );
        assert_error(
            operation,
            &[],
            EncodeError::OperandCount {
                operation,
                expected: 1,
                found: 0,
            },
        );
    }
}
