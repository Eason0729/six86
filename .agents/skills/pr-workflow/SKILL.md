---
name: pr-workflow
description: >-
  Run the local pull request workflow for six86: implement an issue on a branch,
  pass local checks, run fresh-context correctness, pattern, and doc auditors,
  manage draft PR labels with gh, and undraft only after audits pass. Use before
  opening, updating, or undrafting any pull request in this repository.
---

# Pull request workflow

Run all implementation and audit steps locally using your own agent session.
GitHub hosts issues, labels, draft pull requests, and deterministic checks only.

## 1. Check issue triage before coding

Read the target GitHub issue with `gh issue view <number>`.

- If the issue has the `design-first` label, stop before editing production files.
- Agree with the user on core types, module boundaries, invariants, and one minimal working example first.
- Filter every design question through the three-tier decision rule in `.agents/skills/issue-writing/SKILL.md`: omit Tier 1 trivial choices, cite implementer precedent with a recommendation for Tier 2 choices, and present Tier 3 choices neutrally without a recommendation. Never propose dropping spec requirements or valid inputs to simplify internal types.
- If the issue has the `follows-pattern` label or has no design label, proceed to implementation.

Work on a dedicated feature branch. Never commit directly to `main` for PR work.

## 2. Implement and pass local checks

Implement only the scope of the issue.
Run `just check` and fix all formatting, Clippy, test, and rustdoc failures before running auditors.

If the diff changes fewer than 30 lines and edits no Rust source or `Cargo.toml` files, skip step 3 and go to step 4.

## 3. Run code auditors in parallel

The author of a change cannot audit it reliably.
Start two independent subagents with no conversation history, one for correctness and one for patterns.

Use the adapter for your current coding agent:

| Coding agent | Fresh-context subagent call |
| :--- | :--- |
| Claude Code | `Agent` tool with `subagent_type: "general-purpose"` and no fork |
| Codex | `spawn_agent` with `fork_turns: "none"` |
| Antigravity | `invoke_subagent` with `TypeName: "self"` and `Model: "inherit"` |
| Other agents with subagents | A subagent that receives no parent conversation history |
| Agents without subagents | Do not self-audit. Print the exact brief below and ask the user to run it in a new session. |

Pass only these three lines as the brief for each auditor:

```text
Read .agents/skills/pr-workflow/auditors/<auditor>.md and follow it.
Base: main | Head: <short SHA or WORKTREE> | Issue: #<number or none>
Worktree: <absolute path of this repository>
```

Use `correctness` for the first subagent and `pattern` for the second subagent.
Add no summary, no hint, and no list of checks you already ran.
Extra context anchors the auditor on your assumptions.

### Fix loop and escalation

- Fix every blocking finding from `correctness` and every `violation` from `pattern`, then re-run `just check`.
- Start fresh auditor subagents for each re-audit. Never reuse an earlier auditor.
- Stop after at most 2 audit-fix rounds.
- If blocking findings remain after 2 rounds, push the branch, open or keep a Draft PR, add the `needs-human-escalation` label, and report the unresolved findings to the user.
- If you intentionally dismiss or defer a finding, keep the auditor's original wording and add your reason under `Dismissed or Deferred Audit Notes` in the PR description. Never drop or soften an auditor finding.
- Do not refactor this PR for non-blocking `advisory` suggestions from `pattern`. Record useful ones in the PR notes for roadmap triage.

## 4. Commit and open or update the Draft PR

Follow `.agents/skills/git-commit/SKILL.md` to split and write semantic commits.
Push the feature branch to `origin`.

Open a Draft PR using `.github/PULL_REQUEST_TEMPLATE.md`, or update the existing Draft PR:

```bash
gh pr create --draft --title "<concise title>" --body-file <path-in-target>
```

Keep temporary PR body files inside `target/`, never `/tmp`.

Start every PR description and PR comment that an agent posts with this callout, replacing `<agent>` with the coding agent name (for example, `Claude Code`, `Codex`, or `Antigravity`) and `<github-username>` with the login from `gh api user --jq .login`:

```markdown
> [!TIP]
> <agent> is acting on behalf of @<github-username>.
```

If the `pattern` auditor reported `New pattern introduced: yes`, label the PR:

```bash
gh pr edit <number> --add-label "new-pattern"
```

## 5. Run the doc auditor against final HEAD

After the Draft PR exists and all commits are pushed, start one fresh zero-history subagent for the doc auditor.
Pass only these three lines:

```text
Read .agents/skills/pr-workflow/auditors/doc.md and follow it.
Base: main | Head: <short HEAD SHA> | PR: <full PR URL>
Worktree: <absolute path of this repository>
```

- Fix every `falsified` PR claim, commit-message failure, and failing docblock or comment.
- If you amend commits or edit the PR description, push if needed and start a new `doc` auditor against the new `HEAD`.
- Do not undraft the PR while a blocking doc finding remains unless the user explicitly approves keeping it.

## 6. Record audit receipts and undraft

Confirm that no code changed after the final `correctness` and `pattern` pass.
If fixing a `doc` finding changed any code file, re-run `just check`, `correctness`, and `pattern` before undrafting.
Update the `Audit Summary` table in the PR description with the final audited short `HEAD` SHA, each auditor verdict, and `new-pattern: yes` or `no`.
Verify `just check` passed on that exact `HEAD`.

Undraft the PR only when all three auditors pass and no blocking issue remains:

```bash
gh pr ready <number>
```

Then present a concise summary to the user with the PR URL, the `new-pattern` status, and any dismissed or advisory notes.
