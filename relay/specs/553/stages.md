# #553 build-1: readings

## The control: `--no-beer` against this piece's parent

`sansfiat run --events-json` to the pick and 201 turns past it, `--no-beer`, against a build of `b34f248`
(main's engine), the seven maps at once, 34 s. All byte for byte.

| Map | Pick | Events | |
|---|---|---|---|
| large 8 | 308 | 12237 | identical |
| medium 8 | 279 | 5139 | identical |
| medium 9 | 293 | 5617 | identical |
| small 2 | 280 | 4030 | identical |
| small 3 | 178 | 1521 | identical |
| small 6 | 249 | 3717 | identical |
| small 9 | 248 | 3571 | identical |

## `beer.rs`

| Set | | capT200 | capTurns | atciv200 | share% | atcivAvg | caphomes | beerMade | starve% | people | joined |
|---|---|---|---|---|---|---|---|---|---|---|---|
| seven retro | off (= `probe.md`'s control) | 3 | 2.0 | 285 | 19.6 | 236 | 29 | 0 | 4.36 | 11148 | 442 |
| seven retro | **on** | 8 | 7.2 | 476 | 33.0 | 390 | 43 | 205 | 4.60 | 10847 | 600 |
| seven retro | sketch | 5 | 5.5 | 365 | 22.2 | 311 | 40 | 184 | 4.43 | 10780 | 581 |
| small 20-31 | off (= control) | 3 | 3.1 | 450 | 26.0 | 413 | 31 | 0 | 4.64 | 9073 | 608 |
| small 20-31 | **on** | 5 | 5.4 | 503 | 29.5 | 463 | 43 | 139 | 4.92 | 9079 | 682 |
| small 20-31 | sketch | 7 | 5.8 | 524 | 30.7 | 462 | 42 | | 4.56 | 8991 | 673 |

## `watch.rs 9 2 small` (Gold)

`off` stays at 1 clan. `on`: feast 0.20 at +2, 9 clans at +5 (80, 81, 231, 245, 310, 319, 329, 330), 16 at +6, 17 at +9
with 382 and 383 unaligned, feast 0.38 and 6 homes on the capital at +12: `probe.md`'s table, clan for clan.

## The gap on the retro maps

The small set and the watch read as the sketch. The seven retro maps read above it (390 clans as a mean over the turns
against 311). The sketch itself is chaotic there: moving `HOLD`, `GRAIN`, `DAYB` or `GIFT` by a millionth gives 312 to
420 at +200 and 296 to 333 over the turns. The port is outside that band, so each departure was undone alone, at
this draw:

| Undone | retro atciv200 / atcivAvg | small 20-31 |
|---|---|---|
| nothing (as built) | 476 / 390 | 503 / 463 |
| `home_toward` spends the brewing days | 485 / 392 | 501 / 463 |
| the feast is given before the food gift | 470 / 389 | 535 / 473 |
| brewing is a row, not days off the top | 404 / 343 | 485 / 449 |

It is the row. As a row, brewing takes its share of the walkers off the other jobs as digging does, so their walks cost
less; the sketch only took the days. This is what build-1's brief asks for. Starving is 0.24 to 0.28 points over the
control.

## The draw

The sketch's `DRAW=20` was 20 labour units, which is 15 `DAY`, not the 20 `DAY` the brief's table gave. At 20 `DAY` the
watch brought clans a turn early (9 at +4, 22 at +9) and the retro maps read 500 / 386, the small set 583 / 504.
`FEAST.draw` is `15.0 * DAY`.

## `checks.md`, build-1's lines

The page side is build-2's; no page script for beer ran here. `engine/check.sh` passes (exit 0).

| Line | | Reading |
|---|---|---|
| Goal | met in the engine | small 9, no order given: the feed reads "Gold holds a feast at (-6, 10): 1 clan drinks its beer" at turn 250, and 9 clans have come by +5 (`watch.rs`) |
| AC1 | support met, page not run | `beer-is-not-eaten`: a starving clan's 5 beer is 3.5 after a turn |
| D1 | met | `core/tests/beer.rs`: grain falls by the beer made; spoil 0.3 against 0.1; `eat_by_diet`, `take` and a store's food total leave beer |
| D2 | met | a `Brew` row: its 2 days come out of gathering and fields, the total unchanged; none unsettled, without fields, starving or with beer off; `home_toward` spends them |
| D3 | support met, page not run | a stranger's leaning is `gift_leaning(FEAST.worth × beer share)`, above the same weight in food |
| D4 | met | a festival's worth rises by `FEAST.draw` at feast 1 and not at 0; `feast-draws-a-clan` |

A loaded world (`a_loaded_world_runs_on_as_the_saved_one_does`) keeps the saved one's digest for 10 turns.
