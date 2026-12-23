# #551 judge

## Review verdict — better

Combat casualties lose their share of the pack train. On small 48 over 350 turns, the QA reproduction now finds zero army-turns more than half an animal over capacity in 1,407 army-turns. QA found 22. The settlement Raise button orders horsemen from its own market. The review bumps the save version to 44 because small 3's digest changes. QA's version 43 saves remain evidence at its commit.

On the final page on medium 9, Red at turn 294 cannot raise a horseman because none of its clans keeps a herd. Its two warriors cover 41 ring tiles. Ten turns later two pack animals give them 150 tiles and a pack of 15, while the civ still shows 41 tiles. Red raises a rider. Returning the animals takes the foot army back to 41 tiles. The page reports no errors.

The final paired sweep is in `review-sweep.json.gz`. The comparison below uses the archived main totals and #550 null floors, also given to `judge --compare` as excerpts because the earlier steps kept tables and discarded the original main JSON. The no-pack column still matches the main readings. The seven pregames end by centres, with zero panics or digest mismatches.

| Score | Main | Final | Archived floor |
|---|---:|---:|---:|
| Standing, aligned share at +200 | 34.15% | 46.55% | 0.94 points |
| Standing, leader | 16.88% | 27.11% | 0.06 points |
| Doubt, lead changes | 8 | 27 | 0 |
| Doubt, swings | 23 | 30 | 0 |
| Doubt, spread | 12.01% | 23.36% | 0.98 points |
| Decisions, orders per 100 turns | 88.3 | 128.1 | 10.6 |
| Motion, clans changing hands | 302 | 677 | 3 |
| Motion, people changing hands | 1,524 | 4,762 | 93 |
| Motion, land changing hands | 1,090 | 2,104 | 162 |

| Against pack off | Off | Final |
|---|---:|---:|
| Paired civs’ ring | 40.8 | 109.3 (17/17 gain) |
| Paired civs’ claimed ring | 35.3 | 68.2 (16/17 gain) |
| Claimed tiles taken | 178 | 323 |
| Games ending early | 0 | 0 |
| Hungry outside the bare capital ring | 456/1,525 (29.9%) | 586/2,867 (20.4%) |
| Camps lost | 12 | 10 |
| Starving clan-turns | 3.66% | 3.82% |

Riders win 281 clans on seven maps and take 194 claimed tiles on six. Over the first 200 turns, hungry army-turns outside the capital ring fall from 30.7% to 19.8% while far army-turns rise from 1,332 to 2,498. Claimed tiles taken over the nineteen maps rise from 261 to 1,447. The first capital falls at +19 versus +7 on the retro maps and at +4 in both held-out runs.

On QA’s twelve additional maps, all 31 pack-using civs gain ring tiles and 29 gain claimed ring tiles. Claimed tiles taken rise from 217 to 771 and early endings from zero to one. Camps lost rise from four to thirteen. On a new map, small 551, all three gain claimed ring tiles (mean 29.5 to 58.0), and riders take 60 of the 62 claimed tiles against zero for the control.

The canvas caps led losses with two or four defenders at three of 21 on the retro maps. Pairs may win unaligned clans, three may raid, and the foot army targets capitals. With two warriors, two led capitals fall in each run. With four, three fall against one, first at +31. Held out, eight of 36 fall with two warriors against three. Replaying QA’s orders under the final combat rule still wins both games by conquest (+78 and +18). Feature Standing is 44.6% against idle’s 4.6%, general 49.2% against 11.3%.

A second review session led Red on medium 551, a map no step had run, through the text view (final engine, no code changed).
At the pick horsemen are refused because no clan keeps a herd, at +1 because no herd has an animal to spare, and at +4 one is
raised. To tile 1103, 20 days' round trip from the capital, the rider takes one turn and two warriors take two. There the
warriors' 0.3 pack animals save 2.9 days a turn and their line carries 1.8 food. Both walk home and refill. The save replays
to the same digest twice (turn 293, d8b6e14418523e7b).

## Build-5 before the casualty fix

