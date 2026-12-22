#!/usr/bin/env bash
# Land the current branch on main: refuse if main is red, merge the latest main, run check.sh,
# push one merge commit, verify. Run it from the branch's worktree; it removes nothing.
# Usage: scripts/land.sh [--fixes-ci] "<summary for the merge commit>"
# --fixes-ci: this branch repairs the red CI.
set -euo pipefail
cd "$(dirname "$0")/.."
die() { echo "land: $*" >&2; exit 1; }

fixes_ci=""
if [ "${1:-}" = --fixes-ci ]; then fixes_ci=1; shift; fi
if [ $# -ne 1 ] || [ -z "$1" ] || [ "${1#-}" != "$1" ]; then
  echo "usage: $0 [--fixes-ci] \"<summary>\"" >&2
  exit 2
fi
summary=$1

branch=$(git symbolic-ref --quiet --short HEAD) || die "not on a branch"
[ "$branch" != main ] || die "run it from a branch, not main"
[ -z "$(git status --porcelain)" ] || die "commit your changes first"
git fetch --quiet origin main
if git merge-base --is-ancestor HEAD origin/main; then die "nothing to land"; fi

# The last run of a workflow on main that passed or failed. Cancelled and running ones say nothing.
verdict() {
  gh run list --branch main --workflow "$1" --limit 20 --json conclusion,url \
    --jq 'map(select(.conclusion == "success" or .conclusion == "failure"))[0] | "\(.conclusion) \(.url)"'
}
ci=$(verdict ci.yml) || die "cannot read the CI state of main"
case $ci in
  success*) ;;
  *) [ -n "$fixes_ci" ] || die "CI on main is not green ($ci). Fix that first, or pass --fixes-ci if this branch does." ;;
esac
# Only a warning: GitHub also reports a missing Mac runner as a failure.
mac=$(verdict macos.yml) || mac="unknown"
case $mac in success*) ;; *) echo "land: macOS on main: $mac" >&2 ;; esac

trailer=$(git log -1 --no-merges --format='%(trailers:key=Co-Authored-By)')
git merge --quiet -m "Merge main into $branch" ${trailer:+-m "$trailer"} origin/main || die "resolve the merge with main, commit, and run this again"
base=$(git rev-parse origin/main)
scripts/check.sh
[ -z "$(git status --porcelain)" ] || die "the checks changed files; commit them and run this again"

# The branch already holds main, so its tree is the merged tree.
merge=$(git commit-tree 'HEAD^{tree}' -p "$base" -p HEAD -m "Merge $branch: $summary" ${trailer:+-m "$trailer"})
git push --quiet origin "$merge:refs/heads/main" || die "push refused; main is unchanged. If it moved, run this again"
git fetch --quiet origin main
git merge-base --is-ancestor "$merge" origin/main || die "the push did not land"
echo "landed: $(git log -1 --format='%h %s' "$merge")"
echo "now watch its CI: gh run list --commit $merge"
