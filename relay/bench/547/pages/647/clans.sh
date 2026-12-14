#!/usr/bin/env bash
# prints: id q,r civ land freed people
L=/d/lab/grade-647/page/L.sh
for id in $($L list clans | sed -n 's/^#\([0-9]*\) .*/\1/p'); do
  $L inspect "#$id" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const v=JSON.parse(s);console.log(`#${v.id} ${v.at.q},${v.at.r} civ=${v.civ} land=${v.land} freed=${v.freed} people=${v.state.people.toFixed(1)}`)})'
done
