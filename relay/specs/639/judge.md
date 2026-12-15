# Judge: the Reach player as a fourth control (piece 639, build-3)

## What runs

`sansfiat sweep --judge` plays each retro map's civs under four controllers and prints/serialises each civ's
Standing and place at that source's own end (`LedGame.ai | idle | auto | reach`, each with `standing`, `rank`
(`judge::rank_of` on that run's Standing map), `turn`, `why`). Same seed, pick, config and extra null draws
(`draws`, 0 in the base sweep).

| Column | Source | Horizon |
|---|---|---|
| AI | the watched all-AI game (`played`, `ChooseCiv None`) | read at its `Over` turn (`w.standing[over.turn]`); the +200 top-up the watch also runs is not read, so a result before +200 would be frozen there |
| idle | civ led, no orders (`Control::Idle`) | its own end: limit, or `fell` when the led capital falls |
| piece | civ led by `script::Auto` through `act` | its own end |
| Reach | civ led by `sweep_reach::orders` through `act` | its own end |

Reach (`cli/src/sweep_reach.rs`, ported from `relay/retro/m5/game/reach.py`): each turn before `end`, claim is read
first (`outlook::claim_order`: `claim_to`'s path joined to the current claim, sorted, deduped; the original claim
offer's target and tie-breaks, unchanged), then if fewer than `REACH.guard` (4, `data/game.rs`) warriors sit in camps
on the capital, one warrior raise (into the capital army, else another army by id, else a new army), then the claim.
No marching, gifts or oracle. `sansfiat reach` runs the same player and prints its orders as `play` lines and a trace.

## Rows, current revision (relay/695), text and JSON

Run once: `sweep --judge --json` -> `judge-sweep.json` (3m46s), once as text -> `judge-sweep.txt`. Horizon is the
`@turn/why` in each cell; every AI horizon is the limit (@200 small, @250 medium, @300 large); `fell` cells are led
games ended early by the led capital falling.

| map | civ | AI | idle | piece | Reach |
|---|---|---|---|---|---|
| small 2 | #453 | 0.2282 #1 @200 limit | 0.1693 #2 @200 limit | 0.1883 #2 @200 limit | 0.1582 #2 @200 limit |
| small 2 | #454 | 0.0000 #3 @200 limit | 0.0000 #3 @6 fell | 0.2094 #1 @200 limit | 0.1948 #2 @200 limit |
| small 2 | #455 | 0.0729 #2 @200 limit | 0.0000 #3 @49 fell | 0.0000 #3 @28 fell | 0.0501 #3 @200 limit |
| small 3 | #174 | 0.1960 #1 @200 limit | 0.0000 #3 @3 fell | 0.1731 #1 @200 limit | 0.0938 #2 @200 limit |
| small 3 | #175 | 0.0625 #2 @200 limit | 0.0649 #2 @200 limit | 0.1331 #1 @200 limit | 0.0600 #2 @200 limit |
| small 3 | #176 | 0.0000 #3 @200 limit | 0.0000 #3 @3 fell | 0.0000 #3 @4 fell | 0.0000 #3 @13 fell |
| small 6 | #410 | 0.1671 #1 @200 limit | 0.0000 #3 @4 fell | 0.0000 #3 @10 fell | 0.1101 #2 @200 limit |
| small 6 | #411 | 0.0000 #3 @200 limit | 0.0000 #3 @4 fell | 0.1688 #1 @200 limit | 0.1046 #3 @200 limit |
| small 6 | #412 | 0.0928 #2 @200 limit | 0.0900 #2 @200 limit | 0.1110 #2 @200 limit | 0.0910 #2 @200 limit |
| small 9 | #347 | 0.1165 #2 @200 limit | 0.0000 #3 @5 fell | 0.0000 #3 @69 fell | 0.0938 #3 @200 limit |
| small 9 | #348 | 0.0998 #3 @200 limit | 0.1079 #2 @200 limit | 0.1141 #1 @200 limit | 0.0990 #2 @200 limit |
| small 9 | #349 | 0.1447 #1 @200 limit | 0.0000 #3 @94 fell | 0.1639 #1 @200 limit | 0.0000 #3 @162 fell |
| medium 8 | #744 | 0.1023 #1 @250 limit | 0.0965 #1 @250 limit | 0.0965 #1 @250 limit | 0.0888 #1 @250 limit |
| medium 8 | #745 | 0.0303 #3 @250 limit | 0.0226 #2 @250 limit | 0.0271 #2 @250 limit | 0.0228 #3 @250 limit |
| medium 8 | #746 | 0.0320 #2 @250 limit | 0.0126 #3 @250 limit | 0.0280 #3 @250 limit | 0.0105 #3 @250 limit |
| medium 9 | #590 | 0.0379 #2 @250 limit | 0.0253 #3 @250 limit | 0.0325 #2 @250 limit | 0.0251 #3 @250 limit |
| medium 9 | #591 | 0.1267 #1 @250 limit | 0.1083 #1 @250 limit | 0.1218 #1 @250 limit | 0.1041 #1 @250 limit |
| medium 9 | #592 | 0.0347 #3 @250 limit | 0.0288 #3 @250 limit | 0.0366 #2 @250 limit | 0.0310 #3 @250 limit |
| large 8 | #1599 | 0.0401 #2 @300 limit | 0.0422 #2 @300 limit | 0.0332 #2 @300 limit | 0.0374 #2 @300 limit |
| large 8 | #1600 | 0.0825 #1 @300 limit | 0.0000 #3 @15 fell | 0.0000 #3 @10 fell | 0.0723 #1 @300 limit |
| large 8 | #1601 | 0.0000 #3 @300 limit | 0.0000 #3 @4 fell | 0.0000 #3 @4 fell | 0.0000 #3 @65 fell |

Coverage: 21 civ rows over 7 maps (small 2, 3, 6, 9, medium 8, 9, large 8), 3 civs each, all four sources present in
every row. Text rows (21) checked against JSON by script: 0 mismatches in 21×4 cells. Rows where all four
sources share one nonzero Standing (a copied controller): 0.

Means over the 21 civs:

| source | mean Standing | civs in place 1 |
|---|---|---|
| current (relay/695, allegiance by army) / ai | 0.0794 | 7 of 21 |
| current (relay/695, allegiance by army) / idle | 0.0366 | 2 of 21 |
| current (relay/695, allegiance by army) / auto | 0.0780 | 8 of 21 |
| current (relay/695, allegiance by army) / reach | 0.0689 | 3 of 21 |
| base origin/relay/639-base (Standing with land) / ai | 0.1348 | 7 of 21 |
| base origin/relay/639-base (Standing with land) / idle | 0.0554 | 1 of 21 |
| base origin/relay/639-base (Standing with land) / auto | 0.0996 | 6 of 21 |
| base origin/relay/639-base (Standing with land) / reach | 0.3680 | 15 of 21 |

Mean Reach gain over idle +0.0323; Reach ahead of idle in 10 of 21, ahead of the piece in 5 of 21, ahead of the AI watch in 2 of 21.

## Reference: origin/relay/639-base

A scratch worktree of `origin/relay/639-base` with the same files applied (`sweep_reach.rs`, `sweep_led.rs`,
`sweep_judge.rs`, `data/game.rs`, `outlook::claim_order`; no allegiance code, `claim_to` is the base's), swept once
(`sweep --judge --json`, 3m45s); led extract `judge-base-led.json`. No cached measurement was used. Standing there
counts land; the revisions' numbers are not on one scale (labelled; compare places, not shares).

| map | civ | AI | idle | piece | Reach |
|---|---|---|---|---|---|
| small 2 | #453 | 0.3696 #1 @200 limit | 0.2875 #2 @200 limit | 0.3418 #1 @200 limit | 0.9092 #1 @200 limit |
| small 2 | #454 | 0.0000 #3 @200 limit | 0.0000 #3 @6 fell | 0.0000 #3 @155 fell | 0.5880 #1 @200 limit |
| small 2 | #455 | 0.0779 #2 @200 limit | 0.0000 #3 @51 fell | 0.1064 #3 @200 limit | 0.2163 #3 @200 limit |
| small 3 | #174 | 0.5451 #1 @200 limit | 0.0000 #3 @3 fell | 0.0000 #3 @20 fell | 0.2337 #2 @200 limit |
| small 3 | #175 | 0.1863 #2 @200 limit | 0.0558 #2 @200 limit | 0.2794 #2 @200 limit | 0.5411 #1 @200 limit |
| small 3 | #176 | 0.0000 #3 @200 limit | 0.0000 #3 @3 fell | 0.0000 #3 @4 fell | 0.0000 #3 @13 fell |
| small 6 | #410 | 0.2374 #1 @35 conquest | 0.0000 #3 @4 fell | 0.0000 #3 @10 fell | 0.5755 #1 @200 limit |
| small 6 | #411 | 0.0000 #2 @35 conquest | 0.0000 #3 @4 fell | 0.0000 #3 @24 fell | 0.3059 #2 @200 limit |
| small 6 | #412 | 0.0000 #2 @35 conquest | 0.0888 #2 @200 limit | 0.0000 #2 @76 fell | 0.3784 #1 @200 limit |
| small 9 | #347 | 0.1980 #1 @200 limit | 0.0000 #3 @5 fell | 0.0000 #3 @51 fell | 0.1783 #2 @200 limit |
| small 9 | #348 | 0.1696 #2 @200 limit | 0.1033 #2 @200 limit | 0.1629 #3 @200 limit | 0.3535 #1 @200 limit |
| small 9 | #349 | 0.1692 #3 @200 limit | 0.1639 #2 @200 limit | 0.3499 #1 @200 limit | 0.0000 #3 @67 fell |
| medium 8 | #744 | 0.1553 #1 @250 limit | 0.0977 #1 @250 limit | 0.1554 #1 @250 limit | 0.5542 #1 @250 limit |
| medium 8 | #745 | 0.0320 #3 @250 limit | 0.0317 #3 @250 limit | 0.0351 #3 @250 limit | 0.3597 #1 @250 limit |
| medium 8 | #746 | 0.0874 #2 @250 limit | 0.0694 #2 @250 limit | 0.0748 #2 @250 limit | 0.3179 #1 @250 limit |
| medium 9 | #590 | 0.0784 #3 @250 limit | 0.0551 #3 @250 limit | 0.0856 #3 @250 limit | 0.1989 #1 @250 limit |
| medium 9 | #591 | 0.1569 #2 @250 limit | 0.1204 #2 @250 limit | 0.1419 #2 @250 limit | 0.6030 #1 @250 limit |
| medium 9 | #592 | 0.2006 #1 @250 limit | 0.0483 #3 @250 limit | 0.1917 #1 @250 limit | 0.2934 #1 @250 limit |
| large 8 | #1599 | 0.0835 #2 @300 limit | 0.0419 #2 @300 limit | 0.0829 #1 @300 limit | 0.4863 #1 @300 limit |
| large 8 | #1600 | 0.0847 #1 @300 limit | 0.0000 #3 @121 fell | 0.0832 #1 @300 limit | 0.1365 #1 @300 limit |
| large 8 | #1601 | 0.0000 #3 @300 limit | 0.0000 #3 @4 fell | 0.0000 #3 @4 fell | 0.4980 #1 @300 limit |

## Health

Current: pregame by centres 7 (one on each map: the pre-game ended on its centre rule, as on the base), digest mismatches 0, panics 0. Base: pregame 7, mismatches 0, panics 0.

## Independent replay of one Reach row (small 2, Red #453)

Row: Reach 0.1582 #2 @200/limit (Blue #454 first with 18.2%). Replay path other than the sweep's: `sansfiat reach
--seed 2 --size small --civ 1 --turns 400` prints the Reach orders as `play` lines (`end` between turns, 338 lines);
a fresh `play --game` on small 2 civ 1 fed those lines on stdin through the text door ended
`turn 481 ... the game is over: Blue won, the highest Standing at the turn limit, turn +200`: civ 453 Red 15.8%, rank 2
(Blue 18.2% #1, Gold 6.9% #3), which is the sweep's 0.1582 #2 @200. Checkpoints along the way, the sweep-path
Standing against the play door's share: +1 0.1337 / 13.4% (rank 2), +2 0.1341 / 13.4%, +5 0.1394 / 13.9% (rank 1).
`cli/tests/reach.rs` pins the +3 case (Standing and order shapes).

## Page opening and matched orders (Lead Red on small 2 from the pick)

The text door is the page's door (`play --game`, Action through the led civ). Red #453, capital tile 166, pick at
turn 281, 15 clans, Standing 12.9% rank 1.

- Opening, turn +0: legal `{"type":"raise","n":1,"kind":"camp"}` (a new army at the capital; 0 warriors < 4), then
  `{"type":"claim","tiles":[56,76,77,97,98,99,120,121,122,142,144,145,146,165,166,...,301,307]}`: the current 44-tile
  claim plus the connected `claim_to` path (tile 301's neighbour 300 at +1, 338 at +2, 57 at +3: one new tile a turn).
  These are the first orders of `orders-small2-first20.jsonl` and of `trace-small2.txt`, byte for byte: the trace
  command, the replay through `play`, and the sweep share one function (`sweep_reach::orders`).
- After `end` (turn 282): Red 13.4% rank 2 (Blue/Gold first moves), capital 166 holds army #459 with 1 warrior ("its
  line brings food from its capital"), clan #75 (home 193) is Red's, people 5.9 -> 6.0, leaning {453: 1.0 -> 0.97}, no
  freed marker. The paint adds no clan: claims align nobody under the army rule. +2: army 2 warriors, +3: 3, +20: 4
  (the guard), then only the claim goes out.
- Inspect: `sansfiat inspect /tmp/rp.json 166 --turn 282` (capital tile), `'#75' --turn 282` (clan), `'#453'` (civ
  claim 44 -> 45 tiles).

## Pre-canvas trace, small 2 and small 6 (Reach civ 1, 60 turns)

`trace-small2.txt`, `trace-small6.txt` (`sansfiat reach --seed S --size small --civ 1 --turns 60 --trace`): per turn the
orders, then `#` lines of the front at the start of the turn (competing non-capital homes where two civs' armies
stand, own homes under a rival army, Reach's armies with their last reason, world people) and the war events of
that turn. Saves for forks: `save-small2-reach20.json`, `save-small2-reach60.json`, `save-small6-reach20.json`,
`save-small6-reach60.json` (normal saves: `play --game FILE`, `inspect FILE ...`; load and give canvas orders);
`orders-small{2,6}-first20.jsonl` are the first 20 turns as `play` lines to re-derive them from the pick
(`play --game g.json --seed S --size small --civ 1 < orders...`).

| | small 2 (Red #453) | small 6 (Red #410) |
|---|---|---|
| contested non-capital homes | none in 60 turns | none in 60 turns |
| own homes with a rival army at a turn's start | none | none |
| Reach army | #459 at the capital 166: 1 -> 4 warriors by +20, held 4 | #416 at capital 472: 1 -> 4 by +20, held 4 |
| claim tiles taken from Red (ClaimTaken, Red the loser) | 4 (+3 and later) | 3 |
| clans freed | +3 Blue's army frees Gold's clan #300 at tile 410 (AI v AI) | +4 Blue's army frees Red's clan #206 at tile 377 |
| clans won by army / joined | none | Red's #461 joins by Trade at 377, +58 |
| Skirmish / Retreated | 2 / 1 | 0 / 0 |
| people (world) +0 -> +59 | 766 -> 997 | 569 -> 669 |
| Red Standing at +60 | 0.1544 | 0.0685 |

Reading: the Reach player sits on its capital and never marches, so on both maps nothing is contested at a
non-capital home and none of its own homes is held by a rival army at a turn's start. What the front shows is
Blue's armies freeing clans (Gold's on small 2; Red's own #206 on small 6, one turn after the pick's +3), which a
guard that stays home cannot answer. That is the case for the canvas step: homes to defend and to win need army
orders the Reach policy never gives. A long sweep does not show this; the 60-turn forks above do.

## Health

Pre-games: 7 of 7 maps ended their pre-game on the centre rule (`pregame_by_centres` 1 each), same on the base.
Digest mismatches 0, panics 0, in both revisions. No hard-coded historical result is in any report; every cell is
a run of this binary (the base's was run on the base).

## Finding

On the base, Reach (claim to the nearest clan's home plus a four-warrior guard) scored 0.368 mean Standing against
the AI's 0.135, place 1 in 15 of 21 rows, because a claim aligned the clans it covered. Under allegiance by army
the same player scores 0.069 against the AI's 0.079 and the piece's 0.078, place 1 in 3 of 21: land alone wins
nobody, so the control now measures a player who waits.
