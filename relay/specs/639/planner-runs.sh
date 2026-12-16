#!/bin/bash
# The runs behind planner.md: `planner-runs.sh OUTDIR` (about two minutes; needs engine/target/release/sansfiat).
#   led_*   a civ of small 2 and small 6 led by the planner (Auto) for 120 turns, three arms: the planner as it is,
#           --yield (no civ defends a home) and --easel (no civ chooses clan homes: the easel's planner).
#   fork_*  a close front by the player's own orders: the led civ is idle and raises warriors one a turn and marches
#           one army to a rival's clan home (--press PEOPLE:TILE); the other civs are the planner's, in the three arms.
set -e
bin="$(dirname "$0")/../../../engine/target/release/sansfiat"
out=${1:?an output directory}
mkdir -p "$out"
for seed in 2 6; do for civ in 1 2 3; do for arm in "" "--yield" "--easel"; do
  "$bin" sweep --trace-reach --size small --seed $seed --civ $civ --control piece $arm --turns 120 --sample 40 \
    --out "$out/led_s${seed}c${civ}${arm}.jsonl" > /dev/null 2>&1 &
done; done; done; wait
for arm in "" "--yield" "--easel"; do
  for t in 378 379; do "$bin" sweep --trace-reach --size small --seed 2 --civ 3 --control idle --press 3:$t $arm --watch 233,282 \
    --turns 60 --sample 100 --out "$out/fork_s2_t${t}${arm}.jsonl" > /dev/null 2>&1 & done
  for t in 405 499 377; do "$bin" sweep --trace-reach --size small --seed 6 --civ 2 --control idle --press 6:$t $arm --watch 95,375,206 \
    --turns 60 --sample 100 --out "$out/fork_s6_t${t}${arm}.jsonl" > /dev/null 2>&1 & done
done; wait
ls "$out" | wc -l
