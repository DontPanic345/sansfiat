#!/bin/bash
# Runs live.mjs commands from stdin, a line each, and prints only the lines that changed since the last command.
#   relay/specs/552/live.sh DIR <<< $'end 1\nbutton Gift +1'      (DIR is the --dir the page was started with)
cd "$(dirname "$0")/../../../engine" || exit 1
d=$1; last="$d/last.txt"; touch "$last"
while IFS= read -r line; do
  [ -z "$line" ] && continue
  echo "\$ $line"
  eval "timeout 90 node www/play/live.mjs ${line/\#/\\#} --dir $d" > "$d/now.txt"
  grep -vxFf "$last" "$d/now.txt" | cut -c1-700
  # A query prints only its answer: the view it is compared with stays the last one.
  grep -q '^turn ' "$d/now.txt" && cp "$d/now.txt" "$last"
done
exit 0
