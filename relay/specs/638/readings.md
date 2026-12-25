# #638 build-5 readings (benchmark #653)

The readings are for the built piece on `relay/653` and its benchmark base
`origin/relay/638-base`. The page uses the actual Small 2 pick. The event audit
covers the seven retro maps for 200 turns after the pick, with all civs on the AI.
[Page readings](page.md) show the live march, feed, inspect and text view, the
60-turn watch and the staged gift case. [The script](page-small2.mjs) exits zero
on this branch when the campaign and gift assertions hold.

## Lines read in this step

| Line | Reading | Evidence |
|---|---|---|
| Goal | Met | Red's one-warrior army 468 wins clan 2 on turn 284 and frees Blue's clan 284 on turn 309 before winning it on 310. Panel, feed and text view name the cause and the one-turn wait. All 21 AI civs win clans by army across the seven maps. |
| AC1 | Met | Clan 2 changes civ and cloth on the arrival turn. Across the seven maps 403 army joins, with at least one for every civ. |
| AC2 | Met | Clan 284 gives civ null, freed 453 and pale cloth on 309 and civ 453, freed null on 310. There are 59 freeings in the audit, 58 followed by an army join within the window (45 on the next turn). The earlier stage covers separated turns and competing armies. |
| AC3 | Met | Clan 2 stays Red's on state turn 296, ten End turns after the warrior leaves, with no army on its home. |
| AC4 | Met | Claiming clan 429's home sets land 453, civ null and freed null. No join feed line; Reach names a warrior. All seven maps have zero land-caused joins after the pick, beside 19–54 approximate base joins per map. |
| AC6 | Met | 21/21 pick Standing shares match base.md to 0.1%. Red's pick sums 165.546 of 771.655 people (21.5%); the live page at turn 311 sums 281.489 of 953.738 (29.5%) and the tooltip names clans and units. Raising leaves the displayed share unchanged. |
| D1 | Met | The arrival and two-turn rival win hold on the live map; the shared-home and zone assertions hold in the prior stage. The 403 army joins and 59 freeings in the audit have the specified cause. |
| D2 | Met | The only post-pick join causes are army (403), gift (3), trade (8); the only leave causes are gift (2) and trade (1). No land cause. Each freeing names the attacking and former civ. The prior source scan and AC3 give the other paths and persistence. |
| D3 | Met | The 39 clan-home rows in the ClaimTaken audit change through the separate win step (33 freeings, 6 army joins). In 14 cut-off homes land becomes unclaimed, the clan keeps its civ and no rival army ends there. Small 2 turn 298, clan 536 remains Gold's as tile 229 loses Gold land. The earlier isolated claim-step test holds. |
| D4 | Met | There are 3 gift and 8 trade ClanJoined events (with 2 gift and 1 trade direct ClanLeft transfers) beside the rough base's 7 and 9 joins. In the staged page Blue frees clan 12 from Red at its market on turn 0; after Red raises its gift to 20, the clan joins Red by gift on turn 2 and clears freed. No army stands on the home. |
| D5 | Met | As AC6. Standing matches at all seven picks and raising the warrior leaves it unchanged on the page. |
| D6 | Not met | Every civ wins by army and AI-led exceeds idle on 16/21 civs, up from 13/21 on the base. The three m5 Reach margins contract from 55.7, 25.0 and 35.6 pp to 6.9, 11.0 and 4.3 pp. However only 21/58 reachable losses are answered at the freed tile or with a return to the former owner within five turns (20/58 following a moving clan). In the 60-turn watch Red wins 6 clans but frees none; Blue wins 8 and frees 2, Gold wins 9 and frees 3. Latest objective notes are 110/147 and 46/67. |
| D7 | Met | At turn 309 the live clan panel says “Freed by you: one more turn with an army on its home makes it yours”; the feed, inspect and CLI text say it too. See the second shot in page.md. |
| D8 | Met | 21 complete rows with Reach, AI-led, idle and unled Standing and place in the archived sweep, with the two base led controls beside them. |

The build-4 canvas records 19/58 contested or won back. This audit counts any former
owner's camp ending on the freed tile or a join back within five turns, as build-5 asks,
so it counts two additional visits. Neither reading meets the majority threshold.

## Sweep against the benchmark base

The previous build-5 session ran `sansfiat sweep --judge --json` on the piece and
on a separate worktree of `origin/relay/638-base` (the fe5fe53 engine). The complete
reports are [base.json.gz](base.json.gz) and [piece.json.gz](piece.json.gz).
This session unpacked both and ran `sansfiat judge --compare base.json piece.json`
using the piece CLI. The reports contain seven maps, no panics, and identical picks.
Their recorded times are 524.85 s and 639.66 s.

## Led games at their own endings

