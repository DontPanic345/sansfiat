# #546 Proofs you can watch

## What it delivers

Eleven stage tests in `engine/core/stage/`, listed on the Tests screen and watched on small maps with
core's verdict: two for the scout, six for armies and combat, one each for the claim, a settlement's
store and a line to the nearest store (the piece's list, names and claims as written there). The
hold vocabulary in `core/src/stage_test.rs` grows to say what they need. One rule changes: the fresh
zone. Each engine fault a test shows against a line the design already decides is fixed in the build
for that test's area. The Rust tests the stage tests cover go; `scout-killed` and `scout-walks-round`
go back to Rust; `scout-errand` becomes `scout-crosses-a-pass` and `scout-trapped` becomes
`scout-slips-a-fresh-zone`.

## Shape and why

Clay and Kiln, as the piece says. The clay is the shape every test hangs off: what a hold can say,
what a stage can set up, and the one new rule. Once those exist each other test is a map, its orders
and its holds, plus whatever fault it turns up, and that is settled work.

- **build-1, clay** (Opus low): the hold vocabulary, the stage additions, the fresh-zone rule, the
  scouts' two tests, `ring-starves-an-army` (written against both), the scout tests moved to Rust.
- **build-2, kiln**: armies and combat, tests 3, 4, 5, 7, 8, and their fixes.
- **build-3, kiln**: land, settlements and lines, tests 9, 10, 11 and their fixes; the Rust tests
  retired across the piece; the Tests screen's list, `www/play/tests.mjs` and `www/check.mjs`.

Combat gets its own kiln because it is where the zone, the march and the line meet, and where faults
are likeliest.

## The scores, and the control

The piece's question is none: the tests are the proof. The fresh-zone rule and every fix are judged
on **health**: each build that changes engine code runs `sansfiat sweep --judge` on the seven retro
maps before and after its change (control: the branch at the step's start) and writes the two
digests and the first turn and map where they part into `relay/specs/546/sweep-<step>.md`. A change
that leaves the digests byte for byte the same says so. Health must not fall (no new stalls, panics,
or civs dying earlier without cause); a fall is explained or the change is reworked.

## The fresh zone (the one rule)

`war.md` Decided 13 changes: zone tiles painted this turn don't shut a scout until the next turn.

- The camp records, per held tile, the turn it was painted (a tile still held from before keeps its
  turn; the camp's own tile counts as painted when the camp first stands there).
- `units::scout::shut` gives the tiles shut to a scout; a tile painted this turn is not shut to a
  scout **already standing in that zone** when its turn runs.
- Such a scout looks for the cheapest walk off every rival zone over tiles open to it (fresh tiles
  included). If this turn's labour carries it off, it walks it and goes on with its errand next turn.
  If not, it stays put and is `Trapped`, as today, until the zone lifts or the army leaves.
- A scout outside never walks into a zone, fresh or not.
- The scout's words: a note "slipped out of <civ>'s fresh zone at <tile>" the turn it walks out.

## The hold vocabulary (the clay's interface)

A test names one army (`camp`) and one scout per civ, by civ index, as today. New `Fact`s, all false
on a gone unit; each reads core's own functions, never a copy:

| Fact | Reads |
|---|---|
| `armyAt {civ, at}` | the camp stands on the tile |
| `armyAlive {civ}` | |
| `armyPeople {civ, cmp}` | its people, `cmp` = `{lt|gt|eq: n}` or `{lt|gt: "start"}` (its people at turn 0) |
| `armyHungry {civ}` | hungry turns above none |
| `armyPast {civ, tiles}` | the camp stands on one of `tiles` |
| `lineCut {civ}` | `units::line::cut_off` |
| `lineEnds {civ, at}` | `store_of` is that tile |
| `heldBy {at, civ}` | `fight::army_holders` names the civ |
| `land {at, civ}` / `land {at, none}` | `claim::tile_civ` |
| `settlementAt {at}`, `signpostAt {at}` | |
| `storeFood {at, civ, cmp}` | that store's food total; `cmp` may be `{le: "cap"}` |
| `capitalStands {civ}` | |
| `clanCiv {at, civ}` / `{at, none}` | the clan homed there |
| `Events {kind, cmp}` | `eq` stays; `lt`, `gt` join it |
| `eventsAt {kind, at, cmp}` | events of `kind` on that tile |

The event kinds the tests count: fight, surrender, capital fell, settlement founded (the clay adds an
`EventKind` only where one is missing and the engine already notes it). Each fact has its words for
the page (`hold_words`). The page shows them as it shows today's: no new look.

The stage gains what the tests set up and `StageSpec` lacks: `settlements` (a settlement of a civ
on a tile, with its store's food), `claims` (tiles added to a civ's claim), and an army's `zone`
(tiles painted at turn 0, so a test can start with one standing). An army's `still` turns, for
entrenchment, if the stage can't reach it by orders in a few turns.

## Decisions

- The fresh zone opens only the way out: a scout already in the zone may walk off over fresh
  tiles; nobody walks in. The piece says fresh tiles "don't shut a scout until the next turn" and
  then speaks only of walking out; letting scouts enter would let a scout cross a fresh zone, which
  the piece doesn't ask for.
- "A turn's walk clears the zone" is read as this turn's labour carrying the scout to a tile no rival
  zone holds; partial progress doesn't count, so a scout never ends a turn deeper or still inside.
- A tile repainted after being dropped is fresh again; a tile held across turns is not.
- `armyPeople` compares to its turn-0 people with `"start"`, so tests say "has lost people" without
  a number tied to the data.
- Tests use `eventsAt` for "a fight on the shared tiles and nowhere else" (an `every` hold that
  fights off those tiles are 0), and `count` for "a fight every turn".
- Holds are as strict as the piece's list and no stricter: turns N and M in `ring-starves-an-army`,
  `scout-crosses-a-pass` and `scout-slips-a-fresh-zone` are set by the build from one run of the
  map, with a turn or two of slack, and the run's turn is noted in the evidence file.
- A fix restores a design line, changes code only, adds a Rust test at the fault where one helps,
  and is a decision naming the line. A fault the design doesn't decide is an `ask` idea; the test
  holds what is settled.

## Left unsettled

- Which faults the tests show. Each kiln (and the clay for `ring-starves-an-army`) owns its own.
- The turns in each test's holds, by one run of its map.
- Health of the fresh zone and each fix: the sweep in that step.

## What the review measures

- `cargo test` runs every stage test; all hold. Watch at least `zone-blocks-a-march`,
  `ring-starves-an-army` and `scout-slips-a-fresh-zone` on the Tests screen (`node www/play/tests.mjs`)
  and confirm what the screen shows matches the claim.
- Read each `sweep-*.md`: old and new digests and where they part; health not fallen.
- Each retired Rust test: a stage test covers its rule (`relay/specs/546/retired.md` lists them,
  each beside its stage test). A detail test still stands.
- Each fix: names its design line, has its Rust test or a reason none helps.
- The review adds `war.md` Decided 13's fresh-zone line and the fixes that matter.
- No number in `core/src/data/` changed (`git diff main -- engine/core/src/data` is empty but notes).

No new button or order: the page shows the new holds as words.
