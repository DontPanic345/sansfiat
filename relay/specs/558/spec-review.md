# #558 spec-review

Run on main at 9ef4073 (spec-pick's commit; the engine is main's), by rough grep/awk of each rule:

| Rule | Hits on main |
|---|---|
| 4.1 | none. Path roots in `data/`: `self::`, `super::` (from submodules, to `data/mod.rs`), `serde::`, and the submodule names after `self::` (`civs`, `clans`, `game`, `goods`, `land`, `map`, `units`), which are also crate module names. |
| 4.2 | only `inspect.rs:105`–`107` (`&mut w.clans.values()…`) under a bare `&mut w\b`; none of `mut World`, `World::new`, `World::replay`, `.act(`, `.order(`, `.run(`, `rng::rand(`. No `#[cfg(test)]` in any judge file or `inspect.rs`. |
| 4.3 | `pkg/` only in `www/main.js` (and not in `index.html`); no identifier `sim` on a code line in `www/map/`; `www/map/` imports only from itself and `www/assets/placeholders.js`. |
| 4.4 | crates point one way (core: serde, libm, serde_json; cli and web: engine). World writes outside tests: only `sweep_judge.rs:128` and `sweep_led.rs:139`. `rng::` only in those two files. `self.lead.orders(&mut self.world)` (web) lends the world to core. `web/src/stage_test.rs` is no test and has no write. First `#[cfg(test)]` in each cli file opens its `mod tests`. |

CI runs `engine/check.sh` whole (`.github/workflows/ci.yml:43`), so `rules.sh` inside it is in CI.

Changes: 4.3 adds the map's import bound; 4.4 adds "no `rng::rand(`" in a front end; the brief
warns of the 4.1 path-root trap and the web cases; build-1's step 5 said `rules.sh` passes on
main's tree, which is wrong before the `roll` move: plant.md now records it failing there on 4.4.
Two plantings added (a map import of `model.js`, a renamed rng draw in web). D1 joined onto one line.
