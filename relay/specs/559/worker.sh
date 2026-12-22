#!/usr/bin/env bash
# One shard of one request, as worker.yml calls it: worker.sh REQUEST SHARD ENGINE RESULTS
# The shard's identities are the manifest positions SHARD, SHARD+OF, … below the manifest's length. Each is
# measured alone and its record is copied out as it ends. No identity starts once the request's deadline has
# passed: `deadline` in minutes from this script's start, 125 by default, inside worker.yml's 150.
# RESULTS gets meta.json, manifest.txt, baseline.log and tests.txt (the unmutated run), status.json (what was
# measured, what did not start, and why), records.jsonl, and cargo-mutants' logs under run.*/.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
started=$(date +%s)
request=$(realpath "$1") shard=$2 engine=$(realpath "$3") results=$(realpath "$4")
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TERM_COLOR=never NO_COLOR=1 NEXTEST_HIDE_PROGRESS_BAR=1 RUSTUP_TOOLCHAIN=1.100.1
suite=$(jq -r .suite "$request") of=$(jq -r .of "$request") source=$(jq -r .source "$request")
deadline=$(jq -r '.deadline // 125' "$request")
[[ $deadline =~ ^[0-9]+$ ]] && (( deadline >= 1 && deadline <= 135 )) || { echo "deadline $deadline is not 1 to 135 minutes" >&2; exit 1; }
cd "$engine"
head=$(git rev-parse HEAD)
[[ $head == "$source" ]] || { echo "source is $head, the request asks for $source" >&2; exit 1; }
cargo mutants --list --workspace --exclude 'core/src/data/**' > "$results/manifest.txt"
sha=$(sha256sum < "$results/manifest.txt" | cut -d' ' -f1)
total=$(wc -l < "$results/manifest.txt")
jq -n --slurpfile request "$request" --arg source "$head" --argjson shard "$shard" --arg manifest "$sha" \
    --argjson mutants "$total" --argjson deadline "$deadline" --arg rustc "$(rustc -V)" \
    --arg tools "$(cargo mutants --version) $(cargo nextest --version | head -1)" --arg cpu "$(nproc)" --arg run "${GITHUB_RUN_ID:-}" \
    '{request: $request[0], source: $source, shard: $shard, manifest: $manifest, mutants: $mutants, deadline: $deadline, rustc: $rustc, tools: $tools, cpu: $cpu, run: $run}' \
    | tee "$results/meta.json"
positions=()
for ((p = shard; p < total; p += of)); do positions+=("$p"); done
(( ${#positions[@]} > 0 )) || { echo "shard $shard has no identities in $total" >&2; exit 1; }
cargo nextest list --workspace --run-ignored all --message-format oneline > "$results/tests.txt"
cargo nextest run --workspace --tool-config-file "relay:$here/nextest.toml" --no-fail-fast 2>&1 | tee "$results/baseline.log" | tail -3
# The records start empty, so a shard holds only what this job measured.
rm -f "$here/mutants/$suite.jsonl"
: > "$results/records.jsonl"
stopped="" fault=0 measured=0
for p in "${positions[@]}"; do
    if (( $(date +%s) - started >= deadline * 60 )); then stopped=deadline; break; fi
    if ! MUTANTS_OUT=$results "$here/mutants.sh" "$suite" "$p/$total" "$engine"; then
        fault=1 stopped=fault; break
    fi
    [[ ! -f $here/mutants/$suite.jsonl ]] || cp "$here/mutants/$suite.jsonl" "$results/records.jsonl"
    measured=$((measured + 1))
done
# printf with no arguments prints one empty line, which the select drops.
list() { printf '%s\n' "$@" | jq -R 'select(length > 0) | tonumber' | jq -s '.'; }
jq -n --arg stopped "$stopped" --argjson elapsed "$(( $(date +%s) - started ))" \
    --argjson measured "$(list "${positions[@]:0:measured}")" --argjson not_started "$(list "${positions[@]:measured}")" \
    '{stopped: (if $stopped == "" then null else $stopped end), elapsed_seconds: $elapsed, measured: $measured, not_started: $not_started}' \
    > "$results/status.json"
exit "$fault"