Build-5's readings: the no-pack control in `sweep --judge`, and the harnesses on the finished engine. Nothing tuned.
Pack control = this tree with `Config.pack` off (herds on, horsemen off). Main = the Main column of `relay/specs/550/judge.md`
(herds off). The 550 Branch column (herds on, pack off, the same tree) matches this run's control to the digit on every
general score it has, so the control is the right one.

Sources: `/tmp/judge.json` (the one `sweep --judge --json` run, 174 s, not committed), `/tmp/judge.txt` (the text run),
`/tmp/s12.txt` and `/tmp/r7.txt` (`packs.rs` on the twelve held-out maps and the seven retro maps, +200 exactly),
`/tmp/led12.txt` and `/tmp/led7.txt` (`led.rs`, 60 turns). "Sweep" below means the JSON: its runs go on to the game's end,
at least 200 turns past the pick. "packs.rs" stops at +200.

## Bounds

| Bound | Reading | Holds |
|---|---|---|
| **AC3**: more than three quarters of the civs with pack animals gain in ring tiles | 17 of 17 (sweep, seven maps); 33 of 33 held out (packs.rs) | yes |
| **AC3**: and gain in claimed ring tiles | 17 of 17 (sweep); 31 of 33 held out | yes |
| **AC3**: and claimed tiles taken above the control's (178 on the seven) | 448 against 178 (sweep); 437 against 178 (packs.rs, +200) | yes |
| **AC3**: and claimed tiles taken over the 19 maps above the control's (261) | 1,563 against 261 (437 + 1,126 against 178 + 83, packs.rs, +200) | yes |
| **AC4**: R's hungry army-turns outside the capital's ring fall from main's 32% (control 30.7%) by more than three points | 21.1% (600 of 2,825 in the sweep; 21.1% in packs.rs) against 30.7% in the control (sweep 29.9%: 456 of 1,525) | yes |
| **AC4**, not by armies staying home | army-turns outside the capital's ring rise: 2,428 against 1,332 (packs.rs), 2,825 against 1,525 (sweep) | yes |
| **D4**: most civs that herd use both | 17 of 21 civs keep animals and ride (all 17 that keep animals; the other 4: three keep none, one, civ 453, keeps 0.03) | yes |
| **D4**: horsemen win clans or take tiles on most of the seven maps | clans won on 7 of 7 maps (31, 24, 35, 32, 42, 28, 74); claimed tiles taken on 6 of 7 (medium 8 takes none) | yes |

All three hold. The doubt side of AC3 ("more games end before the limit") is not met, and the brief's "or" makes it
unnecessary: conquests before the limit are 0 against 0 on the seven maps and 0 against 0 on the held-out maps.

## AC3's claimed tiles taken, and the led civs that fall

| Set | Pack on | Control | Source |
|---|---|---|---|
| Seven retro maps, sweep (to the game's end) | 448 | 178 | `sweep --judge` |
| Seven retro maps, +200 | 437 | 178 | `packs.rs` (matches `canvas.md`) |
| Twelve held out (seeds 20 to 31), +200 | 1,126 | 83 | `packs.rs SMALL=12` |
| All 19, +200 | 1,563 | 261 | the two above |

Of the tiles on the seven maps, riders took 297 in the sweep (286 in packs.rs, +200), and horsemen took none on medium 8.

Led civs that fall (led by a player who raises two or four warriors onto the capital and does nothing more, 60 turns):

| Set | 2 warriors, control | 2 warriors, pack on | 4 warriors, control | 4 warriors, pack on |
|---|---|---|---|---|
| Seven retro maps (`led.rs`, of 21) | 2 | 2 | 1 | **3** |
| Twelve held out (`led.rs SMALL=12`, of 36) | 3 | **7** | 3 | **4** |

The sweep's own led games (`led` in the JSON: a civ led by the planner, and the same civ idle, to the game's end; no
control in the sweep): the planner's civ falls in 4 of 21 games and wins 10; the idle civ falls in 10 of 21. These carry
the pack on and have no control, so they are not read against anything here.

## The paired table by civ

Civs whose mean pack animals over the samples is above 0.1 (17 of 21), each against itself in the control. Ring and
claimed ring tiles are means over the civ's samples (every ten turns to +200), the run then the control. All 17 gain
in both.