| Map | Civ | Reach | AI-led | Idle | Unled | Base AI-led | Base idle |
|---|---|---|---|---|---|---|---|
| small 2 | Red 453 | 45.0% (1) | 38.2% (1) | 19.8% (3) | 35.7% (1) | 34.2% (1) | 28.7% (2) |
| small 2 | Blue 454 | 27.0% (2) | 0.0% (3) | 0.0% (3) | 33.3% (2) | 0.0% (3) | 0.0% (3) |
| small 2 | Gold 455 | 10.3% (3) | 10.4% (3) | 0.0% (3) | 7.7% (3) | 10.6% (3) | 0.0% (3) |
| small 3 | Red 174 | 45.6% (1) | 26.4% (1) | 10.0% (2) | 26.4% (1) | 0.0% (3) | 0.0% (3) |
| small 3 | Blue 175 | 9.2% (2) | 22.8% (2) | 6.5% (3) | 22.6% (2) | 27.9% (2) | 5.6% (2) |
| small 3 | Gold 176 | 10.2% (3) | 0.0% (3) | 0.0% (3) | 8.3% (3) | 0.0% (3) | 0.0% (3) |
| small 6 | Red 410 | 39.4% (1) | 28.5% (1) | 0.0% (3) | 38.2% (1) | 0.0% (3) | 0.0% (3) |
| small 6 | Blue 411 | 15.1% (3) | 15.3% (3) | 0.0% (3) | 18.4% (3) | 0.0% (3) | 0.0% (3) |
| small 6 | Gold 412 | 10.6% (3) | 24.4% (2) | 9.4% (3) | 21.7% (2) | 0.0% (2) | 8.9% (2) |
| small 9 | Red 347 | 13.2% (3) | 11.9% (3) | 0.0% (3) | 27.8% (1) | 0.0% (3) | 0.0% (3) |
| small 9 | Blue 348 | 19.6% (2) | 14.8% (2) | 9.8% (3) | 15.3% (2) | 16.3% (3) | 10.3% (2) |
| small 9 | Gold 349 | 51.3% (1) | 0.0% (3) | 7.5% (3) | 0.0% (3) | 35.0% (1) | 16.4% (2) |
| medium 8 | Red 744 | 22.3% (1) | 18.0% (1) | 10.7% (1) | 18.2% (1) | 15.5% (1) | 9.8% (1) |
| medium 8 | Blue 745 | 7.6% (2) | 7.1% (3) | 3.2% (3) | 8.7% (2) | 3.5% (3) | 3.2% (3) |
| medium 8 | Gold 746 | 7.5% (3) | 17.9% (1) | 7.0% (3) | 7.4% (3) | 7.5% (2) | 6.9% (2) |
| medium 9 | Red 590 | 6.9% (3) | 11.0% (3) | 5.3% (3) | 10.7% (3) | 8.6% (3) | 5.5% (3) |
| medium 9 | Blue 591 | 17.3% (2) | 18.6% (2) | 10.0% (3) | 19.6% (2) | 14.2% (2) | 12.0% (2) |
| medium 9 | Gold 592 | 23.6% (1) | 24.6% (1) | 3.3% (3) | 22.3% (1) | 19.2% (1) | 4.8% (3) |
| large 8 | Red 1599 | 4.5% (3) | 7.8% (2) | 4.3% (2) | 8.8% (2) | 8.3% (1) | 4.2% (2) |
| large 8 | Blue 1600 | 6.7% (3) | 0.0% (3) | 0.5% (3) | 18.9% (1) | 8.3% (1) | 0.0% (3) |
| large 8 | Gold 1601 | 2.9% (3) | 0.0% (3) | 1.2% (3) | 0.2% (3) | 0.0% (3) | 0.0% (3) |

Each cell gives Standing and place. Equal shares share the better place. The base
has no Reach column. The unled game runs on until +200 or the game ends, whichever
is later. Its led-table result uses the game ending.

## Judge totals

| Score | Base | Piece |
|---|---|---|
| Top Standing at +200 (mean) | 25.7% | 26.8% |
| Aligned Standing at +200 (mean) | 40.5% | 52.8% |
| Lead changes | 9 | 16 |
| Maps with a lead change | 5 | 5 |
| Mean spread at +100 | 21.0% | 18.7% |
| Mean spread at +200 | 21.7% | 19.3% |
| Swings | 14 | 16 |
| No-claims lead changes | 5 | 17 |
| No-claims maps with lead change | 2 | 6 |
| Games ending early | 1 | 0 |
| Maps | 7 | 7 |
| Mean turns to end | 205.0 | 228.6 |
| Capitals fallen | 5 | 2 |
| No-fight early ends | 0 | 0 |
| No-fight mean turns to end | 228.6 | 228.6 |
| No-fight capitals fallen | 0 | 0 |
| Pre-games ended by centres | 7 | 7 |
| Panics | 0 | 0 |
| Digest mismatches | 0 | 0 |
| AI orders per 100 turns | 66.58 | 172.20 |
| Levers repeated | 4.43 | 5.86 |
| Camps kept | 16 | 5 |
| Camps lost | 27 | 140 |
| Warriors starved | 124 | 306 |
| People vs no-army control | 98.6% | 97.6% |
| Clans changing civ (turn-to-turn) | 346 | 556 |
| People changing civ (turn-to-turn) | 1975.5 | 3800.4 |
| Land changed (tile-turns) | 703 | 1185 |
| ClanJoined events | 282 | 419 |
| ClanLeft events | 18 | 3 |
| Tiles taken in claims | 56 | 131 |

