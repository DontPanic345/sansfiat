#!/usr/bin/env bash
# One shard of one request, as worker.yml calls it: worker.sh REQUEST SHARD ENGINE RESULTS
# RESULTS gets meta.json, manifest.txt, baseline.log and tests.txt (the unmutated run), and the shard's
# records (records.jsonl) with cargo-mutants' logs.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
request=$(realpath "$1") shard=$2 engine=$(realpath "$3") results=$(realpath "$4")
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TERM_COLOR=never NO_COLOR=1 NEXTEST_HIDE_PROGRESS_BAR=1 RUSTUP_TOOLCHAIN=1.100.1
suite=$(jq -r .suite "$request") of=$(jq -r .of "$request") source=$(jq -r .source "$request")
cd "$engine"
head=$(git rev-parse HEAD)
[[ $head == "$source" ]] || { echo "source is $head, the request asks for $source" >&2; exit 1; }
cargo mutants --list --workspace --exclude 'core/src/data/**' > "$results/manifest.txt"
sha=$(sha256sum < "$results/manifest.txt" | cut -d' ' -f1)
jq -n --slurpfile request "$request" --arg source "$head" --argjson shard "$shard" --arg manifest "$sha" \
    --argjson mutants "$(wc -l < "$results/manifest.txt")" --arg rustc "$(rustc -V)" \
    --arg tools "$(cargo mutants --version) $(cargo nextest --version | head -1)" --arg cpu "$(nproc)" --arg run "${GITHUB_RUN_ID:-}" \
    '{request: $request[0], source: $source, shard: $shard, manifest: $manifest, mutants: $mutants, rustc: $rustc, tools: $tools, cpu: $cpu, run: $run}' \
    | tee "$results/meta.json"
cargo nextest list --workspace --run-ignored all --message-format oneline > "$results/tests.txt"
cargo nextest run --workspace --tool-config-file "relay:$here/nextest.toml" --no-fail-fast 2>&1 | tee "$results/baseline.log" | tail -3
# The records start empty, so a shard holds only what this job measured.
rm -f "$here/mutants/$suite.jsonl"
status=0
MUTANTS_OUT=$results "$here/mutants.sh" "$suite" "$shard/$of" "$engine" || status=$?
[[ ! -f $here/mutants/$suite.jsonl ]] || cp "$here/mutants/$suite.jsonl" "$results/records.jsonl"
exit "$status"
