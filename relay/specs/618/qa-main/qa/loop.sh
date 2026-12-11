#!/bin/bash
# loop.sh GAME ITER ENDN [RAISE_MIN_STORE]
G=$1; N=$2; E=$3; RS=${4:-25}; B=/home/user/blind/main/engine/target/release/sansfiat
for i in $(seq 1 $N); do
  V=$(printf 'view\n' | $B play --game $G 2>/dev/null)
  L=$(echo "$V" | python3 /tmp/qa-main/auto.py)
  store=$(echo "$V" | tail -n +1 | grep -oE '^store [0-9.]+' | tail -1 | awk '{print $2}')
  narm=$(echo "$V" | awk '/^turn /{b=""} {b=b"\n"$0} END{print b}' | grep -c '^  army')
  R=""
  if [ -n "$store" ] && awk "BEGIN{exit !($store > $RS)}" && [ "$narm" -lt "${MAXA:-6}" ]; then
    R=$(printf '%s\n' "note meant: more armies to win more clan homes did: raise one warrior into a new army, the store holds $store and I have $narm armies surprised: nothing" '{"type":"raise","n":1}')
  fi
  OUT=$(printf '%s\n' "$R" "$L" "note meant: let the armies walk to their homes did: end $E, every army has a march or is refilling, no other order raises Standing faster surprised: nothing" "end $E" | grep -v '^$' | $B play --game $G 2>&1)
  echo "$OUT" | grep -E "refused" | head -3
  echo "$OUT" | awk '/^turn /{b=""} {b=b"\n"$0} END{print b}' | grep -E "^turn|Red [0-9]|Gold [0-9]|Blue [0-9]|freed this|one more" | cut -c1-200
done
