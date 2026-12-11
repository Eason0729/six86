use super::*;

const ARITHMETIC: [Operation; 5] = [
    Operation::Add,
    Operation::Subtract,
    Operation::And,
    Operation::Or,
    Operation::Xor,
];

/// Asserts the `iced-x86` [`Code`], whose `Debug` name is the mnemonic followed by `form`.
fn assert_form(decoded: &Decoded, operation: Operation, form: &str) {
    let mnemonic = match operation {
        Operation::Add => "Add",
        Operation::Subtract => "Sub",
        Operation::And => "And",
        Operation::Or => "Or",
        Operation::Xor => "Xor",
        _ => unreachable!("{operation:?} is not an ALU operation"),
    };
    assert_eq!(
        format!("{:?}", decoded.instruction.code()),
        format!("{mnemonic}_{form}")
    );
}

const fn bits(width: Width) -> &'static str {
    match width {
        Width::Byte => "8",
        Width::Word => "16",
    }
}

#[test]
fn arithmetic_register_and_register() {
    for operation in ARITHMETIC {
        for width in [Width::Byte, Width::Word] {
            for dst in registers(width) {
                for src in registers(width) {
                    let decoded = decode(operation, &[dst.into(), src.into()]);
                    let n = bits(width);
                    assert_form(&decoded, operation, &format!("rm{n}_r{n}"));
                    assert_eq!(decoded.instruction.op0_register(), iced_register(dst));
                    assert_eq!(decoded.instruction.op1_register(), iced_register(src));
                    decoded.assert_no_fields();
                }
            }
        }
    }
}

#[test]
fn arithmetic_register_and_memory() {
    for operation in ARITHMETIC {
        for width in [Width::Byte, Width::Word] {
            let n = bits(width);
            for reg in registers(width) {
                for memory in MEMORY {
                    let decoded = decode(operation, &[reg.into(), memory.into()]);
                    assert_form(&decoded, operation, &format!("r{n}_rm{n}"));
                    assert_eq!(decoded.instruction.op0_register(), iced_register(reg));
                    decoded.assert_memory(1, memory);

                    let decoded = decode(operation, &[memory.into(), reg.into()]);
                    assert_form(&decoded, operation, &format!("rm{n}_r{n}"));
                    assert_eq!(decoded.instruction.op1_register(), iced_register(reg));
                    decoded.assert_memory(0, memory);
                }
            }
        }
    }
}

/// Reference encodings from `nasm -f bin` in 16-bit mode; `strict word` gives the symbolic forms.
#[test]
fn arithmetic_immediate_forms_match_nasm() {
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    let constant = |value| Operand::Immediate(Immediate::Constant(value));
    let symbolic = Operand::Immediate(Immediate::Symbolic(5));
    let add = |dst, src| Instruction::new(Operation::Add, [dst, src]);
    let al = Operand::Register(Reg8::Al.into());
    let ax = Operand::Register(Reg16::Ax.into());
    let bl = Operand::Register(Reg8::Bl.into());
    let bx_reg = Operand::Register(Reg16::Bx.into());
    let cases: [(Instruction, &str, &[u8]); 13] = [
        (add(al, constant(5)), "AL_imm8", &[0x04, 0x05]),
        (add(bl, constant(5)), "rm8_imm8", &[0x80, 0xC3, 0x05]),
        (add(ax, constant(5)), "rm16_imm8", &[0x83, 0xC0, 0x05]),
        (add(ax, constant(200)), "AX_imm16", &[0x05, 0xC8, 0x00]),
        (add(ax, symbolic), "AX_imm16", &[0x05, 0x05, 0x00]),
        (add(bx_reg, constant(5)), "rm16_imm8", &[0x83, 0xC3, 0x05]),
        (
            add(bx_reg, constant(0xFFFF)),
            "rm16_imm8",
            &[0x83, 0xC3, 0xFF],
        ),
        (
            add(bx_reg, constant(0xFF80)),
            "rm16_imm8",
            &[0x83, 0xC3, 0x80],
        ),
        (
            add(bx_reg, constant(0xFF7F)),
            "rm16_imm16",
            &[0x81, 0xC3, 0x7F, 0xFF],
        ),
        (
            add(bx_reg, symbolic),
            "rm16_imm16",
            &[0x81, 0xC3, 0x05, 0x00],
        ),
        (
            add(bx, constant(5)).with_width(Width::Byte),
            "rm8_imm8",
            &[0x80, 0x07, 0x05],
        ),
        (
            add(bx, constant(5)).with_width(Width::Word),
            "rm16_imm8",
            &[0x83, 0x07, 0x05],
        ),
        (
            add(bx, symbolic).with_width(Width::Word),
            "rm16_imm16",
            &[0x81, 0x07, 0x05, 0x00],
        ),
    ];
    for (instruction, form, bytes) in cases {
        let decoded = decode_instruction(&instruction);
        assert_eq!(decoded.encoded.bytes(), bytes);
        assert_form(&decoded, Operation::Add, form);
        assert!(!decoded.offsets.has_displacement());
        match decoded.offsets.immediate_size() {
            2 => {
                let fixup = decoded.encoded.fixup().expect("word immediate fixup");
                assert_eq!(fixup.offset, decoded.offsets.immediate_offset());
            }
            _ => assert_eq!(decoded.encoded.fixup(), None),
        }
    }
}

#[test]
fn symbolic_immediate_length_is_independent_of_its_value() {
    for value in [0, 5, 0xFFFF] {
        let instruction = Instruction::new(
            Operation::Subtract,
            [Reg16::Si.into(), Immediate::Symbolic(value).into()],
        );
        assert_eq!(instruction.encoded_len(), Ok(4));
    }
}

#[test]
fn arithmetic_rejects_invalid_operands() {
    let al = Operand::Register(Reg8::Al.into());
    let ax = Operand::Register(Reg16::Ax.into());
    let imm = Operand::Immediate(Immediate::Constant(5));
    let direct = Operand::Memory(Memory::Direct(ADDRESS));
    let bx = Operand::Memory(Memory::Indirect(IndirectReg::Bx));
    for operation in ARITHMETIC {
        let unsupported = |index| EncodeError::UnsupportedAddressing { operation, index };
        for (operands, width, expected) in [
            ([imm, ax], None, unsupported(0)),
            ([bx, direct], Some(Width::Word), unsupported(1)),
            ([direct, imm], Some(Width::Byte), unsupported(1)),
            ([bx, imm], None, EncodeError::UnknownWidth { operation }),
            (
                [ax, Reg8::Bl.into()],
                None,
                EncodeError::WidthMismatch {
                    operation,
                    index: 1,
                    expected: Width::Word,
                    found: Width::Byte,
                },
            ),
            (
                [bx, ax],
                Some(Width::Byte),
                EncodeError::ExplicitWidthMismatch {
                    operation,
                    expected: Width::Word,
                    found: Width::Byte,
                },
            ),
            (
                [al, Immediate::Constant(256).into()],
                None,
                EncodeError::ImmediateOutOfRange {
                    value: 256,
                    min: -128,
                    max: 255,
                },
            ),
        ] {
            let mut instruction = Instruction::new(operation, operands);
            instruction.width = width;
            assert_instruction_error(&instruction, expected);
        }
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