| Map (seed) | Civ | Animals | Ring | Ring, control | Claimed ring | Claimed, control |
|---|---|---|---|---|---|---|
| small (2) | 454 | 0.40 | 38.1 | 32.9 | 35.5 | 25.6 |
| small (2) | 455 | 5.61 | 117.8 | 81.8 | 74.0 | 67.8 |
| small (3) | 174 | 6.73 | 135.1 | 35.0 | 77.7 | 33.9 |
| small (3) | 175 | 2.90 | 68.0 | 34.0 | 40.9 | 26.9 |
| small (3) | 176 | 0.17 | 20.0 | 0.0 | 16.0 | 0.0 |
| small (6) | 410 | 6.02 | 120.7 | 54.6 | 82.3 | 50.6 |
| small (6) | 411 | 14.24 | 130.6 | 47.4 | 86.0 | 42.6 |
| small (6) | 412 | 9.43 | 126.5 | 32.9 | 92.8 | 32.9 |
| small (9) | 347 | 7.99 | 92.8 | 64.7 | 63.8 | 44.0 |
| small (9) | 348 | 6.13 | 100.7 | 31.6 | 75.7 | 30.4 |
| small (9) | 349 | 5.91 | 86.6 | 29.9 | 63.9 | 26.9 |
| medium (8) | 744 | 1.42 | 66.5 | 38.2 | 53.0 | 35.0 |
| medium (8) | 745 | 3.24 | 79.8 | 29.8 | 53.6 | 26.1 |
| medium (9) | 590 | 3.86 | 124.9 | 41.1 | 76.2 | 36.9 |
| medium (9) | 591 | 6.35 | 139.1 | 34.0 | 86.1 | 30.6 |
| medium (9) | 592 | 5.35 | 121.8 | 47.8 | 76.3 | 42.0 |
| large (8) | 1601 | 5.51 | 218.0 | 57.6 | 97.8 | 47.3 |

Means over the 17 pairs: ring **105.1** against **40.8**, claimed ring **67.7** against **35.3**. Civs not paired: 453 (animals
0.03, horsemen yes), 746, 1599, 1600 (no animals, no horsemen).

Held out (packs.rs, `read.py` over the paired civs): ring 41.8 to 108.9, 33 of 33 more; claimed ring 34.8 to 65.0, 31 of 33 more.

## The totals, beside the control and beside `probe.md`

Seven retro maps. Sweep is to the game's end; packs.rs is +200. Probe is the sketch's `set3` row (the riding rule the
final engine is closest to: three riders raid), and its `off` row is main.

| Score | Pack on, sweep | Pack off, sweep | Pack on, packs.rs (+200) | Pack off, packs.rs | Probe `set3` | Probe `off` |
|---|---|---|---|---|---|---|
| Ring tiles, mean per civ | 105.1 (paired) | 40.8 (paired) | 88.2 | 37.2 | 73.0 | 37.2 |
| Claimed ring tiles, mean | 67.7 (paired) | 35.3 (paired) | 57.8 | 31.5 | 43.7 | 31.5 |
| Claimed tiles taken | 448 | 178 | 437 | 178 | 267 | 178 |
| Tiles won by fighting | 20 | 7 | 20 | 7 | 23 | 7 |
| Land changing hands | 2,064 | 1,090 | 2,048 | 1,090 | 1,764 | 1,090 |
| Clans won by armies | 434 | 139 | 402 | 130 | 288 | 130 |
| Capitals fallen | 2 | 3 | 2 | 3 | 6 | 3 |
| Conquests before the limit | 0 | 0 | 0 | 0 | 2 | 0 |
| Earliest fall after the pick | +19 | +7 | +19 | +7 | +18 | +7 |
| Hungry share outside the capital's ring | 21.2% (600 of 2,825) | 29.9% (456 of 1,525) | 21.1% | 30.7% | 27.2% | 30.7% |
| Camps lost | 10 | 12 | 9 | 12 | 26 | 12 |
| Starving clan-turns, rate | 3.94% | 3.66% | 4.17% | 3.82% | 4.19% | 3.82% |

