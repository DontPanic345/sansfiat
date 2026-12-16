# Build 3 · the four-way judge

Revisions: **new** is relay/696 at ca5e05e plus this step (`sweep --judge`, report `judge-sweep.json`, built from the
working tree committed as build-3). **old** is origin/relay/639-base 0bebbea, run through a scratch harness (the same
four-way code and Reach player on the base's own `claim_to`, `base-harness.patch`; report `judge-sweep-base.json`).
Nothing is copied from older sweeps: both reports were run for this step. Old Standing counts land, new Standing counts
aligned people and units (build-1), so an old number is not a new number's baseline: the columns are labelled by revision.

## The Reach player

`sweep_reach.rs` ports `relay/retro/m5/game/reach.py`: each turn, with fewer than `REACH.guard` (4, a note beside it in
`core/src/data/game.rs`) people in the army on the capital, one legal warrior raise (into the capital's army, else another
army, else a new army at the capital); then the connected claim (`outlook::claim_order`: the current tiles plus the path
`claim_to` finds, sorted, each once; shared with outlook and untouched in target choice and tie-breaks). Raise first, claim
second, both through `World::act` for the led civ. No march, gift or oracle.

**The script's reading is kept.** The script searched the whole output of its previous call for each fact and took the
first view that held it (the views of the previous turn: its start and one after each accepted order; then the one the end
printed). So the guard, the raise line and the claim come from those views, not always from this turn's start. The port keeps
that (`View`, `Reach::views`); turn 0 reads its own start, so the page opening is the same either way. **Verified against
the original script:** `reach.py` run on the base binary for small 2 civ 1 (200 turns, 205 order lines sent) and the base
harness give the same 205 lines with the same acceptance, and the same world state digest at turn 481 (c963a1e0bafa8c46),
Standing 0.8902184262635519 rank 1. (`judge` on the script's own file reads 0.8861 only because the script sent one more
`end` after the game was over, turn 482.) That is the "same Reach policy on the base" the old column uses.

## Four ways, every civ of every retro map

Sources of a row, each read at its own end (`+turns` after the pick, and how it ended; `l` limit, `f` the led civ's capital
fell):
- **AI**: the watched all-AI game of the map (`played`, with the sweep's extra draws), read from its Standing history at the
  turn its `Over` was recorded (`over.turn`), so a result before +200 or a limit after it is each at its frozen end. The
  watched game runs on past its end for the sweep's other readings; this column does not read that.
- **idle**: the civ led and given no order (`sweep_led::led_run`, as before).
- **piece**: the civ led by `script::Auto` through `act` (as before).
- **Reach**: the civ led by the Reach player.

Place is `judge::rank_of` over the Standing of the source's own end. All runs use the same seed, pick, config and extra null
draws; a led run ends at the game's `Over`, which a led civ's fall can bring early.

| map | civ | AI | idle | piece | Reach |
|---|---|---|---|---|---|
| small 2 | 453 Red | 22.8% #1 +200l | 16.9% #2 +200l | 18.8% #2 +200l | 16.2% #2 +200l |
| small 2 | 454 Blue | 0.0% #3 +200l | 0.0% #3 +6f | 20.9% #1 +200l | 18.5% #2 +200l |
| small 2 | 455 Gold | 7.3% #2 +200l | 0.0% #3 +49f | 0.0% #3 +28f | 4.4% #3 +200l |
| small 3 | 174 Red | 19.6% #1 +200l | 0.0% #3 +3f | 17.3% #1 +200l | 10.0% #2 +200l |
| small 3 | 175 Blue | 6.2% #2 +200l | 6.5% #2 +200l | 13.3% #1 +200l | 5.9% #2 +200l |
| small 3 | 176 Gold | 0.0% #3 +200l | 0.0% #3 +3f | 0.0% #3 +4f | 0.0% #3 +13f |
| small 6 | 410 Red | 16.7% #1 +200l | 0.0% #3 +4f | 0.0% #3 +10f | 6.4% #3 +200l |
| small 6 | 411 Blue | 0.0% #3 +200l | 0.0% #3 +4f | 16.9% #1 +200l | 11.0% #3 +200l |
| small 6 | 412 Gold | 9.3% #2 +200l | 9.0% #2 +200l | 11.1% #2 +200l | 8.8% #2 +200l |
| small 9 | 347 Red | 11.7% #2 +200l | 0.0% #3 +5f | 0.0% #3 +69f | 10.6% #2 +200l |
| small 9 | 348 Blue | 10.0% #3 +200l | 10.8% #2 +200l | 11.4% #1 +200l | 10.6% #2 +200l |
| small 9 | 349 Gold | 14.5% #1 +200l | 0.0% #3 +94f | 16.4% #1 +200l | 0.0% #3 +162f |
| medium 8 | 744 Red | 10.2% #1 +250l | 9.7% #1 +250l | 9.7% #1 +250l | 10.0% #1 +250l |
| medium 8 | 745 Blue | 3.0% #3 +250l | 2.3% #2 +250l | 2.7% #2 +250l | 2.3% #3 +250l |
| medium 8 | 746 Gold | 3.2% #2 +250l | 1.3% #3 +250l | 2.8% #3 +250l | 1.1% #3 +250l |
| medium 9 | 590 Red | 3.8% #2 +250l | 2.5% #3 +250l | 3.2% #2 +250l | 2.5% #3 +250l |
| medium 9 | 591 Blue | 12.7% #1 +250l | 10.8% #1 +250l | 12.2% #1 +250l | 11.0% #1 +250l |
| medium 9 | 592 Gold | 3.5% #3 +250l | 2.9% #3 +250l | 3.7% #2 +250l | 3.4% #3 +250l |
| large 8 | 1599 Red | 4.0% #2 +300l | 4.2% #2 +300l | 3.3% #2 +300l | 3.7% #2 +300l |
| large 8 | 1600 Blue | 8.3% #1 +300l | 0.0% #3 +15f | 0.0% #3 +10f | 6.6% #1 +300l |
| large 8 | 1601 Gold | 0.0% #3 +300l | 0.0% #3 +4f | 0.0% #3 +4f | 2.4% #3 +300l |

Coverage: 7 maps (small 2, 3, 6, 9; medium 8, 9; large 8), 21 civ rows in id order, four sources each, all measured:
`verify-judge.py judge-sweep.json judge-sweep-base.json` (output `judge-verify.txt`) checks that the JSON has Standing,
place, turn and end for all four sources of every row, that `sansfiat sweep --four-ways judge-sweep.json` (the text the
sweep prints, from the same JSON rows) shows the same numbers on every row, that civs are in id order, that the watched
game has one end per map and its places are `rank_of`, and that no source is a copy of another. One row equals another
source: large 8 civ 1601, piece and idle, both fell at +4 with Standing 0 (the capital fell before an order could matter);
the Reach run of the same civ lasted to +300 at 2.4%, so the controllers are not copies. Result: verified, 21 of 21 rows.
Not run: the sweep's own text mode and `--floor` (a second and third full sweep); the text rendering was exercised through
`sweep --four-ways` on the saved JSON, which is the function `sweep --judge` calls.

Health, both revisions: panics 0, digest mismatches 0 (the army run twice in every map), pre-games ended by centres 7 of 7
maps (that is the normal end of a pre-game; none was cut at its limit).

Means over the 21 civ rows (new / old): AI 0.079 / 0.135; idle 0.037 / 0.055;
piece 0.078 / 0.100; Reach 0.069 / 0.380. Places 1/2/3, new: AI 7/7/7, idle 2/6/13, piece 8/6/7, Reach 3/8/10 (old:
Reach 17/2/2). Capitals fallen before the end, new: idle 10, piece 6, Reach 2. Reach beats idle in 12 of 21 rows; the
piece beats Reach in 13 of 21; Reach reaches or passes the AI in 5.

**Reading for the planner.** On the new rules Reach is a control that claims and guards: it wins and frees no clan (traces
below show 0 wins, 0 frees in every Reach run), so its Standing is the market's. Under the old rules the same player
took 17 firsts because a claim was a land join. The easel AI (`piece`) is ahead of it in 13 rows and loses its capital in 6
(small 2 Gold +28, small 3 Gold +4, small 6 Red +10, small 9 Red +69, large 8 Blue +10 and Gold +4); Reach loses it in 2
(small 3 Gold +13, small 9 Gold +162); the watched AI game loses none before its end. Those early falls, not the end Standing, are where the planner has work:
the piece frees and wins clans (small 2 Red 10 wins, 3 frees in 120 turns) while its capital is open.

## Independent replay of one Reach row: small 2, civ 1 (Red, 453), Reach

`replay-reach.py small 2 1 judge-sweep.json` (output `replay-small2-red.json`) takes the Reach run's accepted orders
(139 orders over 200 turns, one `end` each), plays them through the text front end (`play --game`, which
parses and validates every line itself) from a new game with `--seed 2 --size small --civ 1`, and judges that file:
- Standing 0.1617789182132648, place 2, +200 limit, in the trace, in the played file's `judge`
  (`game` 0.1617789182132648, rank 2) and in the sweep row (0.1617789182132648, rank 2). Equal to the last digit.
- Share: aligned people 171.5244 over all people 1060.2398 = 0.1617789182132648, the same number.
- The world digests agree: the trace's b67f40991b2407bb and the played game's b67f40991b2407bb; refused lines 0.
- The same `judge` call reads the AI (0.2281931028451809, place 1) and idle (0.16926659069786748, place 2) of Red:
  they equal the sweep row's AI and idle columns (22.8% #1, 16.9% #2).

## Page opening and the matched first orders

Page (`live.mjs`, `?size=small&seed=2&run=1`, lead Red at turn 281): the Reach panel reads "raise an army and walk it to clan
49 (7.6 people) at (-11, -3), 3 steps" (the visible Reach panel now recommends a march, not the claim the policy sends).
Pressing Raise… and Go raises one warrior at the capital (People 96.67, in the army 3, store 5 of 60: a warrior's food);
Claim (P) then a click on tile 307 moves the border (Claimed 43 → 44) and the Standing chip still reads 12.9%; clan 429
(home 307) has civ null, freedBy null, before and after. End turn: turn 282, Standing 13.4% place 2 of 3 (Blue 13.5%),
capital "held by your army, 1.0 warriors", clan #429 still civ null at tile 307. The saved page game is
`page-small2-red-t282.json`.

Judge trace, same map and civ (`sweep --trace-reach --size small --seed 2 --civ 1 --control reach`, file
`trace/small2-civ1-reach.jsonl`): turn 281 (n=0) sends `raise` (a new army at the capital) then a `claim` of 44 tiles (the
current 43 with 307, sorted), both accepted; Standing 0.1292 place 1 before the end. n=1 (turn 282): Standing 0.1337 place 2,
people 107.14 over 801.41: the page's 13.4% and 2nd of 3. (The policy sends turn 1 the same 44-tile claim: the first view of the previous turn that offered a claim is its start; turn 2 sends the 45-tile one.) The page's save at turn 282 and the trace's save after one end
(`trace/small2-civ1-reach.jsonl.t1.json`) have the same `digest --state` (5d13be5aa32613d7): the page's orders and the
judge's orders are the same world. (Their `digest` with the log differs only because the page's claim list leaves out the
capital tile 166 that the policy's lists, which changes nothing.)

## Pre-canvas trace (small 2 and small 6)

`trace.md` (made by `trace-summary.py` from `trace/*.jsonl`, `sweep --trace-reach`): Red and Blue on each map, led by
the piece and by Reach, 120 turns past the pick (small 6 Red led by the piece ends at +10: its capital falls to Blue). Each
turn's line has its orders and whether the engine took them, each army's tile, people, destination and newest reason, wins,
frees, own clans freed or left, fights, Standing and place, people; every ten turns the competing and threatened homes.
Replay digests agree in all eight runs. Readings that bear on build-4:
- small 2 Red, piece: 10 wins and 3 frees in 120 turns (first free +3 #89 from Gold, won +5; #586 freed from Blue at
  +48 and +49), no clan of its own freed, Standing 0.185 place 2; Reach: none. No threatened own home and no competing
  home in the samples: the nearest rival army is 5 or more steps from any home Red's army is nearer to.
- small 2 Blue, piece: 6 frees and 2 wins, but 8 of its own clans freed by Gold and 3 left; Standing 0.184. Threatened own
  homes in 28 samples, competing homes in 9: the two-sided fight is here. Reach: 4 clans left it (+50 to +85) and Gold freed one of its homes at +78; it frees none.
- small 6 Red, piece: wins #222 at +1, Blue frees it at +2, then the capital falls at +10 (the AI's early pressure): a
  home guard is the first decision. Reach keeps its capital (guard 4) and ends 0.064 place 3 with #206 freed at +4.
- small 6 Blue, piece: 7 frees from Red, 5 wins (3 at +90), 3 of its own clans freed by Red, place 1; Reach has 17 freeings of its clan #116 by Red
  (freed, rewon by leaning, freed again), place 3. The piece's samples list 25 competing homes among its nearest eight (6 at +10).

## Saves and sequences for quick forks (build-4)

Each is a normal save: `cp FILE /tmp/x.json; printf 'end\n' | sansfiat play --game /tmp/x.json`, or `inspect FILE '#ID'`. A save
`.tN` has had N ends past the pick, so its next end is the trace's `+N`; each names the event that end brings (checked: from
`.t3` of small 2 Red the next end frees #89, `inspect` shows civ null, freedBy Red):
- `trace/small2-civ1-piece.jsonl.t3.json`: Red's army alone on #89's home frees it from Gold at +3; `.t5.json`: staying one more end wins it
  (+5); `.t48.json`: Red frees #586 from Blue.
- `trace/small2-civ2-piece.jsonl.t3.json`: Gold frees Blue's #330 and Blue frees Gold's #461; `.t23.json`: Gold frees Blue's #496 and #500;
  `.t25.json`: Blue frees them back; `.t86.json`: Blue frees #687 (won at +87, #683 at +92).
- `trace/small6-civ1-piece.jsonl.t1.json`: Red wins #222; `.t2.json`: Blue frees Red's #222 at +2; `.t9.json`: the end before Red's capital
  falls (the game ends at +10). `trace/small6-civ1-reach.jsonl.t4.json`: Blue frees Reach Red's #206.
- `trace/small6-civ2-piece.jsonl.t13.json`: Blue's army alone on #116 frees it from Red; `.t26.json`: #222 freed at +26 and again at +27;
  `.t90.json`: three wins at +90 and #222 at +91. `trace/small6-civ2-reach.jsonl.t19.json`: Red frees Reach Blue's #116 at +19 (and again).
- `trace/small2-civ1-reach.jsonl.t1.json` and `.t2.json`: the Reach opening after one and two ends (the first equals the page's save at the
  same turn in `digest --state`).
- Reach's order sequence: the `orders` of each `trace/*-reach.jsonl` (each accepted action, then `end`) replays through `play --game` as
  `replay-reach.py` does for small 2 Red.

## Changes outside the report

`outlook::claim_order` and `outlook::guard` (shared with the capital line) and `REACH` in `data/game.rs`. LedGame rows
gain `name`, `ai` and `reach` beside `auto` and `idle`; `total.led` gains the `ai_standing` and `reach_*` fields; the
text prints a four-way block. `sweep --four-ways FILE` and `sweep --trace-reach` are the two readers.
