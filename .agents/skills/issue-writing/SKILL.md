---
name: issue-writing
description: >-
  Draft, split, and triage GitHub issues for six86 using top-down structure,
  plain technical wording, compatibility-first constraints, and a three-tier
  decision filter. Use whenever creating, splitting, or revising roadmap issues.
---

# Issue writing

Write each GitHub issue so a human can read it top-down in one pass and an agent can execute it without guessing scope or dropping requirements.

## 1. Read canonical sources first

Read `AGENTS.md`, `docs/spec.md`, the `//!` docs of each affected crate, and `.agents/skills/technical-writing/SKILL.md` before drafting.

Check existing milestones and open issues with `gh issue list` to avoid overlapping scope or broken dependency numbers.

## 2. Order sections top-down

State the concrete deliverable first and open design decisions last:

```markdown
## What to build

<One or two plain sentences naming the crate and exact behavior.>

## Done when

- [ ] <Observable output, test, or verification check.>
- [ ] `just check` passes.

## Constraints

- Depends on #<number> (omit if none).
- <Hard invariants from `AGENTS.md` or `docs/spec.md`, plus compatibility rules.>

## Decisions before coding (`design-first`)

<Include this section only on `design-first` issues that have Tier 2 or Tier 3 decisions.>
```

## 3. Filter decisions with three tiers

Before putting a question in `Decisions before coding` or raising a design question with the maintainer, classify it into one of three tiers:

1. Common practice and clearly required (trivial): Do not ask and do not list it as a decision. Apply the standard choice directly, and record it under `Constraints` only if an implementer could otherwise get it wrong.
2. Not universal, but most implementers make the same choice: List the decision, state what most implementers choose, and recommend one approach.
3. No established precedent (rare): List the options and trade-offs neutrally with no recommendation so the human decides.

Never list these three items as design decisions:

- Scope already set by the issue split: state the exact scope in `What to build`.
- Concerns belonging to another crate: for example, assembly text syntax belongs in `asix86`, not `six86-isa`.
- Dropping spec requirements or valid inputs to simplify an internal type: when the course specification marks details TBA, stay compatible with standard 16-bit 8086 and Beck formats, and isolate TBA mappings behind one table or module.

## 4. Triage label and size

- Apply `follows-pattern` when the issue reuses an established codebase pattern.
- Apply `design-first` when the issue introduces a new crate API, IR, codec, pass structure, or cross-crate boundary.
- Size each issue for one reviewable pull request (under about 400 changed lines). Split larger work by crate or milestone step.

## 5. Check prose and Markdown before publishing

- Use plain technical terms and avoid jargon that collides with language terms (for example, never write "vertical slice" in a Rust repository; name the concrete minimal behavior instead).
- Separate distinct paragraphs and multi-sentence list items (such as `Decisions before coding` entries) with a blank line (double line break) because GitHub Markdown treats a single line break as a soft break.
- Scan the draft issue body with `uv run --no-project .agents/skills/technical-writing/scripts/vocabulary.py scan --text-file <path-in-target>`.
- Keep temporary issue body files inside `target/`, never `/tmp`.
- Publish or update with `gh issue create` or `gh issue edit`.
