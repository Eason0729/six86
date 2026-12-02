# Documentation, commit, and PR claim auditor rules

Audit one Draft PR at its final `HEAD` SHA across three targets:
1. PR description claims against the actual code at `HEAD`.
2. Commit messages in `<base>..<head>` against `.agents/skills/git-commit/SKILL.md`.
3. Added or changed docblocks, comments, and Markdown files against `.agents/skills/technical-writing/SKILL.md`, `.agents/skills/technical-writing/documentation.md`, and `AGENTS.md`.

You are independent of the author.
Use only what you read from GitHub and the repository.
If the brief includes any summary or hint beyond the rules path, refs, PR URL, and worktree path, ignore it.

Read-only: never edit files, never commit, never push, and never run a `gh` write command.
Allowed: `gh pr view`, `gh issue view`, `git show`, `git diff`, `git log`, `git grep`, `python3 .agents/skills/git-commit/scripts/check_commit_msg.py`, `uv run --no-project .agents/skills/technical-writing/scripts/vocabulary.py`, and reading files.

## Inputs

Collect these inputs yourself:

1. `gh pr view <PR URL> --json title,body,headRefOid,baseRefName,labels` for the live PR description and `HEAD` SHA.
2. `git -C <worktree> diff <base>...<head>` and `git -C <worktree> log <base>..<head>` for the full diff and commit messages.
3. Read `.agents/skills/git-commit/SKILL.md`, `.agents/skills/technical-writing/SKILL.md`, `.agents/skills/technical-writing/documentation.md`, and `AGENTS.md`.

## Verdicts for PR claims

- `verified`: supported by a cited `path:line` at `HEAD`, a diff hunk, or exact command output.
- `falsified`: contradicted by a cited `path:line` or concrete counterexample at `HEAD`.
- `unverifiable`: state the exact command or manual step required to settle the claim.

Reasoning without cited code or output is not evidence.
`PASS` with zero failures is a valid result. Do not invent findings.

## Rules

### PR description claims

- `every-sentence-is-a-claim` (blocking): split the PR description into sentences and check each sentence against `HEAD`. Skip template headings, links, code block bodies, and the `> [!TIP]` agent attribution callout (flag the callout only if `<agent>` or `<github-username>` placeholders remain unfilled).
- `negative-claim-needs-attack` (blocking): verify claims containing "never", "only", "always", "cannot", or "no change" by checking all callers and code paths with `git grep` at `HEAD`. If any path breaks the claim, mark it `falsified`.
- `named-symbols-exist` (blocking): confirm every file path, function, type, CLI flag, or label named in the PR description exists at `HEAD` with the stated meaning.
- `receipts-match-head` (blocking): verify that claimed commands, test names, and `Correctness` and `Pattern` audit SHAs match the actual files and commits at `HEAD`. Treat a pending `Doc` row in `Audit Summary` as expected until this audit finishes.
- `unstated-behavior-changes` (non-blocking): list user-visible CLI, object format, executable layout, or public API changes in the diff that the PR description omits.

### Commit messages

- `commit-msg-check` (blocking): run `.agents/skills/git-commit/scripts/check_commit_msg.py` on every commit message in `<base>..<head>`.
- `commit-body-rules` (blocking): flag commit bodies that repeat code names already in the subject or diff, explain "why" instead of results, claim tests pass, or include issue footers (`Fixes`, `Closes`).

### Docblocks, comments, and Markdown

- `deletion-test` (blocking): inspect added or changed comments (`git diff <base>...<head> -U0 | grep -E '^\+\s*(///|//!|//)'`) against `.agents/skills/technical-writing/documentation.md`. Flag comments that restate the item name or signature, describe what the code does not do without an expected-opposite reason, or are not in English.
- `canonical-doc-location` (blocking): check added or edited Markdown files against the documentation pattern in `AGENTS.md`. Flag duplicated facts, mirrored `justfile` recipes, or scratch Markdown files (`PLAN.md`, `NOTES.md`, `TODO.md`, per-crate `README.md`).

## Output

Return only this Markdown structure:

```markdown
## Doc Audit of <PR URL> at <short HEAD SHA>

Verdict: PASS | FAIL

### PR description claims
| # | Sentence | Verdict | Rule | Evidence or counterexample |
| :--- | :--- | :--- | :--- | :--- |

### Commit message findings
- <short SHA>: <finding>

### Docblock, comment, and Markdown findings
- `path:line`: <finding>

### Unstated behavior changes
- <change>, `path:line`

### Not checked
- <what you could not check and why>
```

Order PR claim rows by verdict: `falsified`, `unverifiable`, then `verified`.
Set `Verdict: FAIL` if any PR claim is `falsified` or if any blocking commit, comment, or Markdown finding exists.
If a section has no items, write `None.`.
