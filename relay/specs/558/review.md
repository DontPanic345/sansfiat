# #558 review

The branch is reviewed on `main` at 4b32547 (#549 merged in). `rules.sh` passes there.

## Judge

Same. No sweep was run: the one engine change is `World::roll`, the same draws in the same place,
and the digest pins in `cargo test` are unmoved.

## What the review found and fixed

Reading the patterns against the goal, thirteen ordinary breaches passed build-1's script:

- 4.1: a grouped or glob import, `use crate::{world::World, map};`, `use crate::*;`.
- 4.2: a qualified type, `&mut crate::World`; a write to a copy of the world.
- 4.4: any write through an index, `w.tiles[0].cost = 1.0`, `w.units[0].store.insert(..)`;
  `truncate`, `extend` and the like; `stage.world_mut().turn = 1`.

`rules.sh` now catches each, still with no allow-list, and `docs/architecture.md` §4 says so. The
doc also left out that `web` doesn't name `sansfiat`, which the script checked already.

## Plantings (`holes.sh`), on the fixed script

| | Want | Got | File | Line |
|---|---|---|---|---|
| ok | 4.1 | 4.1 | `core/src/data/goods.rs` | `use crate::{world::World, map};` |
| ok | 4.1 | 4.1 | `core/src/data/goods.rs` | `use crate::*;` |
| ok | 4.1 | 4.1 | `core/src/data/goods.rs` | `pub(crate) use libm::floor;` |
| ok | 4.1 | 4.1 | `core/src/data/goods.rs` | `fn f(x: f64) -> f64 { libm::floor(x) }` |
| ok | 4.1 | 4.1 | `core/src/data/goods.rs` | `fn f(w: &crate::World) {}` |
| ok | pass | pass | `core/src/data/goods.rs` | `use crate::data::CLAN;` |
| ok | 4.2 | 4.2 | `core/src/judge_goods.rs` | `fn f(w: &mut crate::World) {}` |
| ok | 4.2 | 4.2 | `core/src/judge_goods.rs` | `fn f(w: &mut crate::world::World) {}` |
| ok | 4.2 | 4.2 | `core/src/judge_goods.rs` | `fn f(w: &World) { let mut c = w.clone(); c.run(1); }` |
| ok | 4.2 | 4.2 | `core/src/judge_goods.rs` | `fn f(w: &World) { let mut c = w.clone(); c.turn = 1; }` |
| ok | 4.2 | 4.2 | `core/src/judge_goods.rs` | `fn f(w: &World) { let mut c = w.clone(); c.roll(1); }` |
| ok | 4.2 | 4.2 | `core/src/inspect.rs` | `fn f(s: &crate::Save) { let _ = World::replay_to(s, None); }` |
| ok | pass | pass | `core/src/judge_goods.rs` | `fn f(w: &World) -> Vec<u32> { w.clans.keys().copied().collect() }` |
| ok | 4.3 | 4.3 | `www/map/layers/icon.js` | `export { build } from '../../model.js';` |
| ok | 4.3 | 4.3 | `www/map/layers/icon.js` | `const m = await import('../../app.js');` |
| ok | 4.3 | 4.3 | `www/map/layers/icon.js` | `export const f = (app) => app.sim.view();` |
| ok | 4.3 | 4.3 | `www/panel.js` | `const m = await import('./pkg/web.js');` |
| ok | 4.4 | 4.4 | `cli/src/map.rs` | `fn f(w: &mut World) { w.tiles[0].cost = 1.0; }` |
| ok | 4.4 | 4.4 | `cli/src/map.rs` | `fn f(w: &mut World) { w.tiles[0].stock[1] += 1.0; }` |
| ok | 4.4 | 4.4 | `cli/src/map.rs` | `fn f(w: &mut World) { w.units[0].store.insert(1, 2); }` |
| ok | 4.4 | 4.4 | `cli/src/map.rs` | `fn f(w: &mut World) { w.log.truncate(0); }` |
| ok | 4.4 | 4.4 | `cli/src/map.rs` | `fn f(w: &mut World) { w.log.extend([]); }` |
| ok | 4.4 | 4.4 | `web/src/lib.rs` | `fn f(s: &mut Sim) { s.world.tiles[0].cost = 1.0; }` |
| ok | 4.4 | 4.4 | `web/src/stage_test.rs` | `fn f(s: &mut Stage) { s.world_mut().turn = 1; }` |
| ok | 4.4 | 4.4 | `web/src/lib.rs` | `fn f(w: &mut World) { std::mem::take(&mut w.log); }` |
| ok | 4.4 | 4.4 | `cli/src/map.rs` | `fn f(c: Config) { let mut w = World::new(c); w.turn = 1; }` |
| ok | pass | pass | `cli/src/map.rs` | `fn f(w: &World) -> bool { w.tiles[0].cost == 1.0 && w.turn <= 3 }` |
| ok | pass | pass | `cli/src/map.rs` | `fn f(w: &World) { let mut v = vec![]; v.push(w.tiles[0].cost); }` |
all as wanted

`plant.sh` was run again after the fix: all ten of its plantings are met (`plant.md`).

## Known limits

- A world held under a name other than `w` or `world` can be written unseen in a front end.
- 4.1 doesn't see an unlisted foreign crate named only in an inline path.
- `//` inside a string hides the rest of its line.
- The panels' calls to the `Sim` are in rule 4.3's words and not checked.
