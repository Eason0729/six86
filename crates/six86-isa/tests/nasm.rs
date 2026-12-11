//! Differential test: `nasm` must assemble each case to the bytes that `six86-isa` emits, and
//! `ndisasm -b 16` must split those bytes into the same instructions.
//!
//! If `nasm` or `ndisasm` cannot run, the test passes without a check, or fails with
//! `SIX86_REQUIRE_NASM=1`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use six86_isa::{
    Immediate, IndirectReg, Instruction, Memory, Operand, Operation, Reg8, Reg16, Register, Width,
};

const ARITHMETIC: [Operation; 5] = [
    Operation::Add,
    Operation::Subtract,
    Operation::And,
    Operation::Or,
    Operation::Xor,
];
const SINGLE: [Operation; 5] = [
    Operation::Not,
    Operation::Multiply,
    Operation::Divide,
    Operation::Increment,
    Operation::Decrement,
];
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
const DIRECT: Memory = Memory::Direct(0x1234);
const BX: Memory = Memory::Indirect(IndirectReg::Bx);
const SI: Memory = Memory::Indirect(IndirectReg::Si);
const DI: Memory = Memory::Indirect(IndirectReg::Di);

fn nasm_mnemonic(operation: Operation) -> &'static str {
    match operation {
        Operation::LoadByte | Operation::LoadWord | Operation::StoreByte | Operation::StoreWord => {
            "mov"
        }
        Operation::Return => "ret",
        Operation::Interrupt => "int",
        Operation::Push => "push",
        Operation::Pop => "pop",
        Operation::Add => "add",
        Operation::Subtract => "sub",
        Operation::And => "and",
        Operation::Or => "or",
        Operation::Xor => "xor",
        Operation::Not => "not",
        Operation::Multiply => "mul",
        Operation::Divide => "div",
        Operation::Increment => "inc",
        Operation::Decrement => "dec",
        Operation::ShiftLeft => "shl",
        Operation::ShiftRight => "shr",
        Operation::ShiftArithmeticLeft => "sal",
        Operation::ShiftArithmeticRight => "sar",
        Operation::RotateLeft => "rol",
        Operation::RotateRight => "ror",
        Operation::RotateCarryLeft => "rcl",
        Operation::RotateCarryRight => "rcr",
    }
}

/// `nasm` source line; `strict word` keeps the full-width field that symbolic immediates get.
fn nasm_line(instruction: &Instruction) -> String {
    let size = match (instruction.width, instruction.operation) {
        (Some(Width::Byte), _) => "byte ",
        (Some(Width::Word), _) | (None, Operation::Push | Operation::Pop) => "word ",
        (None, _) => "",
    };
    let operands: Vec<String> = instruction
        .operands
        .iter()
        .map(|operand| match *operand {
            Operand::Register(reg) => match reg {
                Register::Byte(reg) => reg.to_string(),
                Register::Word(reg) => reg.to_string(),
            },
            Operand::Immediate(Immediate::Constant(value)) => value.to_string(),
            Operand::Immediate(Immediate::Symbolic(value)) => format!("strict word {value}"),
            Operand::Memory(Memory::Direct(address)) => format!("{size}[{address:#06x}]"),
            Operand::Memory(Memory::Indirect(base)) => {
                let base = match base {
                    IndirectReg::Bx => "bx",
                    IndirectReg::Si => "si",
                    IndirectReg::Di => "di",
                };
                format!("{size}[{base}]")
            }
        })
        .collect();
    format!(
        "{} {}",
        nasm_mnemonic(instruction.operation),
        operands.join(", ")
    )
}