The aligned share rises 12.3 percentage points, and top share rises 1.1 points.
Lead changes rise by seven and the mean +200 spread shrinks by 2.4 points.
The pre-game ends by centres on all seven maps on both branches.

## Led totals

| Score | Base | Piece |
|---|---|---|
| Games | 21 | 21 |
| AI-led mean Standing | 10.0% | 14.2% |
| Idle mean Standing | 5.5% | 5.2% |
| AI-led above idle | 13 | 16 |
| AI-led mean margin over idle | 4.4 pp | 9.0 pp |
| AI-led place changed | 15 | 17 |
| AI-led changes of place | 42 | 69 |
| AI-led lead changes | 44 | 47 |
| AI-led early / fell | 8 | 5 |
| AI-led wins | 6 | 6 |
| Idle place changed | 14 | 15 |
| Idle changes of place | 24 | 33 |
| Idle lead changes | 18 | 27 |
| Idle early / fell | 9 | 6 |
| Idle wins | 1 | 1 |
| Reach mean Standing | — | 18.9% |
| Reach above AI-led | — | 12 |
| Reach mean margin over AI-led | — | 4.7 pp |
| Reach place changed | — | 17 |
| Reach changes of place | — | 41 |
| Reach lead changes | — | 30 |
| Reach early / fell | — | 0 |
| Reach wins | — | 6 |

## Ends and health per map

| Map | Pick | Base end | Piece end | Base health | Piece health |
|---|---|---|---|---|---|
| small 2 | 281 | limit +200, 1 falls | limit +200, 0 falls | centres, 0 mismatch | centres, 0 mismatch |
| small 3 | 179 | limit +200, 1 falls | limit +200, 0 falls | centres, 0 mismatch | centres, 0 mismatch |
| small 6 | 250 | conquest +35, 2 falls | limit +200, 0 falls | centres, 0 mismatch | centres, 0 mismatch |
| small 9 | 249 | limit +200, 0 falls | limit +200, 1 falls | centres, 0 mismatch | centres, 0 mismatch |
| medium 8 | 280 | limit +250, 0 falls | limit +250, 0 falls | centres, 0 mismatch | centres, 0 mismatch |
| medium 9 | 294 | limit +250, 0 falls | limit +250, 0 falls | centres, 0 mismatch | centres, 0 mismatch |
| large 8 | 309 | limit +300, 1 falls | limit +300, 1 falls | centres, 0 mismatch | centres, 0 mismatch |

## The m5 Reach readings, civ 1

| Map | m5 Reach | m5 AI | m5 margin | Benchmark base AI-led | Piece Reach | Piece AI-led | Piece margin |
|---|---|---|---|---|---|---|---|
| small 2 | 89.5% | 33.8% | 55.7 pp | 34.2% | 45.0% | 38.2% | 6.9 pp |
| small 6 | 51.7% | 26.7% | 25.0 pp | 0.0% | 39.4% | 28.5% | 11.0 pp |
| medium 8 | 51.9% | 16.3% | 35.6 pp | 15.5% | 22.3% | 18.0% | 4.3 pp |

The three recorded m5 Reach margins contract. The m5 numbers are the supplied
player readings. The base comparison remains the archived fe5fe53 benchmark, which
does not run Reach.

## Sweep motion at the sweep horizon

| Map | Base changed | Piece changed | Base ClanJoined | Piece ClanJoined | Army wins | Freed | Gift joins/transfers | Trade joins/transfers | No-army wins |
|---|---|---|---|---|---|---|---|---|---|
| small 2 | 61 | 40 | 33 | 30 | 30 | 10 | 0 | 1 | 0 |
| small 3 | 57 | 37 | 55 | 32 | 32 | 7 | 0 | 0 | 0 |
| small 6 | 74 | 95 | 37 | 76 | 73 | 20 | 1 | 2 | 0 |
| small 9 | 40 | 159 | 52 | 91 | 86 | 18 | 2 | 4 | 0 |
| medium 8 | 21 | 33 | 21 | 33 | 33 | 0 | 0 | 0 | 0 |
| medium 9 | 31 | 51 | 38 | 50 | 50 | 2 | 0 | 0 | 0 |
| large 8 | 62 | 141 | 46 | 107 | 104 | 2 | 2 | 2 | 0 |

