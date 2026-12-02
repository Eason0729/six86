# Documentation

## Decide what to document

Document facts that names and types do not explain.
Include contracts, constraints, design reasons, and surprising behavior when the reader needs that information.
Do not assume that every reader knows a specialized algorithm.

Apply the deletion test to each comment:

1. Delete the words that restate the name, type, or signature of the item.
2. If nothing remains, delete the comment.
3. If a fact remains, keep only that fact.

Write no comment by default.
Add a comment only for a fact that the reader cannot get from the name, the signature, or the code.
Write the comment as one line.
If a comment needs more than one line, tell the user which comment and why.

For example, `supportPDF` does not need a comment that says "Supports PDF."
A version field can still need documentation about when the program updates or compares that field.

Do not copy a comment from neighboring code because it looks like a convention.
Judge each comment with the deletion test.

## Write the comment

- Write code comments in English.
  To refer to a user interface label in another language, use its English name.
- Start with the standard term for the result: "Top-k searchable chunks nearest to `$vec`."
- Do not write what the code does not do.
  A reader takes such a sentence as a hint that other code does it.
  Keep the sentence only if a reader would expect the opposite behavior.
- Do not write what is common sense from the context.

## Choose the location

Place each fact at the level where it applies.

| Scope | Location |
|---|---|
| A concept across the codebase | A Markdown document (`README.md`) |
| A concept across several modules | Crate-level documentation (`//!`) and `Cargo.toml` description |
| A type's responsibility | Type documentation |
| A method's contract | A documentation comment above the method |
| A reason or constraint for a statement | An inline comment above the statement |

Define each fact once.
From other locations, refer to that definition.

## Describe contracts and implementation

In method documentation, describe the interface contract.
Include relevant inputs, results, preconditions, side effects, and failure behavior.
Keep implementation reasons in inline comments near the relevant code.
Do not put a reason, a log message, or the table that the code reads in method documentation.

For example, place the reason for a transaction's isolation level immediately above the statement that starts the transaction.
Explain which behavior requires that isolation level.
Do not describe only what the transaction call already says.

## Failures from real reviews

| Wrote | Failure | Instead |
|---|---|---|
| `/// Relocation entry of 區段.` on `section_reloc_entry` | Restates the name, and is not in English. | Delete. |
| `/// The symbol holding the matching name; the lowest address when several do.` on `find_by_name` | The first part restates the name. | `/// When several symbols match, returns the one with the lowest address.` |
| `/// records.entry_addr: the entry address of the module.` | Restates the field name. | `/// Execution entry offset relative to the control section; None for library modules.` |
| `/// get symbol table` on `symtab()` | Restates the name. | Delete. |
| `/// The pass does not resolve external symbols.` | States what the code does not do. | Delete. |
| `// Check EOF before parsing, or a truncated file surfaces as a confusing hex error.`, copied from a sibling module | The code obviously checks EOF. | Delete. |
| `/// Rejects addresses past 0xFFFF. Runs behind check_bounds.` on `validate_address` | The name and the body already say it. | Delete. |
