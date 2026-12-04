# #546 notes

For the builds:

- `relay/specs/546/probes.md` holds what the spec ran on `main`, with the probe's source: a turn
  with no AI is the `TURN` steps without `ai`, which is what `Config.ai` off should give.
- `sansfiat sweep --judge --json` takes about 4 minutes on the runner; `judge-main.json` is `main`'s.
- The stage's capital clans starve on the bare flat map (half their people a turn); a picture that
  needs a clan (a surrender, a siege's harvest, a levy) feeds it with `food` on its tiles.
- `Skirmish` is emitted once per contested tile, not every turn; read `w.contested` for a fight.
- On open plains a march walks round a zone; close the flanks with sea or mountains.
- Spec-review measured every picture on the engine: `review-maps.md` (maps, orders, turns) and
  `review-health.md` (each fix's first parting turn against main's saved digest series,
  `trace-main.json.gz`, and how to record a checkpoint with `health-trace.py`). Start there.
- A refused order (a move with no path) stops a stage run: order a march only once it has a path.
- The scout's `keep_route` keeps a trail worn by itself: clear the route when the picture is the
  army's traffic.
- A store spoils a tenth at upkeep, after the levy: read `levyPaid`, not `storeRose`, for a levy.

## From build-1 (the clay)

- **A fact** goes in `core/src/stage_fact.rs`: a variant of `Fact` (camelCase in JSON, its fields
  a struct: `{"armyAt": {"civ": 0, "at": {"mark": "R"}}}`), its reading in `Reader::eval` through the
  engine's own query, and its words in `Reader::words` (and a `not` phrasing if "not (…)" reads badly).
  A fact on a gone unit, clan or store is false.
- **A comparison** is flattened into the fact: `{"armyPeople": {"civ": 0, "gt": 2, "lt": 8}}`; every
  bound given holds, `eq` within 1e-6. `events` takes `{"kind", "civ"?, "other"?, "at"?, "clan"?,
  "amount"?: {cmp}, "thisTurn"?, eq|lt|gt}`; `clan` is a tile, the clan whose home it is now
  (the surrender's recipient); `amount` compares the event's amount.
- **Logic**: `{"all": [..]}`, `{"any": [..]}`, `{"not": f}`. "Whenever A, B" is
  `{"every": {"any": [{"not": A}, B]}}`; add `{"not": {"armyAlive": …}}` to the `any` when the army
  may be gone by then (a gone army's facts are false). See `ring-starves-an-army.json`.
- **Stage**: `armies[].pack` (grain; none is a full pack), `trails: [{at, walks}]` (traffic and a
  trail at build). `relay/specs/546/stagegen.py` writes a radius-7 map and marks rows;
  `gen-ring.py` and `gen-fresh.py` write the two tests and are a pattern to copy.
- **Feeding**: a capital clan on bare plains starves; put each home on a rich tile
  (`food`, goods 0–4 at 40) and set each capital's `stores` (60 was enough). A second clan needs
  `civ` and `market` to be the civ's. Red's ring tile has `food` 0 for goods 0–4 so it forages nothing.
- **Bent**: `heldBy` with `civ: null` is "no army holds or stands on it". `storeWithinCap` on a
  capital is true (a capital's store has no cap). `morePeople` is true when only the first army is
  alive. `fought` with no `at` is any contested tile.
- The order of `LIST` is the Tests screen's order; `www/check.mjs` and `www/play/tests.mjs` both pin it.
- To control a rule in a stage test, short-circuit before the rule's call (`false && slip(…)`),
  not after: a rule that acts as it tests still acts.

## From build-2 (the kiln)

- `gen-combat.py` writes the five combat tests (a pattern for build-3's maps). A Rust-level trace of a
  stage test (turn by turn: army tiles, people, held, contested) was a scratch test, not kept.
- `www/play/tests.mjs` pins `NAMES` to the list's ten tests; build-2 didn't touch it (build-3 holds it),
  so its two list checks ("the list holds the tests in order", "the list shows a row a test") fail
  until `NAMES` there is the ten in `LIST`'s order. `www/check.mjs`'s pin was updated (and its save version 33).
- The siege's outlying clan still harvests while its capital is besieged (decision 8, the capital's own
  clans); `siege-and-fall` holds only the capital's clan.

## From build-3 (the kiln)

- `gen-land.py` writes the pass, claim, settlement and line tests (a pattern with `gen-combat.py`). A hidden
  `trailCost` on a mountain is `4.0` (`MAP.mountain_cost`); without it the scout never bridges a pass.
- A hold `at 0` is never read (holds update after a turn): a "before" fact is `at 1` or later.
- A claim cut-off needs a spur that is hex-adjacent to nothing else of the rival's claim: a spur adjacent to
  two claimed tiles stays connected.
- `StageSpec.settlements` founds the settlement with `settle::found` (the clan lives on the tile, at its
  market); the store's `food` is grain.
- `Fact::Events`'s words print the event kind as it is spelt (`armySurrendered`), which the Tests screen shows
  raw; a plainer phrase per kind is an easy tidy for a later piece.
- `engine/AGENTS.md` is 8185 bytes of its 8192: the next edit trims something first.

## From the review

- `camp_march`'s lost-tile stop (decision 14) adds one to `still`, so an army stuck on a tile a
  rival holds digs in there while it loses. It also keeps an army ordered away from that tile on
  it until the fight ends it or a retreat moves it. Both follow Decided 7 as read; a designer may
  want a march away from the rival allowed, and entrenchment only on a held tile.
- The Tests screen's claims are the issue's words again; `scout-slips-a-fresh-zone` keeps the
  build's claim, since its held scout is in a pocket, not deep inside fresh tiles (spec decision 4).
- An events fact's words show the kind raw ("armySurrendered events"): `Reader::words` could name it.
- Motion fell on the seven maps from main to the branch (people changed 2382 → 1976, claims taken
  89 → 56, lead changes 14 → 9), most of it from the march's wear (row 3). No floor was swept, so
  whether it is past the drift is unmeasured: the next piece that reads motion should sweep `--floor`.
