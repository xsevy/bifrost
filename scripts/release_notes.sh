#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
notes=$(awk -v heading="## [$1]" '
	index($0, heading) == 1 { found = 1; next }
	found && /^## / { exit }
	found
' "$root/CHANGELOG.md")

if [ -z "$(printf '%s' "$notes" | tr -d '[:space:]')" ]; then
	echo "CHANGELOG.md has no notes under ## [$1]" >&2
	exit 1
fi
printf '%s\n' "$notes"
