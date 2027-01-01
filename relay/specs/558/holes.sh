#!/usr/bin/env bash
# The review's plantings: ordinary ways to write a breach that build-1 didn't plant. Each line is
# added to its file, engine/rules.sh (check.sh's first step) runs, and the file is restored.
# Rows marked `pass` are lawful lines that must not fire.
# Run from a clean engine/: `relay/specs/558/holes.sh`.
set -uo pipefail
cd "$(dirname "$0")/../../../engine"
git diff --quiet HEAD -- . || { echo "holes.sh: engine/ has uncommitted changes" >&2; exit 1; }
tmp=$(mktemp); trap 'rm -f "$tmp"' EXIT
bad=0
t() { # WANT FILE LINE
  local out got
  cp "$2" "$tmp"; printf '\n%s\n' "$3" >> "$2"
  out=$(./rules.sh 2>&1); cp "$tmp" "$2"
  got=$(printf '%s' "$out" | sed -n '1s/^rule \(4\.[0-9]\) .*/\1/p'); got=${got:-pass}
  [ "$got" = "$1" ] && v=ok || { v=MISS; bad=1; }
  printf '| %s | %s | %s | `%s` | `%s` |\n' "$v" "$1" "$got" "$2" "$3"
}
echo '| | Want | Got | File | Line |'; echo '|---|---|---|---|---|'
D=core/src/data/goods.rs J=core/src/judge_goods.rs I=core/src/inspect.rs
C=cli/src/map.rs L=web/src/lib.rs S=web/src/stage_test.rs M=www/map/layers/icon.js
t 4.1 $D 'use crate::{world::World, map};'
t 4.1 $D 'use crate::*;'
t 4.1 $D 'pub(crate) use libm::floor;'
t 4.1 $D 'fn f(x: f64) -> f64 { libm::floor(x) }'
t 4.1 $D 'fn f(w: &crate::World) {}'
t pass $D 'use crate::data::CLAN;'
t 4.2 $J 'fn f(w: &mut crate::World) {}'
t 4.2 $J 'fn f(w: &mut crate::world::World) {}'
t 4.2 $J 'fn f(w: &World) { let mut c = w.clone(); c.run(1); }'
t 4.2 $J 'fn f(w: &World) { let mut c = w.clone(); c.turn = 1; }'
t 4.2 $J 'fn f(w: &World) { let mut c = w.clone(); c.roll(1); }'
t 4.2 $I 'fn f(s: &crate::Save) { let _ = World::replay_to(s, None); }'
t pass $J 'fn f(w: &World) -> Vec<u32> { w.clans.keys().copied().collect() }'
t 4.3 $M "export { build } from '../../model.js';"
t 4.3 $M "const m = await import('../../app.js');"
t 4.3 $M 'export const f = (app) => app.sim.view();'
t 4.3 www/panel.js "const m = await import('./pkg/web.js');"
t 4.4 $C 'fn f(w: &mut World) { w.tiles[0].cost = 1.0; }'
t 4.4 $C 'fn f(w: &mut World) { w.tiles[0].stock[1] += 1.0; }'
t 4.4 $C 'fn f(w: &mut World) { w.units[0].store.insert(1, 2); }'
t 4.4 $C 'fn f(w: &mut World) { w.log.truncate(0); }'
t 4.4 $C 'fn f(w: &mut World) { w.log.extend([]); }'
t 4.4 $L 'fn f(s: &mut Sim) { s.world.tiles[0].cost = 1.0; }'
t 4.4 $S 'fn f(s: &mut Stage) { s.world_mut().turn = 1; }'
t 4.4 $L 'fn f(w: &mut World) { std::mem::take(&mut w.log); }'
t 4.4 $C 'fn f(c: Config) { let mut w = World::new(c); w.turn = 1; }'
t pass $C 'fn f(w: &World) -> bool { w.tiles[0].cost == 1.0 && w.turn <= 3 }'
t pass $C 'fn f(w: &World) { let mut v = vec![]; v.push(w.tiles[0].cost); }'
[ $bad = 0 ] && echo "all as wanted" || { echo "some missed"; exit 1; }
