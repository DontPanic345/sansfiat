#!/usr/bin/env bash
# #549's proof that no rule moved: the last digest of each retro map at turn 400, with every civ on
# the AI, with the scripted lead (--lead), and as the state digest (--state): 21 lines. Run from
# engine/ after `cargo build --release` (or pass the binary); diff against digests-main.txt.
set -euo pipefail
B=${1:-target/release/sansfiat}
for m in "small 2" "small 3" "small 6" "small 9" "medium 8" "medium 9" "large 8"; do
  set -- $m
  for f in "" "--lead" "--state"; do
    echo "$1 $2 ${f:-ai}: $($B digest --size $1 --seed $2 --turns 400 $f | tail -1)"
  done
done
