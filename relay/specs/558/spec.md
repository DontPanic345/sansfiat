# #558 What may depend on what: spec

## What the piece delivers

Four dependency rules, numbered in a new section of `docs/architecture.md`, and a check script,
`engine/rules.sh`, that `engine/check.sh` runs first. A change that breaks a rule fails
`check.sh` in a second or two, and the message names the rule by number and words, the file and
the line:

```
rule 4.1 (data/ depends on nothing): core/src/data/goods.rs:5: use crate::world::World;
```

The game does not change. The one breach on main is fixed at its root in `core`, digest-safe.

## Shape: Henry Ford

The piece's `Shape:` line holds. Every rule is listed, the breaches on main are found (below),
and the check is grep over named files: one `ford` build with an exact done. Nothing is left
for a canvas.

## The rules (settled)

Section `## 4. What may depend on what` in `docs/architecture.md`, after `## 3. Rules that
hold`. Each rule is a sentence and the exact thing `rules.sh` checks:

**4.1 `data/` depends on nothing.** A file in `engine/core/src/data/` names nothing of the
crate outside `data/`: no `crate::` path other than `crate::data`, no `super::super` (and no
`super::` in `data/mod.rs`), and of other crates only `std`, `core` and `serde`. The data's own
submodules share names with the crate's (`civs`, `clans`, `map`, `units`…): `pub use
self::civs::*` in `data/mod.rs` is data naming data, so a path root is judged after `self::`.

**4.2 The judge and `inspect` read the world and never change it.** `core/src/judge*.rs` and
`core/src/inspect.rs` take the world as `&World`: none has `mut World`, `&mut w)`/`&mut w,`
(the world itself lent mutably), `World::new`, `World::replay`, or calls `.act(`, `.order(`,
`.run(` or `rng::rand(`. `&mut w.clans.values()…` at `inspect.rs:105`–`107` lends an iterator
over the world to a helper and only reads, so the pattern must not match `&mut w.` followed by
an iterator chain; a naive `&mut w\b` fires there on main.

**4.3 The page draws from the view model.** Only `www/main.js` loads the wasm: no other page
file (`www/**/*.js`, not the Node tooling `*.mjs`) names `pkg/`. The map (`www/map/**`) draws
from the model and the layout and never calls the `Sim`: no code line there names `sim`
(lowercase identifier; comments that cite `Sim.layout()` are prose and are skipped), and it
imports only from `www/map/` and `www/assets/`, so it can't reach the `Sim` through
`main.js`, `app.js` or the panels under another name. The panels
call the `Sim` only for orders and per-selection queries, as `www/model.js` says: that half is
written in the rule and not checked, since a grep can't tell a query from a draw.

**4.4 The CLI and the page are front ends over `core`.** `core/Cargo.toml` names neither
`sansfiat` nor `web`; `cli/Cargo.toml` doesn't name `web` and `web/Cargo.toml` doesn't name
`sansfiat`. Outside tests (`cli/tests/`, and a file's lines from `#[cfg(test)]` on), a file in
`cli/src/` or `web/src/` never writes a world's state: no `&mut w.`/`&mut world.`, no
assignment to `w.<field>`/`world.<field>`/`self.world.<field>`, no `get_mut`, `insert`,
`remove`, `push` or `clear` on one, and no `rng::rand(` at all: the world's rng is the only
rng, so a front end that draws is drawing the world's, whatever it names the world. It changes a world only through core's functions (`act`,
`order`, `run`, `World::new`, `World::replay`, and the like).

## The breach on main, and its fix

Found by reading main at a0ce1fd:

- 4.1: none. Every data file uses `super::*` and `serde` only.
- 4.2: none. Every judge file and `inspect.rs` takes `&World`; `World` has no interior
  mutability.
- 4.3: none. `www/map/` names no `sim`; only `main.js` of the page's `.js` imports `pkg/`
  (`check*.mjs` and `play/fields.mjs` are Node tooling, outside the rule).
- 4.4: **one**. `cli/src/sweep_judge.rs:128` and `cli/src/sweep_led.rs:139` roll the world's rng
  directly (`rng::rand(&mut w.rng)`), the null perturbation's extra draws. The root fix moves it
  into core: `World::roll(&mut self, draws: u32)` in `core/src/world.rs`, doc'd as the sweep's
  null perturbation that a save does not replay; both sweeps call it. The same draws in the
  same place, so every digest and every sweep number is unchanged.
- The test in `cli/src/view.rs` that sets a staged world's tiles and stores sits under
  `#[cfg(test)]`, outside the rule: a test builds its world as it needs.

## Decisions the piece left open

- The rules are numbered `4.1`–`4.4` in a new section 4, not appended to section 3's list,
  so "rule 4.N" is one name the doc and the message share.
- "Depends on nothing" allows `std`, `core` and `serde`: the data derives `Serialize` for
  `Config`, and serde is a crate, not part of the game.
- "Read the world and never change it" is checked by the type: `&World` everywhere, and none of
  the calls that make or play a world.
- "The page draws from the view model" is checked for the map and the wasm load; the panels'
  per-selection queries stay allowed, as `www/model.js` already says.
- "Front ends over core" means: the crates point one way, and a front end writes no world
  state outside a test. The sweep's rng draws are a world change, so they move to core.
- The check is a bash script beside `check.sh`, `engine/rules.sh`, run first so a breach fails
  in seconds before cargo runs. A grep can be fooled by a determined writer; it catches the
  breach a session makes by accident, which is what the piece asks.
- Spec-review: the map's imports are held to `www/map/` and `www/assets/`, and a front end
  calls no `rng::rand(` at all. Both hold on main; they close the ways round a name-based
  grep (the `Sim` reached through another module, the world's rng drawn under another name).
- `engine/AGENTS.md` stands at 8179 of its 8192 bytes, so it doesn't grow: the rules live in
  `docs/architecture.md`, and `check.sh`'s comment points there.

## Unsettled

Nothing. The build owns the exact grep patterns and proves them by planting a breach of each
rule (`relay/specs/558/plant.md`).

## Play and review

`Play:` is none: the piece changes no game. The review runs `relay/specs/558/plant.sh` once
and reads `plant.md`; CI's `check.sh` passing on the branch shows the rules hold on main's code.
No sweep is needed; the digest pins in `cargo test` prove the `roll` move changed nothing.

## Ideas taken

None. The open ideas are about raising, won clans, starving armies and a mutants workflow;
none is within this goal.
