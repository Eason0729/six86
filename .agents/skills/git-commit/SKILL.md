---
name: git-commit
description: "Plan, split, and write git commits that are small, self-contained, and use semantic commit messages (type(scope): subject — types feat/fix/docs/style/refactor/test/chore, plus build/ci/perf/revert). Use this skill whenever the user asks to commit, stage, write or fix a commit message, review a diff before committing, split a large change into several commits, prepare a PR or changelist, clean up history with rebase/squash, or asks \"what should my commit message be\" — even if they don't say \"semantic\" or \"conventional commits\". Also use it proactively whenever you are about to run `git commit` yourself while coding."
---

# Git commit

## 1. Read before writing

Read `../technical-writing/SKILL.md` and `../technical-writing/documentation.md` before you write a message. Every body sentence and every comment in the diff follows them.

```bash
git status -sb             # "ahead N" = N commits not pushed yet
git diff --stat; git diff --cached --stat
git diff; git diff --cached
git log --oneline -15
```

If `commitlint.config.*`, `.gitmessage`, `CONTRIBUTING.md` or a `commit-msg` hook sets a header format (type, scope, issue number), use that format. Otherwise use this skill's. Do not copy the style of earlier commits: earlier agents wrote many of them, and they break the rules below.

Before you amend, rebase, squash or reset an existing commit, propose the change and wait for the user's answer. Never rewrite a pushed commit without the user's explicit approval.

## 2. Decide the commit boundary

A commit passes every check:

1. The commit makes one change. An "and" that joins two symbols of that change is correct ("add encode_modrm and encode_disp to six86-isa"). An "and" that joins two unrelated changes means split.
2. A refactor (rename, move, extract) and a behaviour change are in separate commits, the refactor first.
3. A behaviour change and its tests are in the same commit.
4. The test suite passes at this commit. Run it.
5. A new function or endpoint lands with at least one caller.
6. `scripts/diff_size.sh` reports under 400 changed lines, not counting whole-file deletions. Over 400: split, or tell the user why the change cannot be split.
7. Formatting of unrelated files and dependency bumps are in commits of their own.

To split, read `references/splitting.md`.

## 3. Write the header

`<type>(<scope>): <subject>`. Types are in `references/types.md`.

- `<scope>`: a scope `git log` already uses, or none.
- `<subject>`: imperative ("add", not "added"/"adds"), lowercase, no trailing period.
- No issue number (`#33`). The pull request links the issue.
- `<subject>` names the change concretely, not "add symbol lookup support".
  - If the commit adds a symbol that callers or deployers look up by name (a setting, a command, an endpoint, a public function), name that symbol: "add ObjectModule::find_symbol".
  - Otherwise, state the change in domain words: "extract the relative jump range check".
- Whole header 50 characters or fewer; 72 at most.

## 4. Write the body

Leave the body empty when the subject says everything.

Write only sentences that state a result the diff does not show:

| Result | Example |
|---|---|
| A measured result | "Unit line coverage goes from 69.82% to 72.13%." |
| A user-visible behaviour the work found and kept | "Absolute modules keep origin 0x0110 when linked alone." |
| A change outside the diff when this lands | "Existing object fixtures must be regenerated with the new header." |
| A commit this one depends on | "Needs a1b2c3d, which adds the `Relocation` type." |

Keep these out of the body:

- A code name that the subject or the diff already shows: an identifier, a field, a setting key, an environment variable, a file name or an error string. If the subject names a new setting, the body does not mention that setting again.
- The places where a rule applies, such as a list of commands. State the rule once.
- The obvious consequence of the subject.
- The reason, cost, rejected approach, edge case or race. Put it in a code comment next to the code, or in the pull request description.
- What the commit does not do. A sentence about work not done, with its reason, is a rejected approach.
- The cause or mechanism behind a result, from a tool or from our own code. State the result only.
- A claim that something is verified, checked or tested ("tests pass", "no test asserts …"). CI covers it. If a verification is unintuitive, put it in a code comment at the code that relies on it.
- What a docblock or code comment in the diff already says.
- How the tests are written, or which cases they cover.
- How a tool, CI job, metric or framework works.
- Labels such as "Rejected:", "Note:" or "Why:".

Failures from real commits:

| Wrote | Failure | Instead |
|---|---|---|
| "Add `encode_modrm` and use it in `ADD` and `SUB`." | Repeats the function name that the diff shows. | Delete. |
| "Store the entry offset in `HeaderRecord::entry_addr`" / "Add `--format` (`SIX86_OBJ_FORMAT`)" | Repeats the field, flag, and environment variable that the diff shows. | Delete. |
| "Deploy needs the access token that OAuth sends." | The reader must read past the noun to the end of the clause to learn which token. | "Deploy needs the OAuth access token." |
| "Reject invalid registers in `ADD`, `SUB`, `AND`, and `OR`." | Lists where a rule applies. | Delete. |
| "Rejected: two-level caching … It could store stale offsets …" | A rejected approach under an invented label. | Move to the pull request description. |
| "Invalid opcodes are not cached. A cache would save only failed lookups." | States what the commit does not do, and why. | Delete. |
| "emu2 ignores the MZ header checksum, … so …" | Explains the tool limitation behind a result. | "MZ executables emit a zero header checksum." |
| "The linker keeps duplicate weak symbols, since Pass 1 ignores duplicates." | Gives the cause after the result. | "The linker keeps duplicate weak symbols." |
| "No test asserts the timestamp." / "X is unique, so the output is the same." | Claims a verification. | Delete. |
| "The new tests call each pass directly without CLI parsing." | Describes how the tests are written; the diff shows it. | Delete. |

Wrap body lines at 72 columns.

## 5. Write the footer

- Do not add an issue footer (`Refs`, `Fixes`, `Closes`). The pull request links the issue.
- Breaking change: `!` before the colon in the header, and `BREAKING CHANGE: <what callers must change>`.
- Attribution lines the session requires, last.

## 6. Check the draft, then commit

Write the message to a file and check it:

- [ ] `python3 scripts/check_commit_msg.py <file>` exits 0 and prints no warning you have not resolved. For each "names code" warning, delete the name, or keep it only if the subject and the diff do not show it.
- [ ] No body sentence repeats a code name that the subject or the diff shows.
- [ ] List the comments that the commit adds or changes: `git diff --cached -U0 | grep -E '^\+\s*(///|//!|//|#|/\*\*|\*)'`. Check each comment against `../technical-writing/documentation.md`. Delete a comment that fails the deletion test there.
- [ ] Each body sentence states a result from the table in section 4.
- [ ] No sentence answers "why" or "what if". Move each such sentence to a code comment or the pull request description.
- [ ] No sentence states what the commit does not do.
- [ ] No sentence claims that something is verified, checked or tested.
- [ ] No sentence repeats a docblock or code comment in the diff.
- [ ] No sentence explains a tool, CI job, metric, framework, or how the tests are written.
- [ ] No issue number and no issue footer.

Then `git commit -F <file>`, and show the user `git log --oneline -n <count>`. Do not push.

## Examples

```
test(isa): add unit tests for ModR/M encoding

Unit line coverage goes from 69.82% to 72.13%.

Register indirect operands default to zero displacement when omitted.
```

```
refactor: extract the relative jump range check
```

```
perf: reuse one symbol buffer across pass 1 lines
```
