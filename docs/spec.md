# SiX86 Course Specification Summary

Extracted from `data/07-AY115A-E247400-Course_Project /E247400-AY115A-TGP-(SiX86)-R0.pdf` (AY115A E236600/E247400 System Software) to avoid re-reading the PDF.
Course textbook reference: Leland L. Beck, *System Software – An Introduction to Systems Programming* (3rd ed., 2016).

## Execution Environment

- Host tools: `ASiX86` and the linking loader run on Linux or Windows.
- Target runtime: Linked executables run on a 16-bit Intel 8086 CPU in MS-DOS (Windows XP VM).

## Instruction Set Architecture (SiX86)

SiX86 (Simplified Instructional X86) is a single-segment 16-bit subset of Intel 8086 with renamed mnemonics.

### Registers

| Encoding | 8-bit | 16-bit |
| :--- | :--- | :--- |
| `000` | `AL` | `AX` |
| `001` | `CL` | `CX` |
| `010` | `DL` | `DX` |
| `011` | `BL` | `BX` |
| `100` | `AH` | `SP` |
| `101` | `CH` | `BP` |
| `110` | `DH` | `SI` |
| `111` | `BH` | `DI` |

### Memory and Data Model

- Capacity: 64 KiB (65,536 bytes), single segment, 16-bit addresses `0x0000..=0xFFFF`.
- Representation: Byte-addressable, 2-byte little-endian words, 2's complement signed integers.
- Memory layout:
  - `0x0000..=0x00FF`: System communication area (MS-DOS PSP).
  - `0x0100..=0x010F`: SiX86 reserved area (16 bytes).
  - `0x0110..=0xFFFF`: User program area (maximum program size: 65,263 bytes = `0xFFFF - 0x0110`).
- System calls and exit: User programs invoke MS-DOS `INT 0x21` for I/O and execute `RET` to terminate.

### Instructions and Encoding

- Format: 2-address, variable-length (1 to 4 bytes) standard 8086 encoding (`OPCODE [D][W]`, `MOD REG R/M`, optional displacement, optional immediate).
- Omissions: Instruction prefixes and SIB bytes are excluded.
- Addressing modes: Direct, immediate (`%`), register, and register indirect (`[BX]`, `[SI]`, `[DI]`).
- Instruction groups (~40 instructions; full opcode table TBA):
  - Data movement: `LDB`/`LDW`, `STB`/`STW`, `PUSH`/`POP`, ...
  - Arithmetic: `ADD`, `SUB`, `MUL`, `DIV`, `INC`/`DEC`, ...
  - Shifting and rotation: `SHL`/`SHR`, `SAL`/`SAR`, `ROL`/`ROR`, `RCL`/`RCR`
  - Logic: `AND`, `OR`, `NOT`, `XOR`
  - Control: `JMP`, conditional jumps (`JMP` on condition codes), `CALL`/`RET`, `LOOP`, `INT`

## Assembler (`ASiX86`)

- CLI usage: `ASiX86 srcfile objfile lstfile`
- Source format: Plain text, fixed format required, free format optional.
- Program origins: Absolute programs start at `0x0110`; relocatable programs start at `0x0000`.
- Directives:
  - Basic: `START`/`END`, `BYTE`/`RESB`, `WORD`/`RESW`
  - Extended: `ORG`, `EQU`, `EXTREF`/`EXTDEF`, `CSECT`, `PROC`/`ENDP`
- Literals: Numeric constants, character constants, and character strings.
- Object file (Beck Chapter 2): `H` (Header), `T` (Text), `M` (Modification, revised per Beck p. 89), `D` (Define), `R` (Refer), and `E` (End) records.
- Listing file (`lstfile`): Printable listing modeled after Beck's `SICASM`, containing processed source code, generated machine code, and a symbol cross-reference table (definition and usage locations).

## Linking Loader

Detailed specification is TBA.
It links one or more SiX86 object programs and a function library into a single-segment MS-DOS executable.

## Scope Tiers

- Basic: Absolute and relocatable programs; selected 8086 instructions (data movement, arithmetic, control, logic); direct, immediate, register, and `[BX/SI/DI]` addressing; `START`/`END`, `BYTE`/`WORD`, `RESB`/`RESW`; `H`, `T`, `M`, `E` records.
- Minimum extension: `ORG`, `EQU`, `EXTREF`/`EXTDEF`, `CSECT`; immediate prefix (`%`); `D`, `R`, and revised `M` records.
- Optional bonus: Program blocks, program units (control sections), assembly-time expression evaluation, and free-format source lines.
