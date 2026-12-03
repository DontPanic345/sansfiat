# #546 build-1 (clay): the hold vocabulary, the fresh zone, and the ring

Read `relay/specs/546/spec.md` (its decisions are yours to keep), `relay/specs/546/review-maps.md`
(spec-review's measured maps: your two tests' maps, orders and turns are there),
`relay/specs/546/review-health.md` and `relay/specs/546/probes.md`,
then `engine/core/src/stage_test.rs`, `stage_spec.rs`, `units/scout.rs`, `units/mod.rs` (`step`),
`units/camp.rs` (`hold`), `units/fight.rs` and `docs/design/war.md` §2–4 and Decided 5–13. You shape
what two kilns build eleven stage tests on: keep it small, plain and general.

## What you build

1. **No AI in a stage test** (decision 1). `Config.ai`, on by default, written only when off and
   left out of `stats::digest` as `Config.exchange` is; `units::ai` returns at once when it is off;
   `Run::new` turns it off. Check that `main`'s digests don't move: `sansfiat digest` on one retro
   map, before and after, the same.
2. **The hold vocabulary** (spec, "The hold vocabulary"). Move `Fact`, its reading and its words into
   a new `core/src/stage_fact.rs`; `stage_test.rs` keeps `StageTest`, `Hold`, `Run` and the
   catalogue. Add every fact in the spec's table, the comparison, `all` and `any`, and `events` with
   its filters (today's `{"kind", "eq"}` still parses). Every fact has words; read them on the page's
   list. Add `armyCanReach` and `levyPaid` with the rest (build-3's pass and build-2's siege need them).
Add `ArmySpec.pack` and `StageSpec.trails: [{at, walks}]` (a worn trail and its traffic, set when
the stage is built; the ring stands on them) in `stage_spec.rs`/`stage.rs`. A fact or field a test of yours needs that the table
   lacks, add and record. Keep facts that read the world through the engine's own queries
   (`units::cut_off`, `store_of`, `claim::tile_civ`, `w.contested`, `Civ.besieged`), not copies.
   A Rust test in `core/tests/stage.rs` (or a new `stage_fact.rs` test file) for the comparison and
   the logic on a built world is enough; the stage tests prove the rest.
3. **The fresh zone** (spec, "The fresh zone", decisions 5–7) in `units/scout.rs` and `units/mod.rs`:
   the rival tiles held at the step's start, the walk out over fresh tiles on the turn's labour, the
   note, and `Trapped` as today when no walk clears. Its words: the note, and `doing_text` if the
   scout's line needs to say it slipped out. A Rust test at the rule (`core/tests/scout.rs`) for the
   tie and the "off the zone doesn't walk in" reading, if the stage test doesn't show them.
4. **`scout-slips-a-fresh-zone`** (spec, "The tests"; `review-maps.md`, "Fresh zone"): three civs, Red's army and Blue's and Gold's
   scouts. The first scout on the new edge of Red's spreading zone is off it the next turn; the
   second, in a pocket whose mouth Red has held for turns, is held when the zone spreads over it, and
   walks on once Red unpaints (a `zone` order with no tiles). Delete `scout-trapped.json` (this is
   its story now) and its `LIST` line, and fix `www/play/tests.mjs`'s `NAMES` so `check.sh` passes
   (build-3 rewrites that script).
5. **`ring-starves-an-army`** (spec, "The tests"; `review-maps.md`, "Ring and breakout"): the literal
   six-sided ring on worn trails, the second Blue clan, and the holds as the spec reads them, with a
   strict end (one surrender by turn 9). If the engine breaks a design line on the way,
   fix it as the issue's Fixes line says and record the decision naming the line.
6. **Health** (spec, "The question"; `review-health.md`). Spec-review found the fresh rule moves no
   watched digest. Confirm it: with a release CLI of your branch, run
   `python health-trace.py "$cli" judge-main.json trace-main.json.gz trace-fresh.json.gz` from
   `relay/specs/546/`. Every map "same throughout" means the world is main's: no `SAVE_VERSION` bump
   and no sweep, and `judge-main.json` stands as the control for build-2. If a map parts, it's your
   bug unless you can name the scout and turn: then bump `SAVE_VERSION` and the pins, run the sweep
   once, and record as `review-health.md` says. Then the real-map proof: the ordered small 2 witness
   (`review-maps.md`, "A scout on a retro map") as a script or stage file under `relay/specs/546/`,
   not in `LIST`, run on main and on yours: scout #458 trapped at (−6,5) on main, clear at (−7,6) on
   turn 285 with the rule. Write `relay/specs/546/health.md` with the first row: the trace table and
   the witness.

## Done

- `cargo test -p engine --test stage_list` passes with `scout-errand`, `scout-killed`,
  `scout-walks-round`, `scout-slips-a-fresh-zone` and `ring-starves-an-army` listed.
- `health.md` has the fresh rule's row and the witness; `trace-fresh.json.gz` is committed; `notes.md` says, for the kilns, how to write a fact, a
  comparison and an `any`, what the stage needs to keep clans and stores fed, and anything the
  vocabulary bent on.
- `engine/check.sh` passes, once, before you finish.

The kilns rely on: the facts' names and JSON shapes, `Config.ai` off in every test, `ArmySpec.pack`,
and `stage_fact.rs` as where a fact goes. Record any change to the spec's table as a decision.
