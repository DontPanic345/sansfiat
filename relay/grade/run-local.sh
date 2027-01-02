#!/usr/bin/env bash
# The grade workflow's jobs, run in order on this machine and timed, for when a run can't start on GitHub:
#   BENCH=N relay/grade/run-local.sh HEAD PATCH|- DECOY|- ROOT
# Writes ROOT/out/<folder>/ as the workflow's results job would (results.json, results.md, shots/), the parts under
# ROOT/parts/<folder>/part-*, and ROOT/times/<folder>.tsv (one `job start end` line per job, in seconds).
set -uo pipefail
HEAD=$1; PATCH=${2:--}; DECOY=${3:--}; ROOT=$(mkdir -p "$4" && cd "$4" && pwd)
[ "$PATCH" = - ] && PATCH=""; [ "$DECOY" = - ] && DECOY=none
repo=$(git rev-parse --show-toplevel); cd "$repo"
bench=${BENCH:?set BENCH to the benchmark number}; benchdir="$repo/relay/bench/$bench/grade"
sha=$(git rev-parse "$HEAD^{commit}")
folder=$(git rev-parse --short=7 "$sha"); [ -z "$PATCH" ] || folder="$folder-$(basename "$PATCH" .diff)"; [ "$DECOY" = none ] || folder="$folder-$DECOY"
[ -n "${SUFFIX:-}" ] && folder="$folder$SUFFIX"
work="$ROOT/work/$folder"; parts="$ROOT/parts/$folder"; times="$ROOT/times/$folder.tsv"
rm -rf "$work" "$parts" "$times"; mkdir -p "$work" "$parts" "$ROOT/times" "$ROOT/target"
git worktree add -q --detach "$work/head" "$sha"
ln -s "$ROOT/target" "$work/head/engine/target"
job() { local n=$1; shift; local s=$(date +%s); "$@"; local rc=$?; printf '%s\t%s\t%s\t%s\n' "$n" "$s" "$(date +%s)" "$rc" >> "$times"; return 0; }
g() { node "$repo/relay/grade/grade.mjs" "$@"; }
build() { g prepare --head "$work/head" --patch "${PATCH:+$repo/$PATCH}" --decoy "$DECOY" && (cd "$work/head/engine" && ./build-web.sh && cp core/src/stage.rs "$work/stage.rs" && g small-sweep --head "$work/head" && cargo build --release -p sansfiat; rc=$?; cp "$work/stage.rs" core/src/stage.rs; exit $rc); }
job build build
job rules g rules --bench "$benchdir" --engine "$work/head/engine" --out "$parts/part-rules"
job page g page --bench "$benchdir" --engine "$work/head/engine" --out "$parts/part-page"
job puzzles g puzzles --bench "$benchdir" --engine "$work/head/engine" --out "$parts/part-puzzles"
# NO_SWEEP=1 (the default for random and rush on a patched head, whose P12 is not read) plays only the text view (P7t, P8t).
[ -n "$PATCH" ] && { [ "$DECOY" = random ] || [ "$DECOY" = rush ]; } && NO_SWEEP=1
job cli g cli --bench "$benchdir" --engine "$work/head/engine" --out "$parts/part-cli" ${NO_SWEEP:+--only P7t,P8t}
rm -f "$parts/part-cli/sweep.json"
job matches g matches --bench "$benchdir" --engine "$work/head/engine" --head "$sha" --out "$parts/part-matches"
rm -rf "$parts"/part-matches/*/ "$parts/part-matches/rival.jsonl" 2>/dev/null
node -e '
const fs=require("fs");const [t,out]=process.argv.slice(1);
const jobs=fs.readFileSync(t,"utf8").trim().split("\n").map(l=>l.split("\t")).map(([name,s,e,rc])=>({name,started_at:new Date(s*1000).toISOString(),completed_at:new Date(e*1000).toISOString(),conclusion:rc==="0"?"success":"failure"}));
fs.writeFileSync(out,JSON.stringify({jobs}));' "$times" "$ROOT/times/$folder.json"
g results --bench "$benchdir" --parts "$parts" --jobs "$ROOT/times/$folder.json" --head "$sha" --patch "$PATCH" --decoy "$DECOY" --models false --run "run locally (relay/grade/run-local.sh)" --out "$ROOT/out/$folder" > /dev/null
git worktree remove --force "$work/head"
echo "$folder done"
