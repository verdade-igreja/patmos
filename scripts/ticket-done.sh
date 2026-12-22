#!/usr/bin/env bash
# Mark a local ticket done from any worktree. Tickets (.scratch/) are git-ignored and live only in
# the main checkout. Usage: scripts/ticket-done.sh <folder>/<number> [note]
# e.g. smooth-picture/3 "merged as 1a2b3c4". A bare number works when only one ticket has it.
set -euo pipefail
if [ $# -lt 1 ] || [ $# -gt 2 ]; then echo "usage: $0 <folder>/<number> [note]" >&2; exit 2; fi
main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
folder='*'
case $1 in */*) folder=${1%/*} ;; esac
number=${1##*/}
case $number in '' | *[!0-9]*) echo "not a ticket number: $number" >&2; exit 2 ;; esac
number=$(printf %02d "$((10#$number))")
found=$(compgen -G "$main/.scratch/$folder/issues/$number-*.md" || true
        compgen -G "$main/.scratch/$folder/$number-*.md" || true)
[ -n "$found" ] || { echo "no ticket $1 under $main/.scratch" >&2; exit 1; }
if [ "$(wc -l <<<"$found")" -gt 1 ]; then
  printf 'more than one ticket %s; name its folder:\n%s\n' "$1" "$found" >&2
  exit 1
fi
grep -qE '^(\*\*)?Status:' "$found" || { echo "no status line in $found" >&2; exit 1; }
STATUS="done${2:+ ($2)}" perl -pi -e 's/^(\*\*Status:\*\*|Status:).*/$1 $ENV{STATUS}/' "$found"
echo "marked done: $found"
