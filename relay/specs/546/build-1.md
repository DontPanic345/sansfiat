# build-1 (clay): the hold vocabulary, the fresh zone, the scouts and the ring

Read `spec.md` first: the vocabulary table, the stage additions and the fresh-zone rule are there.
The piece's issue (#546) lists every test with its claim and holds; the claims are word for word.

1. **Vocabulary.** Add the spec's `Fact`s and `cmp` to `engine/core/src/stage_test.rs`, each read
   through core's functions, each with its words in `hold_words` and checked at turn 0 in `Run::new`.
   `stage_test.rs` is 584 lines: put the facts and their reading in a new `stage_facts.rs` and keep
   `Run` where it is. Add a Rust test per fact family in `core/tests/stage.rs` on a tiny built map.
2. **Stage.** Add `settlements`, `claims` and an army's `zone` to `StageSpec` (`stage_spec.rs`) and
   their building in `stage.rs`. The kilns rely on them.
3. **The fresh zone** in `units/scout.rs` (and the paint turn in `units/camp.rs`), as the spec says,
   with its note. A Rust test at the rule: edge scout walks out; deep scout held, then walks on.
4. **Scout tests.** `scout-errand.json` becomes `scout-crosses-a-pass.json`: a range sea to sea with
   one gap a scout can bridge (hidden spans), the rest closed; the scout's route, then an army
   ordered to the far side. Holds as the piece lists. `scout-trapped.json` becomes
   `scout-slips-a-fresh-zone.json` with two rival scouts and one army painting a large zone at turn 0.
   Move `scout-killed` and `scout-walks-round` into Rust tests (`core/tests/scout.rs`) with the same
   assertions, and delete their JSON. Update `LIST`.
5. **`ring-starves-an-army.json`**: Red's army off its land, a few turns in its pack; Blue's army
   paints a ring round it not touching Red's tile. No AI. Strict end: one surrender by turn M, no
   fight ever, `lineCut` from the ring's turn, `armyHungry` by N, Red's people in Blue's nearest clan.
   If the engine breaks a design line here (`war.md` Decided 5, 7, 9, 13; `supply.md` Decided 1),
   fix it in the engine as the spec's Decisions say; never change a number.
6. Keep `www/play/tests.mjs` and `www/check.mjs` passing with the new names (their full list is
   build-3's; change names only).
7. Health: `sansfiat sweep --judge` before and after, into `relay/specs/546/sweep-build-1.md`.

Done: `engine/check.sh` passes; the three tests hold; the sweep file is written. Record each fix and
each test's turns in `relay/specs/546/notes.md`. Kilns keep the vocabulary's shape.
