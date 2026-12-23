#!/usr/bin/env bash
# List this repo's worktrees that are finished, and with --yes remove them and their branches.
# Finished: merged into origin/main, no changes, no ignored files except target/, not moved in the
# last 2 days, and no process working in it. Everything else stays, with the reason.
# Usage: scripts/worktree-prune.sh [--yes]
set -euo pipefail
case ${1:-} in '' | --yes) ;; *) echo "usage: $0 [--yes]" >&2; exit 2 ;; esac
main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
cd "$main"
git fetch --quiet origin main

# Prints why a worktree must stay, or nothing.
reason() {
  local dir=$1 status
  [ -d "$dir" ] || { echo "folder is missing (git worktree prune)"; return; }
  git merge-base --is-ancestor "$(git -C "$dir" rev-parse HEAD)" origin/main || { echo "not merged"; return; }
  # Ignored files go with the folder too, so anything but the build folder counts.
  status=$(git -C "$dir" status --porcelain --ignored | grep -v '^!! target/$' || true)
  [ -z "$status" ] || { echo "has files: $(head -1 <<<"$status")"; return; }
  # The HEAD log moves when a worktree is made, committed to or switched.
  [ -z "$(find "$(git -C "$dir" rev-parse --absolute-git-dir)/logs/HEAD" -mtime -2 2>/dev/null)" ] || { echo "used in the last 2 days"; return; }
  if [ -d /proc/self ]; then
    if readlink /proc/[0-9]*/cwd 2>/dev/null | grep -qE "^$dir(/|\$)"; then echo "a process works in it"; fi
  elif lsof -a -d cwd -Fn 2>/dev/null | grep -qE "^n$dir(/|\$)"; then
    echo "a process works in it"
  fi
}

while IFS= read -r dir; do
  [ "$dir" != "$main" ] || continue
  why=$(reason "$dir")
  if [ -n "$why" ]; then
    echo "keep    $dir: $why"
    continue
  fi
  size=$(du -sh "$dir" | cut -f1)
  if [ "${1:-}" != --yes ]; then
    echo "remove  $dir ($size)"
    continue
  fi
  branch=$(git -C "$dir" symbolic-ref --quiet --short HEAD || true)
  # No --force: git checks for changes once more.
  if git worktree remove "$dir"; then
    if [ -n "$branch" ]; then git branch --quiet -D "$branch"; fi
    echo "removed $dir ($size)"
  fi
done < <(git worktree list --porcelain | sed -n 's/^worktree //p')
if [ "${1:-}" != --yes ]; then echo "Nothing was removed. Run with --yes to remove."; fi
