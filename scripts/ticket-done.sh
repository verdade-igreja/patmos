#!/usr/bin/env bash
# Mark a local ticket done from any worktree. Tickets (.scratch/) are git-ignored and live only in
# the main checkout. Usage: scripts/ticket-done.sh <issue-number>   e.g. 15
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: $0 <issue-number>" >&2; exit 2; }
main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
f=$(ls "$main"/.scratch/*/issues/"$(printf %02d "$1")"-*.md 2>/dev/null | head -1)
[ -n "$f" ] || { echo "no ticket $1 under $main/.scratch" >&2; exit 1; }
sed -i.bak 's/^Status: .*/Status: done/' "$f" && rm -f "$f.bak"
echo "marked done: $f"