The sweep scores motion through at least +200 and carries medium and large games to
their limits (+250 and +300). The event audit below takes exactly +200 on each map.
The judge includes direct gift/trade transfers recorded by ClanLeft in its clan-motion
cause count. Its `land_joins` field counts new allegiance matching land ownership
at the end of a turn (223 on the base, 80 on the piece), so the zero-land-cause
check uses events from the audit.

## All-AI event audit

Each map uses `sansfiat run --events-json` to pick +200. Event turns run from pick
through pick +199. A state at turn N+1 includes the events of turn N. The
base.md event cut starts around the pick at its first join, so the base motion
is approximate. A cause omitted from a count is zero.

## Clan motion

| Map | Piece joins | Piece leaves | Piece freeings | Base land joins | Base land leaves | Base gift / trade joins | Claims taken piece / base | Falls piece / base |
|---|---|---|---|---|---|---|---|---|
| small 2 | army 30 | trade 1 | 10 | 30 | 8 | 1 / 1 | 13 / 14 | 0 / 1 |
| small 3 | army 32 | none | 7 | 54 | 3 | 0 / 0 | 3 / 5 | 0 / 1 |
| small 6 | army 73, gift 1, trade 2 | none | 20 | 28 | 4 | 0 / 6 | 17 / 3 | 0 / 2 |
| small 9 | army 86, gift 1, trade 4 | gift 1 | 18 | 45 | 1 | 5 / 0 | 26 / 5 | 1 / 0 |
| medium 8 | army 32 | none | 0 | 19 | 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| medium 9 | army 50 | none | 2 | 35 | 0 | 1 / 0 | 0 / 0 | 0 / 0 |
| large 8 | army 100, gift 1, trade 2 | gift 1 | 2 | 41 | 2 | 0 / 2 | 2 / 6 | 1 / 1 |

## Standing at the pick

| Map | Pick | Piece Red / Blue / Gold | Base Red / Blue / Gold | Shares that match | Pre-game ends by |
|---|---|---|---|---|---|
| small 2 | 281 | 21.5% / 21.2% / 8.4% | 21.5% / 21.2% / 8.4% | 3 | centres |
| small 3 | 179 | 13.7% / 6.4% / 5.4% | 13.7% / 6.4% / 5.4% | 3 | centres |
| small 6 | 250 | 11.5% / 9.6% / 10.0% | 11.5% / 9.6% / 10.0% | 3 | centres |
| small 9 | 249 | 9.9% / 6.3% / 13.6% | 9.9% / 6.3% / 13.6% | 3 | centres |
| medium 8 | 280 | 5.9% / 3.8% / 4.2% | 5.9% / 3.8% / 4.2% | 3 | centres |
| medium 9 | 294 | 7.6% / 5.1% / 5.1% | 7.6% / 5.1% / 5.1% | 3 | centres |
| large 8 | 309 | 2.6% / 4.3% / 2.6% | 2.6% / 4.3% / 2.6% | 3 | centres |

## Army campaigns by civ

| Map | Civ | Army wins | Freeings | Losses | Reachable losses | Answered | Answered within reach | Following moving home within reach | At +200 |
|---|---|---|---|---|---|---|---|---|---|
| small 2 | Red 453 | 11 | 3 | 3 | 3 | 0 | 0 | 0 | 35.7% |
| small 2 | Blue 454 | 10 | 4 | 3 | 3 | 1 | 1 | 1 | 33.3% |
| small 2 | Gold 455 | 9 | 3 | 4 | 4 | 2 | 2 | 2 | 7.7% |
| small 3 | Red 174 | 15 | 5 | 2 | 2 | 0 | 0 | 0 | 26.4% |
| small 3 | Blue 175 | 14 | 2 | 5 | 4 | 0 | 0 | 0 | 22.6% |
| small 3 | Gold 176 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 8.3% |
| small 6 | Red 410 | 42 | 11 | 9 | 9 | 3 | 3 | 3 | 38.2% |
| small 6 | Blue 411 | 12 | 4 | 0 | 0 | 0 | 0 | 0 | 18.4% |
| small 6 | Gold 412 | 19 | 5 | 11 | 11 | 4 | 4 | 4 | 21.7% |
| small 9 | Red 347 | 35 | 12 | 6 | 6 | 6 | 6 | 6 | 27.8% |
| small 9 | Blue 348 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 15.3% |
| small 9 | Gold 349 | 41 | 6 | 12 | 12 | 4 | 4 | 4 | fell |
| medium 8 | Red 744 | 24 | 0 | 0 | 0 | 0 | 0 | 0 | 18.1% |
| medium 8 | Blue 745 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 8.7% |
| medium 8 | Gold 746 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 7.1% |
| medium 9 | Red 590 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 10.6% |
| medium 9 | Blue 591 | 16 | 1 | 1 | 1 | 0 | 0 | 0 | 19.6% |
| medium 9 | Gold 592 | 21 | 1 | 1 | 1 | 0 | 0 | 0 | 22.8% |
| large 8 | Red 1599 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 8.7% |
| large 8 | Blue 1600 | 60 | 1 | 1 | 1 | 1 | 1 | 0 | 18.6% |
| large 8 | Gold 1601 | 13 | 1 | 1 | 1 | 0 | 0 | 0 | fell |

