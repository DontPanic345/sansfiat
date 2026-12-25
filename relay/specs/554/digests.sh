#!/usr/bin/env bash
# Build 4's parity check, after specs/340/digests.sh: the last digest of each retro map at turn 400, with every civ on
# the AI, with the scripted lead (--lead) and the state digest (--state). Usage: digests.sh BINARY [EXTRA_FLAGS]
# (EXTRA_FLAGS, e.g. "--no-trade", is passed to every run). Diff two runs' output to compare them.
set -euo pipefail
B=$1
X=${2:-}
for m in "small 2" "small 3" "small 6" "small 9" "medium 8" "medium 9" "large 8"; do
  set -- $m
  size=$1
  seed=$2
  for f in "" "--lead" "--state"; do
    echo "$size $seed ${f:-ai}: $("$B" digest --size "$size" --seed "$seed" --turns 400 $f $X | tail -1)"
  done
done
