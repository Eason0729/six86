#!/usr/bin/env python3
"""Validate a semantic commit message.

Usage:
  python3 check_commit_msg.py MSG_FILE     # e.g. as a commit-msg hook
  echo "feat: add x" | python3 check_commit_msg.py

Exit 0 if valid (warnings may still print), 1 on errors.
Override allowed types with env COMMIT_TYPES="feat,fix,...".
Skip product names in the code-name warning with env COMMIT_ALLOW_WORDS="SiX86,...".
"""
import os
import re
import sys

DEFAULT_TYPES = "feat,fix,docs,style,refactor,test,chore,build,ci,perf,revert"
TYPES = [t.strip() for t in os.environ.get("COMMIT_TYPES", DEFAULT_TYPES).split(",") if t.strip()]
HEADER = re.compile(r"^(?P<type>[a-z]+)(\((?P<scope>[a-z0-9_./-]+)\))?(?P<bang>!)?: (?P<subject>.+)$")
PAST_TENSE = re.compile(r"^(added|fixed|removed|updated|changed|created|deleted|implemented|refactored|renamed|moved)\b", re.I)
THIRD_PERSON = re.compile(r"^(adds|fixes|removes|updates|changes|creates|deletes|implements|renames|moves)\b", re.I)
GERUND = re.compile(r"^[a-z]+ing\b", re.I)
ISSUE_NUMBER = re.compile(r"(?<![\w&/])#\d+\b")
ISSUE_FOOTER = re.compile(r"^(Refs|Fixes|Closes|Resolves)\b", re.I)
LABEL = re.compile(r"^(Rejected|Note|Why|Reason|Because)\s*:", re.I)
VERIFICATION = re.compile(r"\b(tests? pass(es)?|no tests? asserts?|(is|are|was|were) verified|verified that)\b", re.I)
# Backticks, paths (a::b), snake_case, SCREAMING_CASE, camelCase, CamelCase, file names, quoted strings.
CODE = re.compile(
    r"`[^`]+`|\b\w+::\w+|\b[a-z][a-z0-9]*_[a-z0-9_]+\b|\b[A-Z][A-Z0-9]*_[A-Z0-9_]+\b"
    r"|\b[a-z]+[A-Z]\w*\b|\b[A-Z][a-z0-9]+[A-Z]\w*\b|\b[\w-]+\.(php|rs|py|ts|js|vue|go|sql|ya?ml|json|toml)\b"
    r"|\"[^\"]{12,}\""
)
ALLOW_WORDS = {w.strip() for w in os.environ.get("COMMIT_ALLOW_WORDS", "").split(",") if w.strip()}


def main() -> int:
    raw = open(sys.argv[1], encoding="utf-8").read() if len(sys.argv) > 1 else sys.stdin.read()
    lines = [l for l in raw.splitlines() if not l.startswith("#")]
    while lines and not lines[0].strip():
        lines.pop(0)
    if not lines:
        print("ERROR: empty commit message")
        return 1

    header = lines[0]
    if header.startswith(("Merge ", "Revert \"", "fixup! ", "squash! ", "amend! ")):
        return 0

    errors, warnings = [], []
    m = HEADER.match(header)
    if not m:
        errors.append(f"header must be '<type>(<scope>): <subject>', got: {header!r}")
    else:
        t, subj = m["type"], m["subject"]
        if t not in TYPES:
            errors.append(f"unknown type '{t}'; allowed: {', '.join(TYPES)}")
        if subj[0].isupper() and not subj.split()[0].isupper():
            warnings.append("start the subject lowercase")
        if subj.endswith("."):
            errors.append("no trailing period in the subject")
        first = subj.split()[0]
        if PAST_TENSE.match(first) or THIRD_PERSON.match(first) or (GERUND.match(first) and first.lower() not in {"bring", "string", "ring"}):
            warnings.append(f"use imperative present tense ('add', not '{first}')")
    if ISSUE_NUMBER.search(header):
        warnings.append("no issue number in the header; the MR links the workitem")
    if len(header) > 72:
        errors.append(f"header is {len(header)} chars; keep it <= 72 (ideally <= 50)")
    elif len(header) > 50:
        warnings.append(f"header is {len(header)} chars; aim for <= 50")

    if len(lines) > 1 and lines[1].strip():
        errors.append("leave a blank line between header and body")
    for i, l in enumerate(lines[2:], start=3):
        if len(l) > 72 and not re.match(r"^\s*(https?://|\S+:\s*https?://)", l):
            warnings.append(f"line {i} is {len(l)} chars; wrap body at 72")
            break
    for i, l in enumerate(lines[2:], start=3):
        if ISSUE_FOOTER.match(l):
            warnings.append(f"line {i}: no issue footer; the MR links the workitem")
        elif ISSUE_NUMBER.search(l):
            warnings.append(f"line {i}: no issue number; the MR links the workitem")
        if LABEL.match(l):
            warnings.append(f"line {i}: no labels; a reason or rejected approach goes to a code comment or the MR description")
        if VERIFICATION.search(l):
            warnings.append(f"line {i}: no verification claims; CI covers them")
        code = [c for c in dict.fromkeys(x.group(0) for x in CODE.finditer(l)) if c.strip("`") not in ALLOW_WORDS]
        if code and not l.startswith("BREAKING CHANGE"):
            warnings.append(f"line {i} names code ({', '.join(code)}); state the effect in domain words, "
                            "unless the subject and the diff do not show that name")
    if m and m["bang"] is None and any(l.startswith("BREAKING CHANGE") for l in lines):
        warnings.append("BREAKING CHANGE footer present; consider '!' in the header too")

    for w in warnings:
        print(f"warning: {w}")
    for e in errors:
        print(f"ERROR: {e}")
    if not errors and not warnings:
        print("ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