Former owners answer 21 of 58 losses with an army within five turns' walk. Following the clan if it moves its home gives 20 of 58.

Reach uses the army's cheapest land/pass path at the end of the freeing turn, from
zero banked walking labour. It prices terrain, rivers and trails. It gives an
army credit for the walk even when supply or a rival might stop it. An answer
is a former owner's army on the freed tile at the end of a later turn, or a join back
to that civ. A dash in the next-join column means no join in the 200-turn window.

## Every freeing and what follows

| Map | Event turn | Clan | Freed by | Lost by | Next join | Army / turns within 5 | Former army on freed tile | Former army on current home | Joined former civ | Turns observed |
|---|---|---|---|---|---|---|---|---|---|---|
| small 2 | 286 | 494 | Gold | Blue | Gold, army, +1 | 467 in 5, 482 in 3 | — | — | — | 5 |
| small 2 | 291 | 501 | Gold | Red | — | 474 in 5, 491 in 4, 499 in 5, 514 in 5 | — | — | — | 5 |
| small 2 | 294 | 485 | Gold | Red | Gold, army, +2 | 474 in 5, 491 in 5, 499 in 5, 514 in 5, 518 in 5 | — | — | — | 5 |
| small 2 | 298 | 502 | Blue | Gold | Gold, army, +1 | 468 in 1, 472 in 2, 476 in 2, 483 in 2, 492 in 2 | +1, +3 | +1, +3 | +1, +3 | 5 |
| small 2 | 300 | 502 | Blue | Gold | Gold, army, +1 | 468 in 1, 472 in 2, 476 in 2, 483 in 2, 492 in 2 | +1 | +1 | +1 | 5 |
| small 2 | 373 | 523 | Red | Blue | Red, army, +1 | 520 in 3, 533 in 3, 558 in 3, 562 in 3, 626 in 3 | — | — | — | 5 |
| small 2 | 424 | 461 | Red | Blue | Red, army, +1 | 533 in 1, 558 in 1, 562 in 1, 661 in 1, 662 in 1 | +4, +5 | +4, +5 | +5 | 5 |
| small 2 | 428 | 461 | Blue | Red | Blue, army, +1 | 474 in 3, 491 in 3, 629 in 3, 630 in 3, 632 in 3 | — | — | — | 5 |
| small 2 | 465 | 692 | Blue | Gold | Blue, army, +1 | 468 in 2, 476 in 3, 709 in 3, 711 in 3, 713 in 3 | — | — | — | 5 |
| small 2 | 473 | 19 | Red | Gold | Red, army, +1 | 468 in 2, 476 in 4, 709 in 4, 711 in 4, 720 in 2 | — | — | — | 5 |
| small 3 | 194 | 221 | Red | Blue | Red, army, +1 | 189 in 5, 194 in 5 | — | — | — | 5 |
| small 3 | 202 | 230 | Red | Blue | Red, army, +1 | — | — | — | — | 5 |
| small 3 | 236 | 19 | Red | Blue | Red, army, +1 | 189 in 2, 194 in 3, 205 in 2, 247 in 2 | — | — | — | 5 |
| small 3 | 236 | 166 | Red | Blue | Red, army, +1 | 189 in 2, 194 in 3, 205 in 2, 247 in 2 | — | — | — | 5 |
| small 3 | 238 | 42 | Red | Blue | Red, army, +1 | 189 in 3, 194 in 3, 205 in 3, 247 in 3, 249 in 3 | — | — | — | 5 |
| small 3 | 247 | 19 | Blue | Red | Blue, army, +2 | 183 in 3, 196 in 5, 248 in 3, 250 in 2 | — | — | — | 5 |
| small 3 | 294 | 42 | Blue | Red | Blue, army, +1 | 183 in 2, 196 in 2, 248 in 2, 257 in 2, 260 in 2 | — | — | — | 5 |
| small 6 | 259 | 324 | Blue | Red | Blue, army, +1 | 417 in 4, 422 in 2, 437 in 4, 445 in 3, 449 in 4 | — | — | — | 5 |
| small 6 | 268 | 476 | Blue | Red | Blue, army, +1 | 417 in 3, 422 in 3, 437 in 3, 445 in 2, 449 in 2 | — | — | — | 5 |
| small 6 | 278 | 488 | Blue | Red | Red, army, +2 | 417 in 2, 422 in 1, 445 in 1, 449 in 1 | +1, +2 | +1, +2 | +2 | 5 |
| small 6 | 284 | 518 | Blue | Red | Blue, army, +1 | 417 in 5, 422 in 4, 445 in 4, 449 in 5, 512 in 5 | — | — | — | 5 |
| small 6 | 308 | 511 | Red | Gold | Red, army, +1 | 419 in 4, 424 in 2, 427 in 3, 428 in 3, 467 in 3 | — | — | — | 5 |
| small 6 | 311 | 509 | Red | Gold | Gold, army, +2 | 419 in 2, 424 in 1, 427 in 3, 428 in 3, 467 in 3 | +2 | +2 | +2 | 5 |
| small 6 | 311 | 542 | Red | Gold | Red, army, +1 | 419 in 4, 424 in 2, 427 in 4, 428 in 4, 467 in 4 | — | — | — | 5 |
| small 6 | 313 | 507 | Red | Gold | Red, army, +1 | 419 in 2, 427 in 4, 428 in 4, 467 in 4 | — | — | — | 5 |
| small 6 | 317 | 322 | Red | Gold | Red, army, +1 | 419 in 5, 427 in 5, 428 in 5, 467 in 5, 549 in 5 | — | — | — | 5 |
| small 6 | 318 | 509 | Red | Gold | Red, army, +1 | 419 in 3, 427 in 3, 428 in 3, 467 in 3, 549 in 3 | +3 | +3 | — | 5 |
| small 6 | 318 | 545 | Red | Gold | Red, army, +1 | 419 in 5, 427 in 4, 428 in 4, 467 in 4, 549 in 4 | — | — | — | 5 |
| small 6 | 320 | 255 | Red | Gold | Red, army, +1 | 419 in 4, 427 in 5, 428 in 5, 467 in 5, 549 in 5 | — | — | — | 5 |
| small 6 | 320 | 506 | Red | Gold | Red, army, +1 | 419 in 2, 427 in 3, 428 in 3, 467 in 3, 549 in 3 | — | — | — | 5 |
| small 6 | 321 | 509 | Gold | Red | Red, army, +1 | 417 in 3, 422 in 2, 445 in 1, 449 in 1, 512 in 3 | +1, +2 | +1, +2 | +1 | 5 |
| small 6 | 339 | 585 | Gold | Red | Red, army, +3 | 417 in 3, 422 in 2, 445 in 1, 449 in 1, 569 in 1 | +3, +4 | +3 | +3 | 5 |
| small 6 | 344 | 482 | Red | Gold | Red, army, +1 | 419 in 2, 427 in 2, 428 in 2, 467 in 2, 549 in 2 | +2, +3 | +2, +3 | +3 | 5 |
| small 6 | 344 | 582 | Red | Gold | Red, army, +1 | 419 in 2, 427 in 2, 428 in 2, 467 in 2, 549 in 2 | +2, +3 | +2, +3 | +3 | 5 |
| small 6 | 346 | 482 | Gold | Red | Gold, army, +1 | 417 in 4, 422 in 1, 445 in 2, 449 in 3, 569 in 3 | — | — | — | 5 |
| small 6 | 346 | 582 | Gold | Red | Gold, army, +1 | 417 in 4, 422 in 1, 445 in 2, 449 in 3, 569 in 3 | — | — | — | 5 |
| small 6 | 354 | 585 | Gold | Red | Gold, army, +1 | 417 in 4, 422 in 2, 445 in 2, 449 in 2, 569 in 2 | — | — | — | 5 |
| small 9 | 255 | 86 | Red | Gold | Red, army, +1 | 373 in 4 | — | — | — | 5 |
| small 9 | 257 | 134 | Red | Gold | Red, army, +1 | 373 in 3, 392 in 1 | — | — | — | 5 |
| small 9 | 257 | 173 | Red | Gold | Red, army, +1 | 373 in 4, 392 in 2 | — | — | — | 5 |
| small 9 | 280 | 134 | Gold | Red | Gold, army, +1 | 362 in 3, 366 in 3, 371 in 3, 423 in 3, 445 in 3 | +3, +4 | +3, +4 | +4 | 5 |
| small 9 | 283 | 134 | Red | Gold | Red, army, +1 | 466 in 2, 468 in 3 | — | — | — | 5 |
| small 9 | 291 | 80 | Red | Gold | Gold, army, +4 | 468 in 4, 479 in 3 | +4 | +4 | +4 | 5 |
| small 9 | 296 | 80 | Red | Gold | Red, army, +1 | 468 in 1, 479 in 1, 498 in 2 | — | — | — | 5 |
| small 9 | 298 | 81 | Red | Gold | Gold, army, +2 | 479 in 1, 498 in 4 | +2 | +2 | +2 | 5 |
| small 9 | 304 | 80 | Gold | Red | Gold, army, +1 | 371 in 4, 445 in 4, 514 in 1, 516 in 2 | +4 | +4 | — | 5 |
| small 9 | 306 | 134 | Gold | Red | Gold, army, +1 | 371 in 1, 445 in 3, 514 in 3, 516 in 3, 520 in 3 | +3, +4 | +3, +4 | +4 | 5 |
| small 9 | 308 | 80 | Red | Gold | Gold, army, +1 | 479 in 5, 498 in 4, 515 in 1, 519 in 5, 521 in 5 | +1 | +1 | +1 | 5 |
| small 9 | 309 | 134 | Red | Gold | Red, army, +1 | 479 in 5, 498 in 3, 515 in 1, 519 in 4, 521 in 5 | — | — | — | 5 |
| small 9 | 311 | 80 | Red | Gold | Gold, army, +6 | 479 in 4, 498 in 4, 515 in 1, 519 in 4, 521 in 4 | — | — | — | 5 |
| small 9 | 317 | 186 | Red | Gold | Gold, army, +1 | 479 in 1, 498 in 4, 515 in 4, 519 in 5, 521 in 5 | +1 | +1 | +1 | 5 |
| small 9 | 321 | 86 | Gold | Red | Red, army, +2 | 371 in 1, 445 in 1, 514 in 3, 516 in 2, 520 in 2 | +2, +3 | +2, +3 | +2 | 5 |
| small 9 | 325 | 134 | Gold | Red | Red, army, +2 | 371 in 1, 445 in 1, 514 in 3, 516 in 2, 520 in 2 | +2 | +2 | +2 | 5 |
| small 9 | 329 | 86 | Gold | Red | Red, army, +2 | 371 in 1, 445 in 1, 514 in 1, 516 in 2, 520 in 2 | +2, +5 | +2, +5 | +2 | 5 |
| small 9 | 332 | 80 | Red | Gold | Red, army, +1 | 479 in 1, 549 in 3, 551 in 4, 559 in 4 | — | — | — | 5 |
| medium 9 | 348 | 260 | Blue | Gold | Blue, army, +3 | 603 in 4, 623 in 4, 813 in 2, 866 in 3, 872 in 3 | — | — | — | 5 |
| medium 9 | 366 | 260 | Gold | Blue | Gold, army, +1 | 622 in 3, 649 in 4, 856 in 3, 859 in 3, 902 in 3 | — | — | — | 5 |
| large 8 | 315 | 1630 | Gold | Blue | Gold, army, +1 | 1619 in 3, 1634 in 3, 1652 in 1, 1667 in 4, 1698 in 2 | +1 | — | — | 5 |
| large 8 | 318 | 264 | Blue | Gold | Blue, army, +4 | 1620 in 1, 1635 in 4, 1653 in 2, 1668 in 2, 1684 in 3 | — | — | — | 5 |

