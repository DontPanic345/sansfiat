#!/bin/bash
# QA #547: every civ of the retro maps led idle for N turns (default 100); prints which capitals fell, and when, by whom.
# Usage: idle_falls.sh BINARY OUTDIR [N]
B=$1; O=$2; N=${3:-100}; mkdir -p $O
for m in "small 2 3" "small 3 3" "small 6 3" "small 9 3" "medium 8 3" "medium 9 3" "large 8 3"; do
  set -- $m
  for k in 1 2 3; do
    G=$O/idle-$1-$2-$k.json; rm -f $G $O/idle-$1-$2-$k.lines.jsonl
    $B play --game $G --seed $2 --size $1 --civ $k >/dev/null 2>&1
    printf 'end %s\n' $N | $B play --game $G >/dev/null 2>&1
    falls=$($B inspect $G --list civs --compact | python3 -c "
import json,sys,subprocess
d=json.load(sys.stdin); out=[]
for r in d['rows']:
    s=json.loads(subprocess.run(['$B','inspect','$G','#%d'%r['id'],'--compact'],capture_output=True,text=True).stdout)['state']
    if s.get('fallen'): out.append('%s fell %d to %d'%(r['name'],s['fallen'][0],s['fallen'][1]))
print('; '.join(out) or 'none')")
    echo "$1 $2 led civ $k: $falls"
  done
done
