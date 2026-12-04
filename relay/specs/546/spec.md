# #546 Proofs you can watch

## What it delivers

The Tests screen lists eleven stage tests, each a small map that shows one rule a player meets
playing out whole, with core's verdict: two for the scout, six for armies and combat, one each for
the claim, a settlement's store and a line to the nearest store (the issue gives each test's name,
claim and holds; they stand as written, with the readings below). Under them:

- **A hold vocabulary** that can say what those tests need about armies, lines, tiles,
  settlements and stores, capitals, clans and events, with more and fewer than as well as equal,
  and with `all` and `any` to say "whenever this, that".
- **Stage tests run no AI**: only the orders a test gives.
- **One new rule, the fresh zone**: a scout caught on a tile a rival's zone painted this turn walks
  out if a turn's walk clears the zone, and is held otherwise (`war.md` Decided 13 changes).
- **The engine fixes the tests force**, each restoring a line the design already decides.
  Spec-review measured every picture on the engine (`review-maps.md`) and found three: a retreat
  keeps the tile it fled (decision 9), a march that lost its tile walks on past it (decision 14),
  and an army's march wears no trail (decision 15). The builds fix these and any others they meet.
- **Rust tests the stage covers are retired**; `scout-killed` and `scout-walks-round` go back to
  Rust; `engine/AGENTS.md`'s line "a rule's proof is a test in `core/stage/`" now holds.

## Shape and why

Clay and Kiln, as the piece says.

- **Clay (build-1, Opus):** the hold vocabulary and its words, the AI switch, the stage's army
  pack, the fresh-zone rule with `scout-slips-a-fresh-zone`, and `ring-starves-an-army` written
  against them. The vocabulary is the interface every other test hangs off, and the fresh zone is
  the one new rule; the ring test is the hardest picture (probes §1) and proves the vocabulary can
  carry a strict story.
- **Kiln (build-2): armies and combat**, the other five combat tests and the fixes they force (the
  retreat fix is known), and the fight and units tests they cover retired.
- **Kiln (build-3): scouts, land, settlements and lines**, `scout-crosses-a-pass`,
  `army-takes-and-cuts-a-claim`, `settlement-founded-and-fed`, `line-finds-another-store`, the
  stage's settlements, the two scout tests moved back to Rust, the tests they cover retired, the
  Tests screen's list and `www/play/tests.mjs`, and `engine/AGENTS.md`.

The kilns build on the clay's facts and don't depend on each other's tests, so they could run in
either order; build-3 goes last because it holds the Tests screen's list and its script.

## The question, the scores and the control

The question is none: the tests are the proof. The fresh-zone rule and each fix change the world on
the retro maps, so each is judged on **Health** (`docs/process.md` §4): `sansfiat sweep --judge`
before and after, its health block (`pregame_by_centres`, `digest_mismatches`) and the armies
beside it, and **where the digests part**: for each retro map, the first turn at which
`sansfiat digest` on the branch differs from the same map on `main`, and what changed there (the
inspect diff of the thing that first differs). The control is `main` before the change: the spec
ran `sweep --judge --json` on `main` at 46b4a51 into `relay/specs/546/judge-main.json`. Its health: all seven pre-games end by centres, no panic, no digest mismatch; the run took 4
minutes. Spec-review saved main's digest series on the seven maps (`trace-main.json.gz`) and ran
each fix on top of the last (`review-health.md`): the fresh rule moves no watched digest; the
retreat fix parts four maps (186–314), the march stop two (296, 319), the march's wear all seven
(180–310). `review-health.md` says how to record a checkpoint with `health-trace.py`.

The fresh rule never fires in the AI's games, so its real-map proof is an ordered one: small 2 at
its pick with the planner off, Blue's scout caught by Red's fresh zone at turn 284; on `main` it is
trapped at (−6,5), with the rule it stands clear at (−7,6) on turn 285 (`review-maps.md`, "A scout
on a retro map"). build-1 writes it as a script or a stage file under `relay/specs/546/` (not
listed: it plays a pre-game), runs it on both, and puts both tiles in `health.md`.

