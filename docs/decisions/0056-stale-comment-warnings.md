# 0056 — Warnings for comments left behind

- **Status:** accepted
- **Date:** 2026-12-05

## Context

Comments go stale when their code changes and they do not; no Rust or
TypeScript tool catches it (rustdoc catches only broken links, doctests only
examples). Reading the whole codebase for them does not scale. The author
asked for a warning to review, not a rule that fails the build, and for
Claude to check each warning the moment it shows.

## Decision

- `scripts/stale-comments.py` compares the working tree with a base (`HEAD`
  by default) and lists every comment whose code changed while it did not.
  What a comment covers is read from indentation: the line under it and
  everything deeper, so a function's doc covers its body. A block longer
  than 60 lines counts only its first line. Module docs and comments at the
  end of a line are left out, and a changed comment inside a block does not
  make the block's own comment suspect.
- Claude Code hooks run it after every Edit/Write (that file) and at the end
  of a task (every uncommitted file). Each warning comes once, until the
  comment or its code changes again (`.git/claude-stale-comments-seen`).
- `make check` prints the list without failing; `make stale-comments
  BASE=…` reviews a branch.

## Consequences

- Some warnings are false alarms (a change that keeps the comment true);
  they are read and left.
- Edits made through the shell are caught only at the end of the task.
