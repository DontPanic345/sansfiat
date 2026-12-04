# #546 build-2 (kiln): armies and combat on the stage

Read `relay/specs/546/spec.md` (its decisions are yours to keep), `relay/specs/546/review-maps.md`
(each of your five pictures measured: map, sizes, orders, turns, and the people at each turn),
`relay/specs/546/review-health.md`, `relay/specs/546/probes.md`,
build-1's summary and `notes.md`, then `engine/core/src/stage_fact.rs` and `stage_test.rs` as
build-1 left them, `core/stage/ring-starves-an-army.json` as the pattern, `units/fight.rs`,
`units/camp.rs` and `docs/design/war.md` §3–4 and Decided 5–10. Keep the clay's shape. Where it
doesn't hold what a test needs, make the smallest fix that works (a fact, a stage field) and record
it as a decision.

## What you build

Five stage tests in `core/stage/`, each listed in `LIST`, with the claim the issue gives and the
holds the spec reads (spec, "The tests"; `review-maps.md` gives each its map and turns, measured
with both fixes below applied):

1. `zones-meet-and-skirmish`
2. `zone-blocks-a-march`: the zone across a corridor; holds that the stack stands on the first held
   tile it meets the turn it reaches the zone and a fight is there that turn, that it never stands
   past a held tile it hasn't fought on, and that it ends past the zone. Write "whenever" holds as
   `every: any [not A, B]`.
3. `entrenched-camp-holds`
4. `ringed-army-breaks-out`: as `ring-starves-an-army`, Red ordered onto a ring tile; a fight there,
   Red's line open by the end, no surrender.
5. `siege-and-fall`

Each is a small map (the flat radius-12 map, or smaller, with sea and mountains where the picture
needs them), no AI, equal armies where they meet, and clans and stores fed as the picture needs. No
number in `core/src/data/` changes. A test runs in well under a second.

**The fixes.** Where a test shows the engine breaking a line the design already decides, fix the
engine here: the fix restores that line, has a Rust test at the fault where one helps, and is a
decision naming the line. Two are known:

- Decision 9: `fight::retreat` keeps the fled tile in the army's zone, so the army's guard walks back
  onto it and bleeds out (probes §4; `entrenched-camp-holds` shows it); a retreat drops the tile it
  fled.
- Decision 14: `camp_march` stops only on rivals' tiles ahead, so an army that lost the fight on its
  own tile marches on through the winner (`review-maps.md`, "The losing march"). A march that begins
  on a tile a rival holds once the fight has settled doesn't walk on; a winner does. Its Rust test is
  the one-tile corridor there; `zone-blocks-a-march` is the winner's case.

The siege's "its clans" stays the capital's own clans (decision 8): not a fix. A fix that needs a new rule or a number is an `ask` idea, not a fix: the test holds what
is settled and `notes.md` shows the rest. Tell a fault from a map that doesn't play out by reading the
design line: a picture the rules don't promise is the map's to change.

**Health.** Each fix that moves the digest bumps `SAVE_VERSION` and the pins in `cli/tests/save.rs`
and adds a row to `relay/specs/546/health.md` as build-1's row does: `sweep --judge --json` compared
with the last row's report (`judge --compare`), and each retro map's first parting turn against the
commit before the fix, and what differs there. Run the sweep once for both fixes, with one row naming them; the parting turns
measured in `review-health.md` (retreat: small 2, 3, 6, 9 and large 8; the march stop: small 2 and 9)
tell you what to expect, and on small 2 the two part on the same turn, so name both there.
`health-trace.py` against the last row's trace gives the table.

**Retire.** The Rust tests these five cover (spec, "Retiring Rust tests", build-2's list), once the
stage test holds; a test of a detail stays, smaller if only part of it is a detail. List what you
retired, what covers it, and what you kept and why in `relay/specs/546/retired.md`.

## Done

- `cargo test -p engine --test stage_list` passes with the five listed; each test's claim reads true
  against its holds.
- `health.md` and `retired.md` have this step's rows; each fix is a decision naming its line.
- `engine/check.sh` passes, once, before you finish.

Don't touch the scout tests, the Tests screen's script or `engine/AGENTS.md`: build-3 holds them.
