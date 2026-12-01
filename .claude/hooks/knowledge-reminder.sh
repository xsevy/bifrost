#!/bin/sh
jq -r '.tool_input.command // empty' | grep -Eq '(^|[;&|(]|then|do)[[:space:]]*git([[:space:]]+-C[[:space:]]+[^[:space:]]+)?[[:space:]]+commit' || exit 0
cd "$CLAUDE_PROJECT_DIR" || exit 0
[ -f docs/knowledge/index.md ] || exit 0
diff=$(git diff HEAD)
printf '%s\n' "$diff" | grep -Eq '^diff --git a/(docs/knowledge/|AGENTS\.md |\.claude/rules/)' && exit 0
state=$({
	pwd
	git rev-parse HEAD
	printf '%s' "$diff"
} | shasum | cut -c1-40)
dir="${TMPDIR:-/tmp}"
marker="$dir/claude-knowledge-$state"
[ -f "$marker" ] && exit 0
find "$dir" -maxdepth 1 -name 'claude-knowledge-*' -mtime +1 -delete 2>/dev/null
touch "$marker"
cat <<'JSON'
{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"Before this commit: if the work solved a non-obvious problem or settled a decision worth keeping, run the learn skill and stage its docs/knowledge/, .claude/rules/ and AGENTS.md changes. Otherwise run the same commit again."}}
JSON