Each row below names a clan on the taken tile at the beginning or end of the
event turn. Same-turn events show where the separate army or leaning rule
also acts. A claim without a clan on its taken tile has no row here.

## ClaimTaken on a clan home

| Map | Event turn | Taken tile | Army | Land lost by | Taken by | Clan | Civ at turn N | Civ at N+1 | Other event |
|---|---|---|---|---|---|---|---|---|---|
| small 2 | 298 | 204 | 533 | Gold | Blue | 502 | Gold | unaligned | clanFreed |
| small 2 | 300 | 204 | 542 | Gold | Blue | 502 | Gold | unaligned | clanFreed |
| small 2 | 374 | 228 | 474 | Gold | Red | 523 | unaligned | Red | clanJoined by army |
| small 2 | 424 | 346 | 474 | Blue | Red | 461 | Blue | unaligned | clanFreed |
| small 2 | 465 | 231 | 533 | Gold | Blue | 692 | Gold | unaligned | clanFreed |
| small 2 | 473 | 44 | 474 | Gold | Red | 19 | Gold | unaligned | clanFreed |
| small 3 | 236 | 307 | 180 | Blue | Red | 19 | Blue | unaligned | clanFreed |
| small 3 | 236 | 307 | 180 | Blue | Red | 166 | Blue | unaligned | clanFreed |
| small 3 | 294 | 249 | 194 | Red | Blue | 42 | Red | unaligned | clanFreed |
| small 6 | 278 | 564 | 423 | Red | Blue | 488 | Red | unaligned | clanFreed |
| small 6 | 308 | 204 | 449 | Gold | Red | 511 | Gold | unaligned | clanFreed |
| small 6 | 311 | 206 | 449 | Gold | Red | 509 | Gold | unaligned | clanFreed |
| small 6 | 313 | 260 | 445 | Gold | Red | 507 | Gold | unaligned | clanFreed |
| small 6 | 317 | 292 | 422 | Gold | Red | 322 | Gold | unaligned | clanFreed |
| small 6 | 318 | 261 | 445 | Gold | Red | 545 | Gold | unaligned | clanFreed |
| small 6 | 318 | 206 | 449 | Gold | Red | 509 | Gold | unaligned | clanFreed |
| small 6 | 320 | 234 | 445 | Gold | Red | 506 | Gold | unaligned | clanFreed |
| small 6 | 344 | 110 | 422 | Gold | Red | 482 | Gold | unaligned | clanFreed |
| small 6 | 344 | 110 | 422 | Gold | Red | 582 | Gold | unaligned | clanFreed |
| small 6 | 354 | 208 | 419 | Red | Gold | 585 | Red | unaligned | clanFreed |
| small 9 | 255 | 353 | 371 | Gold | Red | 86 | Gold | unaligned | clanFreed |
| small 9 | 291 | 236 | 423 | Gold | Red | 80 | Gold | unaligned | clanFreed |
| small 9 | 295 | 236 | 479 | Red | Gold | 80 | unaligned | Gold | clanJoined by army |
| small 9 | 296 | 236 | 362 | Gold | Red | 80 | Gold | unaligned | clanFreed |
| small 9 | 298 | 291 | 362 | Gold | Red | 81 | Gold | unaligned | clanFreed |
| small 9 | 300 | 291 | 479 | Red | Gold | 81 | unaligned | Gold | clanJoined by army |
| small 9 | 304 | 236 | 515 | Red | Gold | 80 | Red | unaligned | clanFreed |
| small 9 | 306 | 293 | 515 | Red | Gold | 134 | Red | unaligned | clanFreed |
| small 9 | 308 | 236 | 371 | Gold | Red | 80 | Gold | unaligned | clanFreed |
| small 9 | 311 | 236 | 445 | Gold | Red | 80 | Gold | unaligned | clanFreed |
| small 9 | 317 | 263 | 371 | Gold | Red | 186 | Gold | unaligned | clanFreed |
| small 9 | 318 | 263 | 479 | Red | Gold | 186 | unaligned | Gold | clanJoined by army |
| small 9 | 321 | 353 | 479 | Red | Gold | 86 | Red | unaligned | clanFreed |
| small 9 | 325 | 293 | 479 | Red | Gold | 134 | Red | unaligned | clanFreed |
| small 9 | 327 | 293 | 371 | Gold | Red | 134 | unaligned | Red | clanJoined by army |
| small 9 | 329 | 353 | 479 | Red | Gold | 86 | Red | unaligned | clanFreed |
| small 9 | 331 | 353 | 371 | Gold | Red | 86 | unaligned | Red | clanJoined by army |
| small 9 | 332 | 236 | 371 | Gold | Red | 80 | Gold | unaligned | clanFreed |
| large 8 | 318 | 2629 | 1652 | Gold | Blue | 264 | Gold | unaligned | clanFreed |

