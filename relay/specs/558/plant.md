# #558 plant.md

Written by `relay/specs/558/plant.sh` on the branch's clean tree: each row plants one breach,
runs `engine/check.sh`, and restores the file. A planting is met when the check exits non-zero
and its first `rule 4.N` line names the planted rule.

| Planting | Rule | File | Exit | First rule line | Verdict |
|---|---|---|---|---|---|
| 4.1 data/ names the world | 4.1 | `engine/core/src/data/goods.rs` | 1 | `rule 4.1 (data/ depends on nothing): core/src/data/goods.rs:180: use crate::world::World;` | met |
| 4.1 data/ names another crate | 4.1 | `engine/core/src/data/clans.rs` | 1 | `rule 4.1 (data/ depends on nothing): core/src/data/clans.rs:275: use libm::floor;` | met |
| 4.2 the judge lends the world mutably | 4.2 | `engine/core/src/judge_goods.rs` | 1 | `rule 4.2 (The judge and `inspect` read the world and never change it): core/src/judge_goods.rs:127: fn f(w: &mut World) {}` | met |
| 4.2 inspect builds a world | 4.2 | `engine/core/src/inspect.rs` | 1 | `rule 4.2 (The judge and `inspect` read the world and never change it): core/src/inspect.rs:193: fn g() -> World { World::new(Config::default()) }` | met |
| 4.3 the map names the Sim | 4.3 | `engine/www/map/layers/capitals.js` | 1 | `rule 4.3 (The page draws from the view model): www/map/layers/capitals.js:21: const x = sim.view();` | met |
| 4.3 the map imports the model | 4.3 | `engine/www/map/layers/icon.js` | 1 | `rule 4.3 (The page draws from the view model): www/map/layers/icon.js:13: import { build } from '../../model.js';` | met |
| 4.3 a page file loads the wasm | 4.3 | `engine/www/panel.js` | 1 | `rule 4.3 (The page draws from the view model): www/panel.js:210: import init from './pkg/engine.js';` | met |
| 4.4 a non-test cli function writes the world | 4.4 | `engine/cli/src/map.rs` | 1 | `rule 4.4 (The CLI and the page are front ends over `core`): cli/src/map.rs:63: fn plant(w: &mut engine::World) { w.turn = 0; }` | met |
| 4.4 the sweep's rng draw put back | 4.4 | `engine/cli/src/sweep_judge.rs` | 1 | `rule 4.4 (The CLI and the page are front ends over `core`): cli/src/sweep_judge.rs:127:     rng::rand(&mut w.rng);` | met |
| 4.4 web draws the world's rng | 4.4 | `engine/web/src/lib.rs` | 1 | `rule 4.4 (The CLI and the page are front ends over `core`): web/src/lib.rs:563: fn plant_draw(g: &mut Sim) { rng::rand(&mut g.rng); }` | met |

## The clean tree

`engine/rules.sh` with nothing planted: exit 0, met: yes.

```
(no output)
```

## main's sweep files

`engine/rules.sh` with `cli/src/sweep_judge.rs` and `sweep_led.rs` as on `a0ce1fd` (before
`World::roll`): exit 1, met: yes.

```
rule 4.4 (The CLI and the page are front ends over `core`): cli/src/sweep_judge.rs:128:         rng::rand(&mut w.rng);
rule 4.4 (The CLI and the page are front ends over `core`): cli/src/sweep_led.rs:139:         rng::rand(&mut w.rng);
```
