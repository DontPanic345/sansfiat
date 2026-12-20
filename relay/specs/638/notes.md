# #638 notes

For the builds:

- `relay/specs/638/base.md` holds what the spec ran on the base: clan motion per retro map (all by
  the claim) and what the founding claim brings at the pick.
- Civ ids are not 0..2: small 2's are 453 (Red), 454 (Blue), 455 (Gold). `play --civ K` is 1-based.
- A whole small game, 200 turns past the pick, is about 2 s (`sansfiat run`); `sweep --judge --json`
  about 4 minutes (#546's notes).
- `leaning::land` is called from five places: `lean`, `Order::Claim`'s apply, `claim::step`,
  `settle.rs` and founding (`civs.rs`). Only founding's stays (spec D-3).
- Stage clans on bare flats starve: give a clan to win food on its tiles (`relay/specs/546/notes.md`).
- `inspect.rs` gives a clan an extra `civ` that is the tile's civ, not the clan's: build-1 renames it.

## Build-1

`win` runs just after `claim`. It uses each camp's home after fighting, with a living camp
above `EPS` and a standing civ to win. `ClanFreed.civ` is the freer and `other` is the civ that
lost the clan. `inspect` gives the clan's own `civ` and `freed` both at the top level and in
`state`, with the tile's civ as top-level `land`. `new_clan` initializes `freed` to `None`,
including for both kinds of daughter.

Build-2 can replace `outlook::claim_to` and the claim suggestion in `view_land.rs`. While the
suggestion is present its text says which home the claim covers. The page's current clan line
states its alignment and is ready for build-2's join history and freed line. Build-3 can read the
new events directly. The existing judge's `land_joins` observes where a clan became aligned
relative to claims. The metric does not identify the cause of a join.

### Readings

| Line | Build-1 verdict and reading |
| --- | --- |
| AC1 | Met. `army-wins-a-clan` shows Red on the unaligned home and its clan aligned to Red at turn 1. |
| AC2 | Met. Blue's clan is unaligned with `freed` Red at turns 2 and 3. Red is away on turn 3, and Red's return on turn 4 wins it and clears `freed`. |
| AC3 | Met. The army is away from both homes for turns 5 through 8. Both clans keep Red. |
| AC4 | Met. The third clan's home is Red land and the clan stays unaligned each of eight turns. The claim order and lean tests also hold. No `By::Land` or `leaning::land` use remains. |
| AC5 | Met. `nobody-wins-a-shared-home` holds two camps on the unaligned home through turn 2 and the scout on another unaligned home through turn 3. Blue retreats on turn 3 and Red wins the shared clan that turn. |
| AC6 | Met. The Standing core test counts only aligned clans and units in the numerator and verifies that raising a warrior preserves Standing. The page data check computes the population share independently. Small 2 at turn 281 on the page gives Red 21.4534%, Blue 21.2148%, Gold 8.4472%, matching the base's 21.5%, 21.2%, 8.4% at its precision. |
| AC7 | Met. The two new stages are in the core list and run from the Tests screen. |
| D1 | Met. The stages show both kinds of win, the gap, the scout, the contested home and the retreat. The rule walks clans in id order and indexes the sole civ by camp home. |
| D2 | Met. The stages retain alignment after a march away. The alignment writers are army occupation, leaning, founding, birth, and capital fall, plus stage setup. |
| D3 | Met. The core claim-step test transfers the tile to Blue and leaves the clan Red, with no clan event. The next `win` step handles any army on the home independently. |
| D4 | Met. In the core gift test Blue frees a Red clan and clears its leanings and gifts. It stays unaligned until Red's gifts cross `LEANING.join`, then joins by `By::Gift` and clears `freed`. |
| D5 | Met. `Parts` holds only `clans`. The Rust source scan finds terrain, settlements and judge land metrics for `.land`, with no Standing land reader. |

The dedicated `won.mjs` and small 2 step-by-step scripts in the check ledger belong to builds 2
and 5. Build-1's page proof is the two Tests screen entries, the Standing checks, and the small 2
pick reading. No sweep ran.

### Test changes

- `claim.rs`: the levy test sets the aligned clan directly and keeps both levy assertions.
  The Standing test mirrors the new numerator and keeps the raising invariant.
- `leaning.rs`: the on-land lean and claim-order cases now check no join. The claim-order case
  also checks no change to Standing, no levy and no muster from the clan. The taking case checks
  the tile transfers while the clan does not. The leave-by-gift case starts with an explicitly
  aligned clan and keeps its land protection and departure assertions. A new gift case covers
  freeing, clearing, the alert, inspect, and the join threshold. The long seed test's comment
  describes leanings without a land join.
- `exchange.rs`: both levy fixtures set the clan's alignment directly. Their goods and store-cap
  assertions are unchanged.
- `outlook.rs` integration test: the suggested shortest claim still checks the path and successful
  order. It now checks that the home is claimed and the clan stays unaligned.
- `siege-and-fall.json`: the army on the fallen capital wins its newly unaligned clan that turn.
  The outlying clan still becomes unaligned, and the siege, levy, harvest and pack holds stay.
- `cli/tests/judge.rs`: the report contract checks aligned Standing and the absence of Standing
  land keys, while retaining the claim metrics.
- `cli/tests/save.rs`: save 35 pins watched small 1/290 `5a956ec82cef55f9`, 2/279
  `eafda69c415ae350`, 3/308 `932b92ad3e490ec0`, led 2/300 `4081ab0650efb2c2`, and
  led 2/300 state-only `9e7084eb9318651b`.
- `www/check.mjs`: Standing is checked against population, the feed accepts `clanFreed`, save 35
  is pinned, and both stage names are expected. `www/play/civ.mjs` checks the tooltip identifies
  aligned clans and units. `www/play/tests.mjs` lists both stages and plays each until all holds
  are held, preserving the existing ring and failed-copy checks.
- The existing `units.rs` founding join and `alerts.rs` leaning-join tests pass as written.
- `core/tests/save.rs`: the round-trip and both refusal cases pin the save header and current
  version in error messages to 35. The first full-check attempt stopped on their old 34 literals.
- `cli/tests/play.rs`: the Reach claim still lists the exact added tile and is accepted. Inspect
  confirms the clan's alignment stays the same while its home becomes Red land, no join appears
  in the feed, and Standing is unchanged.

The complete `timeout 600 engine/check.sh` run passed at engine commit `4de5c1b`. All 32 browser
scripts passed, including `tests.mjs` and `civ.mjs`, and native and wasm agreed on all five digest
traces. The earlier attempts stopped at the core save pins and the CLI claim expectation before
reaching the browser suite. The fixes above cover both.

## Build-2

Build-3 can take `outlook::reach(w, civ).army_clan` and give its `order` directly. Its
`army` is absent on the raise order. Its `rival` is the current owner, so a freed clan is
an unaligned target. The rank is hex steps plus one for a rival's clan, then the home tile
and clan id. A tie for the same target goes to the lower army id. The capital guard is the
largest camp on the capital, with ties to the lower id. Land reach uses the planner's flood
fill. The gift and rival-land parts still use their own rules.

The spec now accounts for direct transfers by leaning. The engine records them as
`ClanLeft` with the receiving civ in `other`. Both views use that event to explain an
arrival by gifts or trade, as they use `ClanJoined` for an arrival from unaligned. The
page's `freed_turn` and `joined_turn` are the event turn. The main turn counter advances
after those events. The text view always includes clans freed by or from the player, even
outside market reach.

### Readings

| Line | Build-2 verdict and reading |
| --- | --- |
| D7 | Met. In `won.mjs`, Red's arrival at the Blue clan produces the freed panel line, the feed says Red freed it from Blue, and inspect returns `civ: null, freed: 8`. The clan cloth probe returns pale (`nearest: "none"`). The next end turn gives `civ: 8, freed: null` and the panel names the army win. With Blue led, the loss appears in Alerts and the panel says “Freed by Red”. The CLI test checks both freed lines at event turn 0 and Red's subsequent army-join line at event turn 1. |
| Goal (views) | Met. The player selects the army and presses Move to… through the page. The unaligned clan joins Red, the panel gives the army and turn as its reason, the feed says “won by Red's army standing on its home”, and inspect and cloth agree. The next march shows the one-turn intermediate state. The capital guard and the concrete move and raise actions are covered by the outlook tests. AI play and the small 2 march are later readings. |
| AC4 (words and Reach) | Met. Small 2 led as Red at turn 281 shows “raise a warrior to win clan 2 at (-13, 0)” and the legal raise order names tile 57. The capital at (-8, -6) is six hex steps from both clan 2's home and clan 429's home. Both are unaligned and tile 57 wins the tie over tile 307. The CLI test claims tile 307 independently and reads unchanged clan civ and Standing, Red land, and no join in the feed. No claim-joins-clan wording remains in the engine views. |
| AC1, AC2, AC5 and D1 (staged page) | Met. The script wins the unaligned clan and frees the Blue clan sharing its home. Blue's other clan keeps its civ when covered by the army's zone, then takes two turns under the army. The scout and both rival armies are still on their respective homes when the script confirms both clans stay unaligned. |

`www/play/all.mjs` discovers `won.mjs` alongside the other scripts. The script stages the
two build-1 fixtures through `play-stage.mjs` and makes the march, zone and end-turn inputs
through the browser. No sweep ran.

The first full run passed the Rust, digest, data, map and atlas checks. Of the 33 browser
scripts, only `art.mjs` failed because the new feed kind had no sound manifest entry. The
entry now reuses the sound for a clan leaving its civ, and the focused `art.mjs` run passes.

The final `timeout 600 engine/check.sh` passed at `e7df612` in about 5 minutes 30 seconds,
with all 33 browser scripts passing. `won.mjs` took 4.7 seconds and all five native and
Wasm digest traces agreed.

## Build-3

| Line | Build-3 verdict and reading |
| --- | --- |
| D8 control | Met for build-3. Each civ runs Reach, AI-led and idle in parallel. Text and JSON place all three beside that civ's final Standing and place from the unled game. The small 2 save runs to +200 and the staged test keeps four warriors at the capital while a second army wins the named clan. |
| D8 sweep reading | Not met in this step. Build-5 owns the seven-map run and its 21 rows in `readings.md`. |

`reach.md` records small 2 as Red at +200. Red wins with 46.9% Standing,
beside 32.9% with every civ on the AI and 28.7% with Red idle. Red wins 46
clans by army, frees 23 and loses 9 to rival armies, beside 2, 2 and 6 on the
AI control. Both `judge` and `play --game` open the save.

The clan motion counts use the first 200 judged turns. Gifts and trade
credit the receiving civ on direct transfers as well as joins from
unaligned. The sweep's motion comparison uses its no-army control.
`judge FILE` compares to the same map with every civ on the AI.

`timeout 600 engine/check.sh` passes at `8e71599`, including five
matching native/Wasm digest traces and all 33 browser scripts.

## Build-4

`canvas.md` holds the seven individual all-AI runs, five-turn answers, the three led comparisons,
and the watched small 2 game with screenshots. The AI part of the goal is met. D6 is not met in
full. Every survivor wins by army, but owners answer 14 of 78 reachable freeings within five
turns. Red's AI-led Standing beats idle on all three comparison maps, and the Reach margin
shrinks on each. The feed at +60 in watched small 2 has three winning civs and one freeing civ.

For build-5, `story auto` and `story idle` provide individual saves. The sweep still owns the
21-row reading. The planner has a six-turn clan horizon and weighs the actual paths of the
five best prospects, so the distant camps on medium 8 play for clans near home.

The full engine check passes with all 33 browser scripts and five matching native/Wasm traces.
Large 8 takes 29.592 to 30.862 ms/turn over the first 50 turns after the pick.

## Build-5

The small 2 page script raises one warrior, wins clan 2, returns to Red's capital for
provisions, then frees and wins Blue's clan 233 at the end of turns 293 and 294. The
turn-294 save shows the freed clan in the CLI's feed and unaligned list. Both screenshots
and the post-win Standing calculation are in [page.md](page.md).

D2 event evidence has a gap. `ClanFreed` records the attacking civ and previous owner
and names the army in its text, but has no `by` key in the event JSON. Reproduce with:

```sh
engine/target/release/sansfiat run --size small --seed 2 --turns 341 --events-json |
  jq '.events[] | select(.kind == "clanFreed") | {turn, clan, civ, other, by, has_by: has("by")}'
```

The returned events have `has_by: false`. The emitter is `free` in
`engine/core/src/won.rs`. The rule still frees by army and none of the observed war
or leaning transitions uses `by: land`. The build-5 brief leaves the emitter to
review. The evidence script records the missing field explicitly.

[Readings](readings.md) holds the 21 led rows, the sweep comparison, every observed
freeing and the five-turn answers, the claim-taken cases and 124 sampled army reasons.
The small 2 watched game shows all three civs joining clans by army, but only Gold
freeing them by +60. The five-turn answer count is 15/78 using standing on the home
or winning it back, versus 14/78 under build-4's narrower contest-or-win count.
The staged page records a freed clan recovering by Red's gifts.
