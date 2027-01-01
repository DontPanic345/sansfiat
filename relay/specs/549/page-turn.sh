#!/usr/bin/env bash
# #549's page reading of the turn on large 8: opens the page in ENGINE (default: this repo's engine/, after
# ./build-web.sh), watches all three civs from the pick and times `end 20` three times. Prints a line a run.
# The control is main's engine dir built the same way: page-turn.sh /tmp/m/engine.
set -euo pipefail
E=${1:-$(cd "$(dirname "$0")/../../../engine" && pwd)}
D=$(mktemp -d)
cd "$E"
(node www/play/live.mjs start '?size=large&seed=8&run=1' --dir "$D" > "$D/start.log" 2>&1 &)
sleep 5
until node www/play/live.mjs look --dir "$D" 2>/dev/null | head -1 | grep -q "Pre-game over"; do sleep 3; done
node www/play/live.mjs lead watch --dir "$D" | head -1
for i in 1 2 3; do
  s=$(date +%s.%N); node www/play/live.mjs end 20 --dir "$D" | head -1; e=$(date +%s.%N)
  echo "run $i: 20 turns in $(echo "$e - $s" | bc) s"
done
node www/play/live.mjs stop --dir "$D" > /dev/null
