# #558 What may depend on what: spec

## What it delivers

Four dependency rules, numbered in a new `## 4. What may depend on what` in
`docs/architecture.md`, and a script, `engine/check-deps.sh`, that `engine/check.sh` runs first.
Each rule is a grep (or a short awk) over the source; a breach prints
`rule 4.N (<the rule's words>): <file>:<line>: <the line>` and exits 1. It runs in a second, so
it goes first, before cargo.

## The rules, as the check reads them

- **4.1 `data/` depends on nothing.** No file under `engine/core/src/data/` names `crate::`
  other than `crate::data`, nor `super::super`; only `std`, `serde` and `super::*` (the data
  module itself). Check: grep `crate::` and `use ` lines in `core/src/data/`.
- **4.2 The judge and inspect read the world and never change it.** `core/src/judge*.rs` and
  `core/src/inspect.rs` take no `&mut World`, call no `world_mut`, and give no `.order(`,
  `.act(` or turn step. `&mut self` on the judge's own tallies is theirs, and allowed.
- **4.3 The page draws from the view model.** Nothing under `engine/www/map/` (the draw
  layers) names `sim`: it reads the model `model.js` builds from `Sim.view()`. Panels and
  screens may query `sim`'s read-only calls; only `screens/` sends `act`.
- **4.4 The CLI and the page are front ends over `core`.** `core` names neither the CLI nor the
  web crate (no `wasm_bindgen`, no `sansfiat`, no `std::process`/`println!` outside tests is
  NOT checked: printing is not a dependency). Outside `#[cfg(test)]` code, `engine/cli/src` and
  `engine/web/src` never write a `World` field: no `world_mut`, no `.insert(`/`.remove(`/
  `get_mut(` on `w.`/`world.` fields, no assignment to `w.<field>`. They change the world only
  through `World::order`, `act` and the turn step. The build sets the exact patterns and
  keeps them free of false hits on main.

## Settled

- Main was read for breaches. 4.1: data files use only `super::*` and serde. 4.2: judge files
  take `&World`; `inspect.rs:105` has `&mut w.clans.values()...` passed to an iterator helper,
  which a naive `&mut w\.` pattern would flag though it reads only: the pattern looks for
  `&mut World` and mutator calls, not `&mut` on an iterator. 4.3: no `sim.` under `www/map/`.
  4.4: `cli/src/view.rs:590` uses `world_mut` inside `#[cfg(test)]`, which is allowed;
  `cli/src/play.rs` takes `&mut World` to pass orders through, which is allowed (the rule is on
  writes, not on the borrow).
- A breach the build finds that this read missed is fixed at its root in build-1, or, if the
  fix is a module move, written up in `relay/specs/558/breaches.md` and the rule narrowed in
  the doc with its reason (D2).

## Decisions

- The rules live in a new section 4 of `docs/architecture.md`, numbered 4.1 to 4.4, so they
  don't renumber section 3's rules. The check names them `rule 4.N`.
- "The page draws from the view model" is read as the draw layers (`www/map/`) never calling
  `sim`; panels querying `sim` for a tile's or unit's detail are left alone, since moving
  them into the model is beyond a breach's fix.
- "Front ends over core" is read as: core names no front end, and front ends change the world
  only through orders, outside tests. A rule in a front end (a computed number the game
  uses) isn't greppable and isn't checked.
- The check is a bash script, `engine/check-deps.sh`, not a Rust test: it reads JS and Rust
  alike and runs in a second.

## Shape

Henry Ford, as the piece says. Everything is settled except the exact grep patterns, which the
checks prove: one `ford` build writes the script, the doc section and the plants. One build
fits: about 3 files, 150 lines.

## Left to the build

The exact patterns, proved by `check.sh` passing on main and each plant failing.

## Play

None (the piece's `Play:` is none): nothing changes in the game.
