# #559 build-1: the properties (clay)

You write `engine/core/tests/properties.rs`: five property tests over random seeds, sizes and
order sequences. The kilns after you cull example tests that these properties stand in for, so
the properties must be strong, fast and readable. Read `spec.md` first: its decisions 1–3 are
yours to keep.

## The properties (decided by the piece)

1. **No panic.** No sequence of actions, legal or not, panics the engine.
2. **A save replays to the same digest.** `World::replay(&w.save())` gives `stats::digest` equal
   to `w`'s, at the end of a case and at a turn in its middle.
3. **Food and people are neither made nor lost outside the rules.** Run each step of
   `world::TURN` one at a time (`(step.run)(&mut w)`), with the world's total food and total
   people read before and after each. A step whose rule only moves things keeps each total
   exactly, within a relative 1e-9. A step that makes or uses things moves each only the way
   its rule says. Write the table (step, food, people, why) in `relay/specs/559/properties.md`,
   from reading each step's code. Where a step both makes and uses, say so and check the bound
   you can: no step may take more than the world had. Total food counts every store, pack, lot,
   clan's food and field that holds food; find them in `stats.rs` and `inspect.rs`, which
   already walk the world. People count clans' people and units' people.
4. **No store goes negative.** After every step, every food and good amount the world holds is
   finite and `>= 0`: stores, packs, lots, clans' goods, fields.
5. **`validate` refuses whatever `act` would break.** For a random action (an `EndTurn`, a
   `ChooseCiv`, an `Order` with a random unit and target, or a `SetKeep` or `SetGift` with a
   random amount, including negative, NaN and infinite), one of two things holds:
   - `validate` is `Ok`: then `act` is `Ok`, and properties 3 and 4 hold after it.
   - `validate` is `Err`: then `act` is `Err`, and the world's digest is unchanged.
   Draw most actions from what's legal: units the civ owns, tiles in reach. Draw some from
   what's not: another civ's unit, a gone unit, a tile off the map, a mountain, an order after
   the end. `engine/web/src/lib.rs` and `cli/src/view.rs` list what a player can press.

## How

- One file, under 600 lines, using `core/tests/common/` where it helps. No new crate: the
  case generator is a small seeded PRNG in the file (splitmix or the like), and each case's
  seed comes from a fixed base plus its index.
- A failing case's message prints its seed, size and the actions so far: that's the repro.
- Sizes: the small map in most cases, medium and large in a few. Pregames are slow
  (`timing-main.md`: a large pregame test takes about 5 s). Cut a case's turns rather than its
  variety. Cases must cover both before and after the pick, armies out, and the game over
  (`validate` refuses orders there).
- Time: the whole file runs in under 30 s of test time on the runner, under
  `cargo nextest run -p engine -E 'binary(properties)'`. Read `PROPERTY_CASES` from the
  environment to widen a run by hand. Run it once wide (ten times the cases) and record the
  time and result in `properties.md`.
- **Prove each property can fail.** Plant a break in the engine for each one, run the property,
  see it fail, then revert. For example: let `validate` pass a `SetKeep` of `-1`; spoil a store
  twice; add a person in a moving step; skip a field in `save`. Record each planted break and
  the failure message in `properties.md`. Commit none of them.
- **Where a property finds the engine really breaking a promise**, fix the root in `core/src/`
  with a test beside the fix. Then bump `SAVE_VERSION` and the pins if the digest moves, run
  `sansfiat sweep --judge`, and give the parting turn and the scores in `properties.md`. Record
  each fix as a decision. If a fix is more than an edge, a guard or a clamp, stop and record it
  as an idea for the owner instead. The piece's job is tests.
- **List the example tests the properties stand in for**: the replay tests, the conservation
  asserts, the "never negative" checks, and the `validate` refusals that are one case each of
  property 5. Write the list in `properties.md`, a row a test (file, test, which property
  holds it, and anything the test checks that the property doesn't). build-5 culls from it.
  Don't delete them yourself.

## Done

- `core/tests/properties.rs` passes, within its time, under `check.sh`'s clippy and fmt.
- `properties.md` holds the table of steps and directions, the planted breaks, the wide run
  and the stand-in list.
- `engine/AGENTS.md`'s `core/tests/` row names `properties.rs` in a few words. The file is at
  its 8 KB budget, so trim something first.
- `engine/check.sh` passes once, before you finish.
