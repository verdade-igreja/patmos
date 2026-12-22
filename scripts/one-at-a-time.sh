#!/usr/bin/env bash
# Run a command while no other worktree of this repo runs one. Two test runs on one machine hang
# each other. check.sh uses this; use it for a bare `cargo test` too.
# Usage: scripts/one-at-a-time.sh <command> [args]
set -euo pipefail
[ $# -gt 0 ] || { echo "usage: $0 <command> [args]" >&2; exit 2; }
# Already inside the lock: check.sh called through this script, or a nested call.
if [ -n "${PATMOS_LOCK_HELD:-}" ]; then exec "$@"; fi

lock="$(cd "$(dirname "$0")" && git rev-parse --path-format=absolute --git-common-dir)/patmos-tests.lock"
told=""
# A directory, because macOS has no flock. The pid file tells a live owner from a dead one.
until mkdir "$lock" 2>/dev/null; do
  owner=$(cat "$lock/pid" 2>/dev/null || true)
  if [ -n "$owner" ] && ! kill -0 "$owner" 2>/dev/null; then
    # Rename first: of several waiters only one wins, and none deletes a new owner's lock.
    if mv "$lock" "$lock.dead.$$" 2>/dev/null; then rm -rf "$lock.dead.$$"; fi
    continue
  fi
  if [ -z "$told" ]; then
    echo "waiting for the test run of pid ${owner:-?} ($(cat "$lock/where" 2>/dev/null || echo unknown))" >&2
    told=1
  fi
  sleep 2
done
trap 'rm -rf "$lock"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
echo $$ > "$lock/pid"
pwd > "$lock/where"
PATMOS_LOCK_HELD=1 "$@"
