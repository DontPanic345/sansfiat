#!/usr/bin/env bash
# Usage: mutants.sh LABEL SHARD ENGINE [-- NEXTEST-ARGS...]
# Use a clean, detached worktree. A shard i/N visits indices i, i+N, ... in the manifest.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
label=$1 shard=$2 engine=$(cd "$3" && pwd)
shift 3
[[ ${1:-} != -- ]] || shift
cd "$engine"
if git symbolic-ref -q HEAD >/dev/null || [[ -n $(git status --porcelain --untracked-files=all) ]]; then
    echo 'Use a clean detached worktree for the mutation run.' >&2
    exit 1
fi
export CARGO_PROFILE_DEV_DEBUG=0 NEXTEST_HIDE_PROGRESS_BAR=1 CARGO_TERM_COLOR=never NO_COLOR=1
args=(--workspace --exclude 'core/src/data/**' --shard "$shard" --sharding round-robin)
out=$(mktemp -d "${MUTANTS_OUT:-/tmp}/run.XXXXXX")
echo "Mutation logs: $out"
cargo mutants --list "${args[@]}" > "$out/expected"
# With no failure output the nextest summary still names every failing binary and test.
status=0
cargo mutants "${args[@]}" --test-workspace true --in-place --test-tool nextest \
    --baseline skip --timeout 600 --build-timeout 600 -o "$out" \
    -- --tool-config-file "relay:$here/nextest.toml" --no-fail-fast --failure-output never --success-output never "$@" || status=$?
python3 "$here/mutants.py" record "$label" "$out"
# cargo-mutants reports missed mutants and timeouts with exit codes 2 and 3.
case $status in 0|2|3) ;; *) exit "$status";; esac
python3 - "$out" <<'PY'
import json, pathlib, sys
d = pathlib.Path(sys.argv[1])
out = json.loads((d / "mutants.out/outcomes.json").read_text())
names = [m["scenario"]["Mutant"]["name"] for m in out["outcomes"] if isinstance(m["scenario"], dict)]
if sorted(names) != sorted((d / "expected").read_text().splitlines()):
    sys.exit("Shard outcomes differ from its manifest")
PY
git diff --exit-code --quiet
