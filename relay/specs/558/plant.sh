#!/usr/bin/env bash
# Plants one breach of each dependency rule in turn, runs engine/check.sh on each, and records in
# plant.md the exit code and the first `rule 4.N` line. Each planted file is copied first and
# copied back after, so nothing else in the tree is touched. Also records rules.sh on the clean
# tree, and on main's sweep files (MAIN: a0ce1fd, before World::roll), where it must fail on 4.4.
# Run from a clean tree in engine/ and docs/: `relay/specs/558/plant.sh`.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
cd "$root"
MAIN=${MAIN:-a0ce1fd}
md="$here/plant.md"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

if ! git diff --quiet HEAD -- engine docs; then
  echo "plant.sh: engine/ or docs/ has uncommitted changes; run it from a clean tree" >&2
  exit 1
fi

rows=""
verdicts_ok=1

# record NAME RULE FILE: the check's exit code and first rule line, judged against RULE.
record() {
  local name=$1 rule=$2 file=$3 log=$4 code first verdict
  code=$5
  first=$(grep -m1 '^rule 4\.' "$log" || true)
  verdict="not met"
  if [ "$code" -ne 0 ] && [[ "$first" == "rule $rule ("* ]]; then verdict="met"; else verdicts_ok=0; fi
  rows+="| $name | $rule | \`$file\` | $code | \`${first:-none}\` | $verdict |"$'\n'
}

# plant NAME RULE FILE TEXT: appends TEXT as a line to FILE, runs check.sh, restores FILE.
plant() {
  local name=$1 rule=$2 file=$3 text=$4 log code
  cp "$file" "$tmp/bak"
  printf '\n%s\n' "$text" >> "$file"
  log="$tmp/log"
  set +e; (cd engine && ./check.sh) >"$log" 2>&1; code=$?; set -e
  cp "$tmp/bak" "$file"
  record "$name" "$rule" "$file" "$log" "$code"
}

# plant_sed NAME RULE FILE EXPR: applies the sed EXPR to FILE in place, runs check.sh, restores FILE.
plant_sed() {
  local name=$1 rule=$2 file=$3 expr=$4 log code
  cp "$file" "$tmp/bak"
  sed -i "$expr" "$file"
  log="$tmp/log"
  set +e; (cd engine && ./check.sh) >"$log" 2>&1; code=$?; set -e
  cp "$tmp/bak" "$file"
  record "$name" "$rule" "$file" "$log" "$code"
}

plant "4.1 data/ names the world" 4.1 engine/core/src/data/goods.rs \
  "use crate::world::World;"
plant "4.1 data/ names another crate" 4.1 engine/core/src/data/clans.rs \
  "use libm::floor;"
plant "4.2 the judge lends the world mutably" 4.2 engine/core/src/judge_goods.rs \
  "fn f(w: &mut World) {}"
plant "4.2 inspect builds a world" 4.2 engine/core/src/inspect.rs \
  "fn g() -> World { World::new(Config::default()) }"
plant "4.3 the map names the Sim" 4.3 engine/www/map/layers/capitals.js \
  "const x = sim.view();"
plant "4.3 the map imports the model" 4.3 engine/www/map/layers/icon.js \
  "import { build } from '../../model.js';"
plant "4.3 a page file loads the wasm" 4.3 engine/www/panel.js \
  "import init from './pkg/engine.js';"
plant "4.4 a non-test cli function writes the world" 4.4 engine/cli/src/map.rs \
  "fn plant(w: &mut engine::World) { w.turn = 0; }"
plant_sed "4.4 the sweep's rng draw put back" 4.4 engine/cli/src/sweep_judge.rs \
  's/^    w\.roll(draws);$/&\n    rng::rand(\&mut w.rng);/'
plant "4.4 web draws the world's rng" 4.4 engine/web/src/lib.rs \
  "fn plant_draw(g: &mut Sim) { rng::rand(&mut g.rng); }"

# The clean tree: rules.sh passes with nothing planted.
set +e; (cd engine && ./rules.sh) >"$tmp/clean" 2>&1; clean=$?; set -e
clean_out=$(cat "$tmp/clean")
[ "$clean" -eq 0 ] || verdicts_ok=0

# main's sweep files, as on main before World::roll: rules.sh must fail on 4.4 at both lines.
cp engine/cli/src/sweep_judge.rs "$tmp/sj.bak"
cp engine/cli/src/sweep_led.rs "$tmp/sl.bak"
git show "$MAIN:engine/cli/src/sweep_judge.rs" > engine/cli/src/sweep_judge.rs
git show "$MAIN:engine/cli/src/sweep_led.rs" > engine/cli/src/sweep_led.rs
set +e; (cd engine && ./rules.sh) >"$tmp/main" 2>&1; mainc=$?; set -e
cp "$tmp/sj.bak" engine/cli/src/sweep_judge.rs
cp "$tmp/sl.bak" engine/cli/src/sweep_led.rs
main_out=$(cat "$tmp/main")
main_ok=no
if [ "$mainc" -ne 0 ] \
  && grep -q '^rule 4\.4 (.*): cli/src/sweep_judge\.rs:128: ' "$tmp/main" \
  && grep -q '^rule 4\.4 (.*): cli/src/sweep_led\.rs:139: ' "$tmp/main"; then main_ok=yes; else verdicts_ok=0; fi

clean_ok=no
[ "$clean" -eq 0 ] && clean_ok=yes

{
  echo "# #558 plant.md"
  echo
  echo "Written by \`relay/specs/558/plant.sh\` on the branch's clean tree: each row plants one breach,"
  echo "runs \`engine/check.sh\`, and restores the file. A planting is met when the check exits non-zero"
  echo "and its first \`rule 4.N\` line names the planted rule."
  echo
  echo "| Planting | Rule | File | Exit | First rule line | Verdict |"
  echo "|---|---|---|---|---|---|"
  printf '%s' "$rows"
  echo
  echo "## The clean tree"
  echo
  echo "\`engine/rules.sh\` with nothing planted: exit $clean, met: $clean_ok."
  echo
  echo '```'
  if [ -n "$clean_out" ]; then echo "$clean_out"; else echo "(no output)"; fi
  echo '```'
  echo
  echo "## main's sweep files"
  echo
  echo "\`engine/rules.sh\` with \`cli/src/sweep_judge.rs\` and \`sweep_led.rs\` as on \`$MAIN\` (before"
  echo "\`World::roll\`): exit $mainc, met: $main_ok."
  echo
  echo '```'
  echo "$main_out"
  echo '```'
} > "$md"

if git diff --quiet HEAD -- engine docs; then echo "tree restored: engine/ and docs/ clean"; else echo "tree NOT restored" >&2; exit 1; fi
echo "plant.md written: all met = $verdicts_ok"
[ "$verdicts_ok" -eq 1 ]