Each change that moves the digest bumps `SAVE_VERSION` and the pins in `cli/tests/save.rs`, and
writes a row to **`relay/specs/546/health.md`**: the change, the health totals old and new, the
armies' totals old and new, and the seven maps' first parting turns (or "same" where a map's
digest doesn't move over the sweep's turns). A change that moves health (a pre-game that no longer
ends by centres, a digest mismatch, a panic) is a bug to fix before the step ends. The scores'
first four aren't asked: a stage test's map isn't a game.

## The hold vocabulary (build-1)

A test names one army or scout per civ: "civ k's army" is `units::camp(w, civ)`, its first by id. A
fact on an army or scout that is gone is false. A comparison (`cmp` below) is any of `eq`, `lt`,
`gt` with numbers, all of which must hold (`{"gt": 2, "lt": 8}` is a band); `eq` on a float holds
within 1e-6. Each fact has words for the page, as today's do ("Red's army is hungry",
"(3, 0) is nobody's land", "Blue's store at (5, 0) holds more than 20 food").

| Area | Facts |
|---|---|
| Armies | `armyAt {civ, at}`, `armyAlive {civ}`, `armyHungry {civ}`, `armyMarching {civ}` (it has a destination it hasn't reached), `armyPeople {civ, cmp}`, `armyPack {civ, cmp}` (food in its pack), `morePeople {civ, than}` (civ's army has more people than civ `than`'s) |
| Lines | `lineCut {civ}` (`units::cut_off`), `lineEndsAt {civ, at}` (`units::store_of` is the tile) |
| Tiles | `heldBy {at, civ}`: an army of the civ holds or stands on the tile; `civ: null` is no army at all. `landOf {at, civ}`: the tile is the civ's land (`claim::tile_civ`); `civ: null` is nobody's |
| Fights | `fought {at?}`: the tile is contested this turn (`w.contested`); with no `at`, any tile is |
| Reach | `armyCanReach {civ, at}`: the civ's army has a path to the tile (what `check_move` asks) |
| Settlements and stores | `settlementAt {civ, at}`, `signpostAt {civ, at}`, `storeFood {civ, at, cmp}` (the civ's store on that tile, capital or settlement), `storeRose {civ, at}` (it holds more food than after the turn before; false on turn 0), `storeWithinCap {civ, at}` (its food is at most its cap), `levyPaid {civ, at, cmp}` (the levy its store took this turn: `Civ.levied`, `w.settle_levied`) |
| Capitals | `capitalStands {civ}`, `besieged {civ}` (`Civ.besieged`) |
| Clans | `clanCiv {at, civ}` (the clan whose home is the tile is the civ's; `civ: null` is unaligned), `clanPeople {at, cmp}`, `clanHarvested {at}` (it harvested anything this turn) |
| Events | `events {kind, civ?, other?, at?, thisTurn?, cmp}`: the count of events of the kind, so far or this turn, matching the civ, the other civ and the tile when given. Today's `{"kind", "eq"}` still parses |
| Logic | `not`, `all [..]`, `any [..]` |

The scout facts stay. The hold kinds stay (`every`, `by`, `at`, `end`, `count`). "Whenever A, B" is
`every: any [not A, B]`. A fact that needs last turn's world (`storeRose`) keeps what it needs in
the `Run`, read after each turn. `Fact`, its reading and its words move out of `stage_test.rs`
(584 lines) into **`core/src/stage_fact.rs`**; `stage_test.rs` keeps the test, the holds and the
run.

The stage gains what the tests need to set: `ArmySpec.pack` (food in its pack; none is a full
pack), `trails: [{at, walks}]` (a tile's worn trail and its traffic, set at build; the ring needs it,
decision 3), and in build-3 `settlements` (decision 12). The clay may add a fact or a stage field a test
needs; a kiln may too, keeping the clay's shape, and records it.

## The fresh zone (build-1)

`units::step` reads, before the marches, every tile each civ's rival armies hold or stand on (as it
reads `holders`). In a scout's turn, a tile in `shut` that wasn't in that reading is **fresh**.

- A scout on a fresh tile isn't trapped. If a path from its tile over fresh tiles reaches a tile no
  rival holds within the turn's labour it has (its ladder, banked labour in), it walks there, its
  turn ends there, and it notes "slipped out of Blue's zone at (q, r): painted over it this turn".
  Of the tiles that clear, it takes the nearest by walk, ties to the lower tile. Its errand and
  pack are as they were; it takes up its errand next turn.
- If no such walk exists (the way out crosses tiles held before this turn, or water, or is longer
  than a turn), it is `Trapped` as today, with today's note. Next turn the tiles are no longer
  fresh, so it stays until the zone lifts or the army leaves.
- A scout off the zone treats fresh tiles as shut, as every held tile: it doesn't walk into a zone.
- Tiles held at the turn's start shut as ever, and a rival army on a scout's tile kills it as ever.

## The tests, as read here

`review-maps.md` gives every picture's map, sizes, orders and the turns it plays out on, measured
on the engine (with the earlier fixes applied where a picture needs them): a build starts from it,
not from a search. Every test stages a small map with no AI. Its clans and stores are fed as the picture needs (probes
§1: the stage's bare clans starve), and it holds what must be true every turn and at the end; the
rest is watched. Where two armies meet they are the same size. Each test's file is listed in
`LIST`; each runs in well under a second.

- `scout-crosses-a-pass` (build-3): a range from sea to sea; one gap a scout can bridge, the others
  closed (no span). A move with no path is refused and a refused order stops the run, so the army is
  ordered past the range the turn the pass is bridged; before, `not armyCanReach` the far side. The
  scout's route is cleared then (`clearRoute`): `keep_route` alone keeps a trail worn. The army's
  switches are off, so its line's traffic doesn't wear the pass. Holds: every turn, the army isn't
  on an unbridged mountain; at turn 0 it can't reach the far side; by turn 5 the pass has a trail;
  at the end the army is on the far side and the pass keeps its trail, two turns after the army
  crossed, which only the march's own wear gives (decision 15).
- `scout-slips-a-fresh-zone` (build-1): three civs: Red's army, and Blue's and Gold's scouts
  (a test names one scout per civ), caught the turn Red's zone spreads over them. The first is on the zone's
  new edge, so a step clears it. The second is in a pocket (a valley, or a spit closed by sea) whose
  mouth Red's zone has held for turns, so when the zone spreads up over it every way out crosses
  older tiles: it is held, then walks on once Red unpaints. Design says "one deep inside a large zone
  painted the same turn"; a zone spreads one ring a turn from its army (`camp::hold`), so only its
  newest ring is ever fresh and no scout is deep inside fresh tiles. The pocket is the honest
  picture of the rule's second half (decision 4).
- `zones-meet-and-skirmish` (build-2): holds `fought` on the shared tiles every turn and on no other
  tile; both alive at the end; each with fewer people than it began with. It ends before either
  pack runs out (probes §3).
- `zone-blocks-a-march` (build-2): the zone of five closes a corridor (sea or mountains on its flanks),
  since on open ground the march walks round it (probes §2).
- `entrenched-camp-holds` (build-2): the defender still for some turns; the attacker ordered onto it.
  Holds at the end: the defender on its tile and holding it, `morePeople` defender than attacker.
- `ring-starves-an-army` (build-1): Red off its land on ground that yields nothing; Blue paints all
  six tiles round Red's, on worn trails (decision 3), and holds all six on turn 4. Holds: `lineCut`
  Red every turn from the ring's close; Red hungry by turn 7; never `fought`; exactly one surrender
  of Red to Blue by turn 9, its civ, other civ, recipient and people matched; the eight join Blue's
  nearest clan (a second Blue clan nearer than the capital: its people past 42 at the surrender,
  which its growth alone doesn't reach). Its strict end is the surrender by turn 9.
- `ringed-army-breaks-out` (build-2): as the ring, with Red ordered after the close onto the ring
  tile on its way home; a fight there, Red holds it, its line open by the end, no surrender.
- `siege-and-fall` (build-2): Blue has no army; Blue's capital on a coast with two ways in, held by
  one army's zone. The siege closes after turn 2's harvest and levy, so the turns that *began*
  besieged are 3 and 4: at those, `levyPaid` Blue's capital is 0 and its capital clan has
  `not clanHarvested`; before the close it harvested and paid. Read the levy, not `storeRose`: the
  store spoils, so it falls on a turn the levy pays. The capital falls on turn 4; then its clans are
  unaligned and Red's pack (switches off) is fuller than before, from the store.
- `army-takes-and-cuts-a-claim` (build-3), `line-finds-another-store` (build-3): as the issue says,
  on `review-maps.md`'s maps.
- `settlement-founded-and-fed` (build-3): on `review-maps.md`'s map a daughter settles the signpost on
  turn 1 and the store fills to its cap by turn 6. Holds: the settlement stands and the signpost is
  gone by turn 1; the store's food rises each turn to turn 6; on turn 6 the levy fills it (`levyPaid`
  the room left, or the store at the cap less a turn's spoil after upkeep); `storeWithinCap` every
  turn. A store merely below cap with a token rise doesn't show "fills to its cap".

## Retiring Rust tests

A Rust test goes when a stage test shows the same rule whole; a test of a detail stays (a number, a
share, a note's words, a refused order, conservation, an edge). Each kiln lists what it retired and
what covers it, and what it kept and why, in **`relay/specs/546/retired.md`**. Candidates, for the
kilns to judge:

- build-2: `fight.rs` `an_entrenched_defender_costs_the_attacker_more_and_holds`,
  `a_capital_ringed_by_rival_armies_is_besieged_and_its_clans_harvest_nothing`,
  `an_army_whose_line_a_rivals_land_cuts_surrenders_to_it_before_hunger_takes_a_warrior` (its
  conservation and notes asserts are details: keep them in a smaller test if nothing else holds
  them); `units.rs` `a_camp_cut_by_an_army_eats_its_pack_then_forages`.
- build-3: `scout.rs` `a_mountain_pass_is_crossed_by_the_camp_only_once_built`; `claim.rs`
  `a_rival_army_ending_its_turn_on_land_takes_it_and_nobody_loses_people`,
  `taking_a_tile_that_cuts_the_claim_takes_the_cut_off_part_and_the_tile_joins_only_where_it_touches`;
  `fight.rs` `an_army_that_ends_its_turn_on_a_rivals_land_takes_the_tile_without_a_fight`;
  `settle.rs` `the_first_clan_to_settle_at_a_signpost_founds_a_settlement_and_the_signpost_goes`,
  `clans_that_walk_to_a_settlement_pay_its_levy_into_its_store_which_spoils_and_is_capped`;
  `stores.rs` `a_line_ends_at_the_nearest_store_that_holds_a_turn_of_food`,
  `a_cut_line_looks_for_another_store`.

`scout-killed` and `scout-walks-round` become Rust tests in `core/tests/scout.rs` (build-3), the same
stories asserted on a `Stage`. `scout-trapped`'s story is `scout-slips-a-fresh-zone`'s second scout
(build-1 deletes its file). `scout-errand`'s homing story (a scout with five turns in its pack walks
to its store once and builds its route's trails) becomes a Rust test unless one already holds it
(build-3 checks `scout_errand.rs` and `scout_orders.rs`).

## Decisions

1. Stage tests run no AI: `Config.ai`, on by default, off in a stage test's world, and the `ai` step
   does nothing when it is off. It is written only when off and `stats::digest` leaves it out, as
   `Config.exchange` is, so no save or digest moves.
2. The hold vocabulary is the table above. `fought` reads the turn's contested tiles, not events:
   `Skirmish` is emitted only the first turn a tile is contested (probes §3), so a "fight every turn"
   can't be counted in events.
3. The ring is the issue's: all six tiles round Red's, held by Blue's one army. On bare plains the
   far tile's guard share after its walk falls under `UNIT.guard` (probes §1), but on worn plains
   trails (three quarters of the step) it holds: measured, Blue holds 6/6 on turn 4. The stage gains
   `trails` to set them. A siege's ways in are closed with coast, since a capital's clan and store sit
   on open ground. No number changes. (Spec-review measured the literal ring and replaces the sea
   closure version A planned.)
4. Design says a scout "deep inside a large zone painted the same turn" is held. A zone spreads one
   ring a turn, so no scout is ever deep inside fresh tiles; the held case is a scout on fresh tiles
   whose every way out crosses tiles held before this turn.
5. Fresh-zone: the walk out runs over fresh tiles only, to the nearest clear tile by walk (ties to
   the lower tile), on the turn's labour; the scout's turn ends there.
6. Fresh-zone: a scout off the zone doesn't walk onto fresh tiles: the rule frees a scout the zone
   caught, it doesn't open the zone. ("Zone tiles painted this turn don't shut a scout until the
   next turn" is read for the scout they caught.)
7. `war.md` Decided 13 becomes: "A rival army that stands on a scout's tile kills it. A scout can't
   enter a tile a rival army holds. A scout on a tile the zone took this turn walks out if a turn's
   walk over that turn's tiles clears the zone; otherwise it stays until the zone lifts or the army
   leaves. Killing a scout is not a fight." The review adds it.
8. "Its clans harvest nothing" in a siege is the capital's own clans, those whose home is the
   capital, as the engine has it (`clans.rs`): a civ's clans elsewhere work on. Spec-review kept this
   reading: Decided 8 says "its own clans" of the capital, and §4.3's "an army round a capital" stops
   the clans it rings. Making every clan of the civ stop is a new reading, not a fix; it moves no
   watched digest (`review-health.md`), so the owner can choose it later.
9. **Fix (build-2):** a retreat drops the tile it fled from its army's zone. `fight::retreat` keeps the
   zone with the fled tile in it, so the next spread sends a guard back onto it and the army bleeds
   out there with no march (probes §4). Restores `war.md` §3.3 "falls back to its nearest held tile
   rather than die where it stands" and §3.5.
10. A test's armies are equal where they meet, and their packs and stores are set so the picture is
    the rule's, not hunger's (probes §3: a long line empties a pack in seven turns).
11. `fact_words` gives each new fact plain words; the Tests screen shows them as today, with no
    change to the page's look.
12. The stage gains `settlements: [{civ, at, people, food}]`: a clan of `people` of the civ founds a
    settlement on the tile when the stage is built, as `stores.rs`'s `stage()` does by hand, its store
    holding `food`.
13. A fix that needs a new rule or a number is an `ask` (the issue's Fixes line): the test holds what
    is settled, and its evidence names what isn't.
14. **Fix (build-2):** a march that begins its turn on a tile a rival holds, after the fight has
    settled the holding, doesn't walk on. Today `camp_march` stops only on rivals' tiles ahead, so an
    army that lost the fight on its tile marches through the winner (`review-maps.md`, "The losing
    march": Red at (2,0) on turn 3 with Blue still holding (0,0)). Read the holding at the march's
    start, so a winner, holding its tile, walks on (`zone-blocks-a-march`). Restores `war.md`
    Decided 7. A Rust test on the one-tile corridor.
15. **Fix (build-3):** an army's march wears the trails it walks, its people on each step, as a
    scout's march and a line do. Today `camp_march` adds no traffic, so a bridged pass the army
    crosses wears away behind it. Restores `scouting.md` §3.1 ("the traffic over it keeps it worn as
    on any tile") and Decided 2–3. Measured: the pass keeps its trail two turns after the army
    crosses; without it, closed. It parts all seven retro maps (180–310), so its health row matters
    most.
16. A test holds the measured turns of `review-maps.md` with a turn or two of slack where the
    picture allows, so a later fix that shifts a turn doesn't break a test whose claim still holds.

## Left unsettled

- **Each test's map, sizes and turns** are settled in `review-maps.md`; a build that meets a
  difference on its own branch (an earlier step's fix) adjusts the turns and says so.
- **The fixes the tests force** beyond decisions 9, 14 and 15 (builds 2 and 3). Proof: each fix's line in
  `health.md`, its Rust test at the fault where one helps, and a decision naming the line it
  restores.
- **The fresh rule's effect on the retro maps** (build-1): measured as none on the watched digests;
  its proof is the ordered small 2 witness in `health.md`.

## For the review

- Run `cargo test -p engine --test stage_list` (CI's run of every listed test).
- Watch three on the Tests screen: `node engine/www/play/tests.mjs --out DIR` (build-3 retunes it to
  play `ring-starves-an-army` to its end and fail an edited copy), and look at its shots.
- Read `health.md`: every change's health unchanged, its first parting turns, and the change named
  at each; the fresh rule's ordered small 2 witness, run again on the branch; read `retired.md` against the rule "a covered test goes, a detail stays".
- Read each test's claim against its holds: a hold the picture can pass without showing its claim
  is a finding.
- Add `war.md` Decided 13's new line (decision 7) and the decisions above the owner should see.
- The PR's answer: the eleven tests, the fixes and the lines they restore, and `health.md`'s table.
