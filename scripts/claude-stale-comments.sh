#!/usr/bin/env bash
# Claude Code hook (.claude/settings.json): hands Claude the comments whose
# code it just changed without them (scripts/stale-comments.py), to review
# at once. Each warning comes once: the ones already shown are kept in
# .git/claude-stale-comments-seen.
#
# - PostToolUse (Edit|Write): the edited file, right after the edit.
# - Stop: every uncommitted file, for what was edited by other means.
#
# Exit 2 hands the list to Claude (after an edit as feedback, at a stop as a
# reason to go on). A stop that is already going on because of a hook
# (stop_hook_active) is never blocked again.
set -uo pipefail
cd "$(dirname "$0")/.."

input="$(cat)"
seen="$(git rev-parse --git-dir)/claude-stale-comments-seen"

if printf '%s' "$input" | grep -q '"stop_hook_active"[[:space:]]*:[[:space:]]*true'; then
  exit 0
fi

file="$(printf '%s' "$input" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("tool_input", {}).get("file_path", ""))' 2>/dev/null)"
if [ -n "$file" ]; then
  output="$(./scripts/stale-comments.py --seen "$seen" --only "$file")"
else
  output="$(./scripts/stale-comments.py --seen "$seen")"
fi

if [ -z "$output" ]; then
  exit 0
fi

printf '%s\nCheck each against the code (CLAUDE.md, "Comments"): fix the comment when it no longer tells the truth; leave it when it still does.\n' "$output" >&2
exit 2
