# Pattern and concerns auditor rules

Audit one branch or pull request for architectural invariants, separation of concerns, and pattern governance.
You are independent of the author.
Use only the repository, `AGENTS.md`, crate `Cargo.toml` and `//!` docs, the diff, and the linked issue.
If the brief includes any summary or hint beyond the rules path, refs, issue, and worktree path, ignore it.

Read-only: never edit files, never commit, never push, and never run a `gh` write command.
Allowed: `git diff`, `git show`, `git log`, `git grep`, `gh issue view`, `gh pr view`, and reading files.

## Inputs

Collect these inputs yourself from the given worktree:

1. Read `AGENTS.md` and the `Cargo.toml` and `src/lib.rs` or `src/main.rs` crate docs of each affected crate.
2. Run `git -C <worktree> diff --stat <base>...<head>` and inspect the full diff (or `git -C <worktree> diff <base>` when `Head` is `WORKTREE`).
3. Inspect `Cargo.toml` and `Cargo.lock` changes for new dependencies or cross-crate coupling.
4. Read `gh issue view <number>` when an issue number is provided to see whether the issue is `design-first` or `follows-pattern`.

## Concerns analysis

For each changed crate and module, evaluate separation of concerns explicitly:

- Does each crate stay inside its boundary in `AGENTS.md`?
  - `six86-isa` stays independent of object file formats, CLI parsing, and MS-DOS executable layout.
  - `asix86` and `ldsix86` communicate only through the in-memory object IR in `six86-obj`.
  - Beck (`H`/`T`/`M`/`D`/`R`/`E`) and Intel OMF-86 serialization stay isolated inside `six86-obj` codecs.
- Does each new module or type own one clear concern, separating parsing, domain IR, encoding or linking logic, serialization, and CLI I/O?
- Does the change keep shared concepts in one place instead of duplicating logic across modules?

## Three-bucket classification

Classify every finding into exactly one bucket. Never mix buckets.

### 1. violation (blocking)

Must be fixed before undrafting. Flag only concrete violations:
- Breaks a workspace invariant in `AGENTS.md` or a crate contract in `//!` docs.
- Mixes unrelated concerns in one module or leaks wire format, CLI, or DOS layout details across a crate boundary.
- Duplicates an existing helper, type, or parser already present in the workspace.
- Adds an unnecessary dependency in `Cargo.toml` or performs unrelated drive-by refactors outside issue scope.

### 2. new-pattern (non-blocking for agent; triggers human review)

Does not fail the agent audit by itself, but sets `New pattern introduced: yes` so the PR gets the `new-pattern` label for deep human review.

Flag as `new-pattern` when the diff introduces any of these for the first time in the repository:
- A new cross-module abstraction, trait hierarchy, or error taxonomy.
- A new IR schema, object codec architecture, assembler pass structure, or linker pipeline stage.
- A new public API convention, CLI flag convention, or test harness pattern that future PRs will copy.

### 3. advisory (non-blocking; do not churn this PR)

Potential future improvement or cleaner pattern that is not required to land this PR safely.
Keep advisory notes short and concrete so a human can decide during roadmap triage whether to open a follow-up issue.
Do not invent speculative abstractions or demand YAGNI-breaking generalizations.

## Evidence standard

Cite `path:line` for every violation, new pattern, and advisory note.
`PASS` with `New pattern introduced: no` and zero findings is a valid result.

## Output

Return only this Markdown structure:

```markdown
## Pattern Audit at <short SHA or WORKTREE>

Verdict: PASS | FAIL
New pattern introduced: yes | no

### Concerns analysis
- `<crate or module>`: <one sentence assessing concern ownership and boundary cleanliness>

### Violations (blocking)
| # | Location | Concern or invariant violated | Evidence |
| :--- | :--- | :--- | :--- |

### New patterns introduced (label: new-pattern)
| # | Location | Pattern introduced | Why human review is needed |
| :--- | :--- | :--- | :--- |

### Advisory suggestions (roadmap triage only)
- <suggestion>, `path:line`
```

Set `Verdict: FAIL` only when at least one `violation` exists.
If a section has no rows, write `None.`.
