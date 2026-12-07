#!/usr/bin/env bash
# Usage: relay/specs/559/mutants.sh LABEL SECONDS ENGINE [-- NEXTEST-ARGS...]
#
# Runs the piece's sample (mutants.py) on the engine folder ENGINE, skipping the mutants already
# in mutants/LABEL.jsonl, for at most SECONDS, then appends what finished to that file. Every
# test runs on every mutant (--no-fail-fast), so a record names every test that caught it.
# ENGINE is mutated in place while it runs and checked out clean after: give it a worktree with
# nothing uncommitted that nothing else edits, such as
# `git worktree add /tmp/main 9632c05` for main. Extra args go to `cargo nextest run`, such as
# `-E 'binary(properties)'` to ask what one file catches.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
label=$1 secs=$2 engine=$(cd "$3" && pwd)
shift 3
[ "${1:-}" = "--" ] && shift
export CARGO_PROFILE_DEV_DEBUG=0 NEXTEST_HIDE_PROGRESS_BAR=1 CARGO_TERM_COLOR=never
re=$(python3 "$here/mutants.py" pending "$label" "$engine")
if [ -z "$re" ]; then echo "every mutant of the sample is in mutants/$label.jsonl"; exit 0; fi
out=$(mktemp -d)
echo "the run's output: $out"
(cd "$engine" && cargo build --tests --workspace -q)
(cd "$engine" && timeout -s INT "$secs" cargo mutants --workspace --test-workspace true --in-place \
  --test-tool nextest --exclude 'core/src/data/**' -F "$re" --baseline skip --timeout 900 \
  --build-timeout 900 -o "$out" -- --no-fail-fast --failure-output never --success-output never "$@") || true
(cd "$engine" && git checkout -q -- .)
python3 "$here/mutants.py" record "$label" "$out"
echo "$(wc -l < "$here/mutants/$label.jsonl") mutants in mutants/$label.jsonl"
