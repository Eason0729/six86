//! SiX86 mnemonic spellings for each [`Operation`].
//!
//! Update only [`MNEMONICS`] when the course publishes the final SiX86 opcode table.

use crate::instruction::Operation;

const MNEMONICS: [(&str, Operation); 26] = [
    ("LDB", Operation::LoadByte),
    ("LDW", Operation::LoadWord),
    ("STB", Operation::StoreByte),
    ("STW", Operation::StoreWord),
    ("RET", Operation::Return),
    ("INT", Operation::Interrupt),
    ("PUSH", Operation::Push),
    ("POP", Operation::Pop),
    ("ADD", Operation::Add),
    ("SUB", Operation::Subtract),
    ("AND", Operation::And),
    ("OR", Operation::Or),
    ("XOR", Operation::Xor),
    ("NOT", Operation::Not),
    ("MUL", Operation::Multiply),
    ("DIV", Operation::Divide),
    ("INC", Operation::Increment),
    ("DEC", Operation::Decrement),
    ("SHL", Operation::ShiftLeft),
    ("SHR", Operation::ShiftRight),
    ("SAL", Operation::ShiftArithmeticLeft),
    ("SAR", Operation::ShiftArithmeticRight),
    ("ROL", Operation::RotateLeft),
    ("ROR", Operation::RotateRight),
    ("RCL", Operation::RotateCarryLeft),
    ("RCR", Operation::RotateCarryRight),
];

impl Operation {
    /// Ignores ASCII case.
    #[must_use]
    pub fn from_mnemonic(name: &str) -> Option<Self> {
        MNEMONICS
            .iter()
            .find(|(mnemonic, _)| mnemonic.eq_ignore_ascii_case(name))
            .map(|&(_, operation)| operation)
    }

    /// Upper-case SiX86 mnemonic.
    #[must_use]
    pub fn mnemonic(self) -> &'static str {
        for (mnemonic, operation) in MNEMONICS {
            if operation == self {
                return mnemonic;
            }
        }
        unreachable!("MNEMONICS lists every Operation")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_round_trips_through_its_mnemonic() {
        for (name, operation) in MNEMONICS {
            assert_eq!(operation.mnemonic(), name);
            assert_eq!(Operation::from_mnemonic(name), Some(operation));
            assert_eq!(
                Operation::from_mnemonic(&name.to_ascii_lowercase()),
                Some(operation)
            );
        }
    }

    #[test]
    fn every_operation_has_a_mnemonic_row() {
        let all = [
            Operation::LoadByte,
            Operation::LoadWord,
            Operation::StoreByte,
            Operation::StoreWord,
            Operation::Return,
            Operation::Interrupt,
            Operation::Push,
            Operation::Pop,
            Operation::Add,
            Operation::Subtract,
            Operation::And,
            Operation::Or,
            Operation::Xor,
            Operation::Not,
            Operation::Multiply,
            Operation::Divide,
            Operation::Increment,
            Operation::Decrement,
            Operation::ShiftLeft,
            Operation::ShiftRight,
            Operation::ShiftArithmeticLeft,
            Operation::ShiftArithmeticRight,
            Operation::RotateLeft,
            Operation::RotateRight,
            Operation::RotateCarryLeft,
            Operation::RotateCarryRight,
        ];
        for operation in all {
            // A new `Operation` variant stops this match from compiling until `all` lists it.
            match operation {
                Operation::LoadByte
                | Operation::LoadWord
                | Operation::StoreByte
                | Operation::StoreWord
                | Operation::Return
                | Operation::Interrupt
                | Operation::Push
                | Operation::Pop
                | Operation::Add
                | Operation::Subtract
                | Operation::And
                | Operation::Or
                | Operation::Xor
                | Operation::Not
                | Operation::Multiply
                | Operation::Divide
                | Operation::Increment
                | Operation::Decrement
                | Operation::ShiftLeft
                | Operation::ShiftRight
                | Operation::ShiftArithmeticLeft
                | Operation::ShiftArithmeticRight
                | Operation::RotateLeft
                | Operation::RotateRight
                | Operation::RotateCarryLeft
                | Operation::RotateCarryRight => {}
            }
            assert!(
                MNEMONICS.iter().any(|&(_, listed)| listed == operation),
                "{operation:?} has no MNEMONICS row"
            );
        }
        assert_eq!(MNEMONICS.len(), all.len());
    }

    #[test]
    fn unknown_mnemonic_has_no_operation() {
        assert_eq!(Operation::from_mnemonic("MOV"), None);
    }
}