For cutoffs, the owner has exactly one ClaimTaken that turn, loses more than
one tile and does not fall. These aligned homes lose land without a rival army
on them and keep their allegiance.

## Claim cutoffs with unchanged allegiance

| Map | Event turn | Taken tile | Tiles lost | Clan | Its home | Land lost by | Civ at N and N+1 |
|---|---|---|---|---|---|---|---|
| small 2 | 298 | 204 | 4 | 523 | 231 | Gold | Blue |
| small 2 | 298 | 204 | 4 | 536 | 229 | Gold | Gold |
| small 3 | 236 | 307 | 3 | 243 | 278 | Blue | Blue |
| small 3 | 236 | 307 | 3 | 42 | 249 | Blue | Blue |
| small 3 | 248 | 129 | 9 | 161 | 110 | Red | Red |
| small 3 | 248 | 129 | 9 | 50 | 89 | Red | Red |
| small 3 | 248 | 129 | 9 | 79 | 134 | Red | Red |
| small 6 | 317 | 292 | 2 | 255 | 322 | Gold | Gold |
| small 6 | 341 | 132 | 16 | 586 | 183 | Gold | Gold |
| small 6 | 341 | 132 | 16 | 588 | 154 | Gold | Red |
| small 6 | 341 | 132 | 16 | 591 | 233 | Gold | Red |
| small 9 | 308 | 292 | 3 | 186 | 263 | Red | Gold |
| small 9 | 321 | 353 | 9 | 134 | 293 | Red | Red |
| small 9 | 329 | 353 | 3 | 134 | 293 | Red | Red |

[Every twenty-turn army reading](army-reasons.tsv) uses the latest note from
the same inspect call as the CLI. One note per sampled map is checked against
`sansfiat inspect --turn`. The count below looks for a numbered clan, rival
army, capital or post (including posted at) in that latest note.

## Latest reasons

| Map | Named objective | Total army samples |
|---|---|---|
| small 2 | 110 | 147 |
| medium 8 | 46 | 67 |

