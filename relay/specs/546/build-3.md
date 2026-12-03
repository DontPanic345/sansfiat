# #546 build-3 (kiln): scouts, land, settlements and lines; the Tests screen

Read `relay/specs/546/spec.md` (its decisions are yours to keep), `relay/specs/546/review-maps.md`
(your four pictures measured: map, orders and turns), `relay/specs/546/review-health.md`,
`relay/specs/546/probes.md`, the
earlier builds' summaries and `notes.md`, then `engine/core/src/stage_fact.rs`, `stage_test.rs` and
`stage_spec.rs` as they stand, one of build-2's tests as the pattern, `settle.rs`, `claim.rs`,
`units/line.rs` (`store_line`, `store_of`), `core/tests/stores.rs` (its `stage()` founds a
settlement by hand), and `docs/design/scouting.md`, `founding.md` §2 and Decided 8–9, `supply.md`
Decided 5 and `war.md` Decided 3. Keep the clay's shape. Where it doesn't hold what a test needs,
make the smallest fix that works and record it as a decision.

## What you build

1. **The stage's settlements** (decision 12): `StageSpec.settlements: [{civ, at, people, food}]`,
   built after the signposts, as `stores.rs`'s `stage()` does: a clan of the civ on the tile, the
   settlement founded, the clan trading at its market, its store holding `food`.
2. **Four stage tests**, each listed in `LIST`, with the issue's claim and the holds the spec reads:
   - `scout-crosses-a-pass`, which replaces `scout-errand.json` (delete it and its `LIST` line);
   - `army-takes-and-cuts-a-claim`;
   - `settlement-founded-and-fed`: on `review-maps.md`'s map a daughter settles the signpost on
     turn 1 by the rules and the levy fills the store to its cap on turn 6; hold that fill
     (`levyPaid` or the store at its cap after a turn's spoil), its rise before it, and
     `storeWithinCap` every turn;
   - `line-finds-another-store`: two stores of Red's, a settlement nearer the army; Blue's zone
     painted across that line and clear of Red's tile; the line ends at the nearer store, then at the
     other once Blue's zone stands, never cut, and no fight.
   Small maps, no AI, no number in `core/src/data/` changed, each in well under a second.
3. **The fixes** the tests force. One is known (decision 15): `camp_march` adds no traffic, so the
   bridged pass wears away behind the army; the march adds its people to each tile it steps on, as
   `scout::march` does. `scout-crosses-a-pass` holds the pass's trail two turns after the army
   crosses, which only this gives. It parts all seven retro maps (`review-health.md`, 180–310), so
   run the sweep once and give it a full `health.md` row against build-2's trace. Any other, as
   build-2's brief says them: a line the design already decides,
   restored, with a Rust test at the fault where one helps, a decision naming the line, a
   `health.md` row for any that moves the digest (`SAVE_VERSION` and the pins bumped). A fix that
   needs a new rule or a number is an `ask`.
4. **Back to Rust.** `scout-killed` and `scout-walks-round` become tests in `core/tests/scout.rs`,
   the same stories asserted on a `Stage` (their JSON's map and orders are the start); delete their
   files and `LIST` lines. `scout-errand`'s homing story (five turns in its pack, walks to its store
   once, builds its trails) becomes a Rust test unless one in `scout_errand.rs` or `scout_orders.rs`
   already holds it: say which in `retired.md`.
5. **Retire** the Rust tests these four cover (spec, "Retiring Rust tests", build-3's list), and add
   them to `relay/specs/546/retired.md` beside build-2's.
6. **The Tests screen.** `www/play/tests.mjs`: the list has the eleven tests by name; it plays
   `ring-starves-an-army` to its end (Passed, every hold held), and a copy with its surrender's turn
   moved earlier fails and names that hold; it writes `tests-list.png`, `tests-ring-passed.png` and
   `tests-ring-failed.png` to `--out`. Fix `www/screens/tests.js` only if a new fact's words or a
   three-civ test break it; its look is out of scope.
7. **`engine/AGENTS.md`**: the `core/stage/` row says what a test holds (facts on armies, lines,
   tiles, stores, capitals, clans and events, in `stage_fact.rs`), and the invariant "a rule's proof
   is a test in `core/stage/`" reads "a rule a player sees is proved by a test in `core/stage/`". Keep
   the file under 8 KB.

## Done

- `cargo test -p engine --test stage_list` passes with exactly the eleven tests the issue names
  listed, and no other file in `core/stage/`; the moved scout stories pass in Rust.
- `node engine/www/play/tests.mjs --out relay/specs/546/shots` passes; keep its three shots there.
- `retired.md` complete; `health.md` has a row for each fix of yours that moved the digest.
- `engine/check.sh` passes, once, before you finish.
