#!/bin/sh
# Runs a heavy command once no other worktree of this repository runs one, on half the cores and with a low
# priority:
#
#     scripts/queued.sh cargo test -p oi-core
#
# CARGO_BUILD_JOBS and RUST_TEST_THREADS win over the half when they are set.
set -eu

if [ $# -eq 0 ]; then
  echo "usage: scripts/queued.sh <command...>" >&2
  exit 64
fi
# A queued command that queues another one would wait for itself.
if [ -n "${OI_QUEUED:-}" ]; then
  exec "$@"
fi
export OI_QUEUED=1

half=$((($(getconf _NPROCESSORS_ONLN) + 1) / 2))
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$half}"
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-$half}"

# All worktrees share this folder.
lock="$(git rev-parse --path-format=absolute --git-common-dir)/queued.lock"
if command -v lockf >/dev/null; then # macOS
  exec lockf -k "$lock" nice -n 10 "$@"
elif command -v flock >/dev/null; then # Linux
  exec flock "$lock" nice -n 10 "$@"
fi
echo "queued.sh: neither lockf nor flock is here" >&2
exit 69