Held out (twelve small maps, packs.rs +200; probe's `set3` row is the held-out one there too):

| Score | Pack on | Pack off | Probe `set3` |
|---|---|---|---|
| Claimed ring tiles, mean | 57.7 | 31.8 | 53.9 |
| Claimed tiles taken | 1,126 | 83 | 645 |
| Tiles won by fighting | 57 | 4 | 24 |
| Capitals fallen | 6 | 3 | 9 |
| Conquests before the limit | 0 | 0 | 1 |
| Earliest fall after the pick | +4 | +4 | +4 |
| Hungry share outside the capital's ring | 18.4% | 35.1% | 29.7% |
| Camps lost | 9 | 4 | 32 |

Horsemen, sweep (seven maps): 2,908 army-turns, 1,679 away from the post and the stores (58%), 297 claimed tiles taken,
266 clans won. In packs.rs at +200: 2,558 army-turns, 1,451 away, 286 tiles taken, 244 clans won.

Against the probe: the final engine takes more tiles than `set3` (437 against 267) with a later fall in the same place
(+19 against +18) and two fewer camps lost than the sketch (9 against 26). It has no early conquest (0 against 2). Its hungry
share is 21.1% against the sketch's 27.2% on the same maps. The build-4 rules (no riders on capitals, the raid at three, the
pairs to win clans) account for the difference from `set3`; the probe is not a reading of the final rules.

## The general scores, beside main's

Totals over the seven retro maps (sweep, all 21 civs; the 550 numbers are its Main and Branch columns).

| Score | Main (550) | Pack off, this tree (control) | Pack on (run) |
|---|---|---|---|
| Standing: civs' share of people at +200 | 0.3293 | 0.3415 | **0.4439** |
| Standing: leader's share at +200 | 0.1717 | 0.1688 | **0.2287** |
| Doubt: lead changes | 8 | 8 | **13** |
| Doubt: swings | 13 | 23 | **37** |
| Doubt: spread at +200 | 0.1274 | 0.1201 | **0.1549** |
| Decisions: AI orders in 100 turns | 80.3 | 88.3 | **139.9** |
| Motion: clans changing hands | 181 | 302 | **638** |
| Motion: people changing hands | 1,034 | 1,524 | **4,049** |
| Motion: land changing hands | 899 | 1,090 | **2,064** |
| Armies: camps lost | 1 | 12 | 10 |
| Starving clan-turns, rate | not in 550 | 3.66% | 3.94% (1.08 times the control) |
| Health: panics, digest mismatches | 0, 0 | 0, 0 | 0, 0 |

The pack-off control reproduces the 550 Branch column (herds on): Standing 0.3415, leader 0.1688, lead changes 8, swings 23,
spread 0.1201, orders 88.3, clans 302, people 1,524, land 1,090, camps lost 12. So the control is the tree without animals
or horsemen, and the run's difference from it is this piece alone. From main there are two steps: herds (550's Branch), then
animals and horsemen (this run).

## Anything that moved against the piece

- **Led civs fall more with four warriors.** Seven retro maps: 3 of 21 against 1 (two warriors: 2 against 2). Held out:
  7 of 36 with two warriors against 3, and 4 against 3 with four. This is build-4's known finding; no bound covers it.
- **No early endings.** Conquests before the limit are 0 against 0 on every set. The Goal's "early endings as well as tiles"
  is not reached, as build-4 said.
- **Starving rises.** Clan-turns starving go from 3.66% to 3.94% in the sweep (1.08 times), and 3.82% to 4.17% in packs.rs (1.09
  times). It is not a bound, but it is up.
- **The AI orders more.** 139.9 orders in 100 turns against 88.3; swings 37 against 23; lead changes 13 against 8.
- **Fights and land.** Tiles won by fighting go from 7 to 20; land changing hands roughly doubles. The sweep's earliest
  capital fall is later (+19 against +7).
- **Capitals.** Seven maps: 2 fallen, against 3 in the control. Held out: 6, against 3 (the control's falls are at +4, +17, +108).

## Checks

- `engine/check.sh` passes after the last edit (exit 0; the run is in `/tmp/check.log`).
- The text sweep (`sweep --judge`, 181 s) prints the `packs` block beside its control; its totals match the JSON (448 against 178, 17 of 17).
- Digest mismatches: 0. Panics: 0. `pregame_by_centres`: 7 of 7 maps (the count of pre-games that end by their centres, not the limit; I did not check main's value).