fn cases() -> Vec<Instruction> {
    let new = |operation, operands: &[Operand]| Instruction::new(operation, operands);
    let constant = |value| Operand::Immediate(Immediate::Constant(value));
    let symbolic = |value| Operand::Immediate(Immediate::Symbolic(value));
    let (al, bl, cl, dh) = (
        Reg8::Al.into(),
        Reg8::Bl.into(),
        Reg8::Cl.into(),
        Reg8::Dh.into(),
    );
    let (ax, bx, cx, si) = (
        Reg16::Ax.into(),
        Reg16::Bx.into(),
        Reg16::Cx.into(),
        Reg16::Si.into(),
    );
    let (sp, di) = (Reg16::Sp.into(), Reg16::Di.into());
    let byte_values = [0, 1, 5, 127, 128, 255, -1, -128];
    let word_values = [
        0, 1, 5, 127, 128, 200, -1, -128, -129, 0x1234, 0xFF7F, 0xFF80, 0xFFFF, -32768,
    ];

    let mut cases = vec![
        new(Operation::LoadByte, &[al, DIRECT.into()]),
        new(Operation::LoadWord, &[cx, SI.into()]),
        new(Operation::LoadWord, &[si, constant(0x1234)]),
        new(Operation::StoreByte, &[BX.into(), dh]),
        new(Operation::StoreWord, &[DIRECT.into(), ax]),
        new(Operation::Return, &[]),
        new(Operation::Interrupt, &[constant(0x21)]),
    ];
    for operation in [Operation::Push, Operation::Pop] {
        for operand in [ax, sp, di, BX.into(), DIRECT.into()] {
            cases.push(new(operation, &[operand]));
        }
    }
    for operation in ARITHMETIC {
        for operands in [[al, bl], [bx, si], [dh, BX.into()], [DIRECT.into(), cx]] {
            cases.push(new(operation, &operands));
        }
        for dst in [al, bl] {
            cases.extend(byte_values.map(|value| new(operation, &[dst, constant(value)])));
        }
        cases
            .extend(byte_values.map(|value| {
                new(operation, &[SI.into(), constant(value)]).with_width(Width::Byte)
            }));
        for dst in [ax, bx] {
            cases.extend(word_values.map(|value| new(operation, &[dst, constant(value)])));
            cases.extend([5, 0x1234].map(|value| new(operation, &[dst, symbolic(value)])));
        }
        cases
            .extend(word_values.map(|value| {
                new(operation, &[DI.into(), constant(value)]).with_width(Width::Word)
            }));
        cases.push(new(operation, &[DI.into(), symbolic(5)]).with_width(Width::Word));
    }
    for operation in SINGLE {
        for operand in [al, dh, ax, cx] {
            cases.push(new(operation, &[operand]));
        }
        cases.push(new(operation, &[BX.into()]).with_width(Width::Byte));
        cases.push(new(operation, &[DIRECT.into()]).with_width(Width::Word));
    }
    for operation in SHIFT {
        for count in [constant(1), cl] {
            cases.push(new(operation, &[al, count]));
            cases.push(new(operation, &[bx, count]));
            cases.push(new(operation, &[SI.into(), count]).with_width(Width::Byte));
            cases.push(new(operation, &[DIRECT.into(), count]).with_width(Width::Word));
        }
    }
    cases
}

/// Returns `false` after printing a skip notice when `program` cannot run.
fn tool_available(program: &str) -> bool {
    if Command::new(program).arg("-v").output().is_ok() {
        return true;
    }
    assert!(
        env::var("SIX86_REQUIRE_NASM").as_deref() != Ok("1"),
        "SIX86_REQUIRE_NASM=1, but `{program}` cannot run"
    );
    eprintln!("skipping the nasm differential test: `{program}` cannot run");
    false
}

fn run(command: &mut Command) -> String {
    let output = command.output().expect("run the oracle");
    assert!(
        output.status.success(),
        "{command:?} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 oracle output")
}

fn work_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("six86-isa-nasm");
    fs::create_dir_all(&dir).expect("create the oracle directory");
    dir
}

#[test]
fn encodings_match_nasm_and_ndisasm() {
    if !tool_available("nasm") || !tool_available("ndisasm") {
        return;
    }
    let cases = cases();
    let encoded: Vec<Vec<u8>> = cases
        .iter()
        .map(|instruction| {
            let encoded = instruction.encode().expect("valid case");
            encoded.bytes().to_vec()
        })
        .collect();
    let dir = work_dir();

    let mut source = String::from("bits 16\ncpu 8086\n");
    for instruction in &cases {
        writeln!(source, "{}", nasm_line(instruction)).unwrap();
    }
    fs::write(dir.join("cases.asm"), source).unwrap();
    run(Command::new("nasm")
        .args(["-f", "bin", "-o"])
        .arg(dir.join("cases.bin"))
        .arg(dir.join("cases.asm")));
    let expected = fs::read(dir.join("cases.bin")).unwrap();
    let mut offset = 0;
    for (instruction, bytes) in cases.iter().zip(&encoded) {
        let end = (offset + bytes.len()).min(expected.len());
        assert_eq!(
            &expected[offset..end],
            &bytes[..],
            "`{}` at offset {offset}",
            nasm_line(instruction)
        );
        offset += bytes.len();
    }
    assert_eq!(offset, expected.len());

    fs::write(dir.join("six86.bin"), encoded.concat()).unwrap();
    let listing = run(Command::new("ndisasm")
        .args(["-b", "16"])
        .arg(dir.join("six86.bin")));
    let lines: Vec<&str> = listing.lines().collect();
    assert_eq!(lines.len(), cases.len(), "{listing}");
    for ((instruction, bytes), line) in cases.iter().zip(&encoded).zip(lines) {
        // An `ndisasm` line is `<offset> <hex bytes> <mnemonic> <operands>`.
        let mut fields = line.split_whitespace();
        let mut hex = String::new();
        for byte in bytes {
            write!(hex, "{byte:02X}").unwrap();
        }
        assert_eq!(fields.nth(1), Some(hex.as_str()), "{line}");
        let mnemonic = match instruction.operation {
            // `SAL` and `SHL` share one encoding, which `ndisasm` prints as `shl`.
            Operation::ShiftArithmeticLeft => "shl",
            operation => nasm_mnemonic(operation),
        };
        assert_eq!(fields.next(), Some(mnemonic), "{line}");
    }
}
