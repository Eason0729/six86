//! SiX86 mnemonic spellings for each [`Operation`].
//!
//! The course has not published the final SiX86 opcode table. When it does, update only
//! [`MNEMONICS`].

use crate::instruction::Operation;

const MNEMONICS: [(&str, Operation); 6] = [
    ("LDB", Operation::LoadByte),
    ("LDW", Operation::LoadWord),
    ("STB", Operation::StoreByte),
    ("STW", Operation::StoreWord),
    ("RET", Operation::Return),
    ("INT", Operation::Interrupt),
];

impl Operation {
    /// Looks up an operation by its SiX86 mnemonic, ignoring ASCII case.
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
    fn unknown_mnemonic_has_no_operation() {
        assert_eq!(Operation::from_mnemonic("MOV"), None);
    }
}
