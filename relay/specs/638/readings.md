# #638 build-5 readings

Taken on `relay/648` (the piece, `3d58949`) against `origin/relay/638-base` (the base, `b3a4146`, a worktree built
release). Sweep: `sansfiat sweep --judge --json` on each (about 3 minutes each), kept as `sweep-base.json.gz` and
`sweep-piece.json.gz`; `sansfiat judge --compare` is the source of the totals. Events: `sansfiat run --events-json`, the seven
retro maps all on the AI, to the pick plus 200 turns, read by `readings.py` (`python3 -I readings.py [sweep|events|reasons|goals]`
prints each part). The page: `page-small2.mjs` writes `page.md` and the two shots. The base has no Reach control, so its Reach
figures are m5's, as the brief gives them.

## Verdicts (the lines build-5 owns)

| line | verdict | the number |
|---|---|---|
| Goal | **met** | Page: Red's warrior wins clan 2 at turn 284 (inspect `civ: 453`, feed "won by Red's army", panel "won by your army on turn 284"); a Blue clan freed turn 323, Red's the turn after; freed row and feed line read. On the AI: 87 clans joined by army over the seven maps, at least 6 on every map. The text view's freed list is build-2's CLI test; not re-run here. |
| AC1 | **met** | Page: army ends turn 284 on clan 2, `civ` 453 at once. Events: joined by army 13 / 18 / 9 / 15 / 8 / 6 / 18 on small 2 / 3 / 6 / 9, medium 8 / 9, large 8. 17 of 21 civs won a clan by army; 4 won none (small 3 Gold, small 6 Blue, medium 9 Gold, large 8 Gold). |
| AC2 | **met** | Page: clan 462 freed at turn 323 (`civ: null, freed: 453`, panel "by you: one more turn…"), Red's at turn 324 by its army. The first freed clan (282) was taken back by Blue's army the same turn (Red's army was down to 1.0 people and was beaten off: no gift). Events: 31 freed after the pick; next owner: the freer 11, another civ by army 14, gift or trade 1, unaligned at the end 5; median 1 turn (small 2, 3), 6 (small 9), 76 (large 8). |
| AC3 | **met** | Page: clan 2, won turn 284, is Red's at turn 334 with the army 39 turns away. D3's table: no clan changed civ except by an army's freeing. |
| AC4 | **met** | Joins and leaves by land after the pick: **0 on all seven maps** (the base: 19–54 joins). Page: Red claims a tile over clan 429's home (tile 307), one turn on the clan is still unaligned and no feed line says it joined. grep: nothing emits `By::Land`. |
| AC6 | **met** | Standing at the pick equals the base's on all seven maps (table below). Page: Red's 27 clans and units are 165.55 of 771.65 people, 21.45% = Standing 21.45%; after the wins 28.08% = 28.08%; the Standing tooltip has no land part. |
| D2 | **met** | After the pick every join is by army, gift or trade and every leave by gift or trade (AC4 table); nothing sets `Clan.civ` but `won.rs`, leaning's `come`/`leave`, a daughter, founding and a fall (grep). |
| D3 | **met** | 25 + 7 + 1 + 14 + 1 = 48 claims taken after the pick; 24 sit over a clan's home; 20 of those clans keep their civ. The other 4 (small 3 clans 55, 13, 19; small 9 clan 86) pair with that clan's own ClanFreed / ClanJoined by army on the same turns (Blue's army that took the tile also stood on the home). No change without an army event. |
| D4 | **met, thinly** | Joins by gift / trade after the pick, piece against base: 19 / 19 against 6 / 9 over the seven maps; one freed clan joined by gift (to its old owner). A freed clan leaning and joining is seen once. |
| D6 | **not met, in one part** | Met: AI armies win clans on every map (87 joined by army); 19 of the 24 freeings that had an owner army within 5 steps were answered, 1 of 7 with none near; AI-led beats idle on 13 of 21 civs (6 tie at 0.0, 2 lose), mean 8.0% against idle 5.2%, the base's 13 of 21. The Reach margin over the unled AI is smaller than m5's on all three maps: 11.8 / 5.9 / 10.1 points against m5's 55.7 / 25.0 / 35.6 (small 2 / small 6 / medium 8; against the AI-led civ 9.8 / 29.3 / 10.7, small 6 wider because the AI-led civ falls to 0.0). Not met: **no army's notes name a clan to win or defend** (0 of 313 army-turns sampled on small 2, small 6, medium 8; the page's watched game, 0 of 91 distinct reasons): the armies march on capitals and rival armies (the older planner steps) before `ai_clans::goal`. The AI-led civ ends at 0.0 on 7 of 21 games, idle on 8. |
| D8 | **met** | 21 rows with Reach, AI-led, idle and unled Standing and place (the led table); Reach ran on all 21: mean 20.2% against AI-led 8.0% (Reach ahead of AI-led on 15 of 21, of idle on 17). |

## Notes for the review

- The page script needs the wasm build (`engine/build-web.sh`, not committed); `live.mjs` hangs without it.
- Page march: Red's single warrior starves on a 13-step walk to Blue: the second march raises ten warriors with the gift at 0, Keep +1 to 45 and a store of 50+ and still arrives with 1.0 people; Blue's AI army beat it off the first freed clan. Armies are hard to keep fed far from a capital (build-4 says the same of the AI).
- No engine bug found. The 4 D3 changes and the AC2 retake are the rule working (all by army) (two armies contesting a home flip the clan each turn; `small 3` clan 55 turns 218–221).

## The led table: 21 games (sweep --judge, 200 turns past the pick)

Standing and rank at +200 of the led civ: Reach (the script holding 4 warriors on the capital, then the Reach line),
AI-led (the planner plays the led civ), idle (no orders), unled (the civ on the AI, no lead). The base has no Reach column.

| map | civ | Reach | AI-led | idle | unled | Reach won / freed / freed-from (army) |
|---|---|---|---|---|---|---|
| small 2 | 1 (453) | 47.1% #1 | 37.3% #1 | 28.7% #1 | 35.3% #1 | 34 / 0 / 1 |
| small 2 | 2 (454) | 29.1% #2 | 0.0% #3 | 0.0% #3 | 26.2% #2 | 2 / 0 / 0 |
| small 2 | 3 (455) | 14.9% #3 | 7.1% #3 | 4.7% #3 | 6.5% #3 | 15 / 9 / 19 |
| small 3 | 1 (174) | 49.3% #1 | 0.0% #3 | 0.0% #3 | 13.7% #1 | 34 / 6 / 7 |
| small 3 | 2 (175) | 16.0% #1 | 11.0% #2 | 5.6% #2 | 9.0% #2 | 9 / 1 / 0 |
| small 3 | 3 (176) | 0.0% #3 | 0.0% #3 | 0.0% #3 | 0.0% #3 | 6 / 0 / 0 |
| small 6 | 1 (410) | 29.3% #1 | 0.0% #3 | 0.0% #3 | 23.4% #1 | 17 / 0 / 3 |
| small 6 | 2 (411) | 40.9% #1 | 18.5% #1 | 0.0% #3 | 0.0% #3 | 76 / 16 / 30 |
| small 6 | 3 (412) | 32.2% #1 | 11.3% #2 | 9.7% #2 | 14.7% #2 | 41 / 19 / 13 |
| small 9 | 1 (347) | 31.4% #1 | 0.0% #3 | 0.0% #3 | 0.0% #3 | 44 / 19 / 7 |
| small 9 | 2 (348) | 18.3% #2 | 11.0% #2 | 9.3% #2 | 9.3% #2 | 18 / 0 / 0 |
| small 9 | 3 (349) | 49.8% #1 | 22.0% #1 | 0.0% #3 | 17.2% #1 | 30 / 0 / 0 |
| medium 8 | 1 (744) | 22.2% #1 | 11.5% #1 | 9.8% #1 | 12.1% #1 | 38 / 0 / 0 |
| medium 8 | 2 (745) | 7.1% #3 | 3.5% #3 | 3.2% #3 | 3.6% #3 | 4 / 0 / 0 |
| medium 8 | 3 (746) | 7.2% #2 | 7.3% #2 | 6.9% #2 | 7.3% #2 | 1 / 0 / 0 |
| medium 9 | 1 (590) | 6.6% #2 | 6.2% #2 | 5.4% #2 | 6.8% #2 | 4 / 0 / 0 |
| medium 9 | 2 (591) | 15.1% #1 | 12.4% #1 | 12.5% #1 | 14.3% #1 | 16 / 3 / 0 |
| medium 9 | 3 (592) | 4.1% #3 | 4.2% #3 | 3.3% #3 | 3.4% #3 | 2 / 1 / 0 |
| large 8 | 1 (1599) | 3.5% #2 | 4.3% #2 | 4.1% #2 | 5.3% #2 | 4 / 0 / 0 |
| large 8 | 2 (1600) | 0.0% #3 | 0.0% #3 | 5.7% #1 | 8.8% #1 | 7 / 0 / 10 |
| large 8 | 3 (1601) | 0.0% #2 | 0.0% #3 | 0.0% #3 | 0.0% #3 | 20 / 1 / 11 |

## Totals, piece beside the base (judge --compare, A = base, B = piece)

| total | base | piece |
|---|---|---|
| doubt: lead changes | 9 | 7 |
| doubt: maps with a lead change | 5 | 3 |
| doubt: spread at +200 | 0.2172 | 0.1603 |
| doubt: swings | 14 | 14 |
| ends: early (of 7) | 1 | 0 |
| ends: capitals fallen | 5 | 4 |
| ends: mean turns | 205.0 | 228.6 |
| standing: top at +200 | 0.2572 | 0.1796 |
| standing: aligned at +200 | 0.4049 | 0.3104 |
| led: AI-led Standing (mean) | 10.0% | 8.0% |
| led: idle Standing (mean) | 5.5% | 5.2% |
| led: AI-led over idle | 4.4% | 2.8% |
| led: AI-led ahead of idle (of 21) | 13 | 13 |
| led: AI-led fell / early | 8 / 8 | 7 / 7 |
| led: idle fell | 9 | 8 |
| led: Reach Standing (mean) | - | 20.2% |
| led: Reach over AI-led | - | 12.2% |
| led: Reach ahead of AI-led (of 21) | - | 15 |
| led: Reach fell / early | - | 3 / 3 |
| armies: camps lost | 27 | 13 |
| armies: warriors starved | 124 | 204 |
| economy: largest army | 18.5 | 13.2 |

## Health

| | base | piece |
|---|---|---|
| pregame_by_centres | 7 | 7 |
| panics | 0 | 0 |
| digest_mismatches | 0 | 0 |
| panics list | 0 | 0 |

## The m5 Reach figures beside this piece (led civ 1, Reach Standing vs the AI-led / AI-run control)

| map | m5 Reach | m5 AI | piece Reach (civ 1) | piece AI-led (civ 1) | piece unled (civ 1) |
|---|---|---|---|---|---|
| small 2 | 89.5% | 33.8% | 47.1% | 37.3% | 35.3% |
| small 3 | - | - | 49.3% | 0.0% | 13.7% |
| small 6 | 51.7% | 26.7% | 29.3% | 0.0% | 23.4% |
| small 9 | - | - | 31.4% | 0.0% | 0.0% |
| medium 8 | 51.9% | 16.3% | 22.2% | 11.5% | 12.1% |
| medium 9 | - | - | 6.6% | 6.2% | 6.8% |
| large 8 | - | - | 3.5% | 4.3% | 5.3% |

## Clan motion per map (the sweep, all civs on the AI, 200 turns past the pick)

Base: `base.md` (the claim: joined/left by land, gift / trade). Piece: `motion` of the sweep JSON, and the led civ's clan
motion summed over the three civs of each map (army-run: won by army / freed / freed from / gift / trade).

| map | base: land joins / left | base: gift / trade | piece: joined / left | piece: land joins | piece: gift / trade (events, below) | AI-led: army / freed / freed-from | Reach: army / freed / freed-from |
|---|---|---|---|---|---|---|---|
| small 2 | 30 / 8 | 1 / 1 | 18 / 3 | 8 | see D4 | 38 / 29 / 25 | 51 / 9 / 20 |
| small 3 | 54 / 3 | 0 / 0 | 20 / 0 | 6 | see D4 | 6 / 0 / 3 | 49 / 7 / 7 |
| small 6 | 28 / 4 | 0 / 6 | 24 / 0 | 9 | see D4 | 12 / 3 / 8 | 134 / 35 / 46 |
| small 9 | 45 / 1 | 5 / 0 | 24 / 1 | 8 | see D4 | 16 / 4 / 5 | 92 / 19 / 7 |
| medium 8 | 19 / 0 | 0 / 0 | 11 / 0 | 2 | see D4 | 6 / 0 / 0 | 43 / 0 / 0 |
| medium 9 | 35 / 0 | 1 / 0 | 10 / 0 | 6 | see D4 | 4 / 1 / 0 | 22 / 4 / 0 |
| large 8 | 41 / 2 | 0 / 2 | 24 / 0 | 3 | see D4 | 11 / 5 / 11 | 31 / 1 / 21 |

Sweep totals, base then piece: clans changed 346 -> 201, clans joined 282 -> 131, land joins 223 -> 42, claims taken 56 -> 100.
(The sweep's `land_joins` is its own count of joins that followed a land change; the clans' `by` field in the events is the cause: see AC4.)
Led-civ clan motion, all 21 games: AI-led {'won_by_army': 93, 'freed': 42, 'freed_from': 52, 'by_gift': 23, 'by_trade': 23}, Reach {'won_by_army': 422, 'freed': 75, 'freed_from': 101, 'by_gift': 18, 'by_trade': 22}, idle {'won_by_army': 0, 'freed': 0, 'freed_from': 22, 'by_gift': 11, 'by_trade': 14}.


## Support from the events (seven retro maps, all on the AI, 200 turns past the pick)

### AC1, AC2: joined by army, freed, and who took each freed clan next

| map | joined by army (per civ) | freed (per civ, the civ that freed) | freed clans taken next by the freer / by another by army / by gift or trade / left unaligned at +200 | median turns to the next owner |
|---|---|---|---|---|
| small 2 | {453: 3, 454: 3, 455: 7} (total 13) | {455: 8} (total 8) | 6 / 1 / 0 / 1 | 1 |
| small 3 | {174: 6, 175: 12} (total 18) | {174: 6, 175: 1, 176: 5} (total 12) | 2 / 7 / 1 / 2 | 1 |
| small 6 | {410: 5, 412: 4} (total 9) | {410: 1} (total 1) | 0 / 0 / 0 / 1 | - |
| small 9 | {347: 2, 348: 4, 349: 9} (total 15) | {347: 6, 349: 2} (total 8) | 2 / 5 / 0 / 1 | 6 |
| medium 8 | {744: 4, 745: 1, 746: 3} (total 8) | {} (total 0) | 0 / 0 / 0 / 0 | - |
| medium 9 | {590: 4, 591: 2} (total 6) | {} (total 0) | 0 / 0 / 0 / 0 | - |
| large 8 | {1599: 5, 1600: 13} (total 18) | {1600: 1, 1601: 1} (total 2) | 1 / 1 / 0 / 0 | 76 |

All seven: joined by army 87, freed 31; after a freeing: the freer took it next 11, another civ by army 14, gift or trade 1, still unaligned at the end 5.

### AC4, D2: every join and leave after the pick, by cause

| map | joined: army / gift / trade / land / other | left: army / gift / trade / land / other | freed | base joined by land / left by land |
|---|---|---|---|---|
| small 2 | 13 / 0 / 5 / 0 / 0 | 0 / 2 / 1 / 0 / 0 | 8 | 30 / 8 |
| small 3 | 18 / 2 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 12 | 54 / 3 |
| small 6 | 9 / 4 / 11 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 1 | 28 / 4 |
| small 9 | 15 / 9 / 0 / 0 / 0 | 0 / 1 / 0 / 0 / 0 | 8 | 45 / 1 |
| medium 8 | 8 / 1 / 1 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 0 | 19 / 0 |
| medium 9 | 6 / 3 / 1 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 0 | 35 / 0 |
| large 8 | 18 / 0 / 1 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 2 | 41 / 2 |

### AC6, D5: Standing at the pick (`play --civ 1`, % share, largest first) against `base.md`

| map | piece | base | same |
|---|---|---|---|
| small 2 | [21.5, 21.2, 8.4] | [21.5, 21.2, 8.4] | yes |
| small 3 | [13.7, 6.4, 5.4] | [13.7, 6.4, 5.4] | yes |
| small 6 | [11.5, 10.0, 9.6] | [11.5, 10.0, 9.6] | yes |
| small 9 | [13.6, 9.9, 6.3] | [13.6, 9.9, 6.3] | yes |
| medium 8 | [5.9, 4.2, 3.8] | [5.9, 4.2, 3.8] | yes |
| medium 9 | [7.6, 5.1, 5.1] | [7.6, 5.1, 5.1] | yes |
| large 8 | [4.3, 2.6, 2.6] | [4.3, 2.6, 2.6] | yes |

### D3: each ClaimTaken over a clan's home, and that clan's civ the turn after

A `claimTaken` event has the tile taken. For each clan whose home is that tile at the time (from `inspect --list clans`), its civ at the
turn before and the turn after the claim is taken (`inspect --turn`).

| map | claims taken after the pick | over a clan home | civ unchanged | changed (and why) |
|---|---|---|---|---|
| small 2 | 7 | 2 | 2 | 0  |
| small 3 | 25 | 16 | 13 | 3 [(219, 55, 175, None), (220, 13, 175, None), (234, 19, None, 175)] |
| small 6 | 1 | 1 | 1 | 0  |
| small 9 | 14 | 4 | 3 | 1 [(287, 86, 349, None)] |
| medium 8 | 0 | 0 | 0 | 0  |
| medium 9 | 0 | 0 | 0 | 0  |
| large 8 | 1 | 1 | 1 | 0  |

Each change is checked against that clan's ClanJoined / ClanFreed / ClanLeft events on the same two turns (an inspect at turn N shows the world after the events of turn N-1, so a change at t pairs with an event at t-1 or t); a change with no such event would be the claim:

  small 3 turn 219 clan 55: civ 175 -> None; events on turns 218-219: ['clanFreed:None', 'clanJoined:army']
  small 3 turn 220 clan 13: civ 175 -> None; events on turns 219-220: ['clanFreed:None', 'clanJoined:army']
  small 3 turn 234 clan 19: civ None -> 175; events on turns 233-234: ['clanJoined:army', 'clanFreed:None']
  small 9 turn 287 clan 86: civ 349 -> None; events on turns 286-287: ['clanFreed:None', 'clanJoined:army']

### D4: joins by gift and trade after the pick, per map, beside the base's

| map | piece gift / trade | base gift / trade |
|---|---|---|
| small 2 | 0 / 5 | 1 / 1 |
| small 3 | 2 / 0 | 0 / 0 |
| small 6 | 4 / 11 | 0 / 6 |
| small 9 | 9 / 0 | 5 / 0 |
| medium 8 | 1 / 1 | 0 / 0 |
| medium 9 | 3 / 1 | 1 / 0 |
| large 8 | 0 / 1 | 0 / 2 |

A freed clan that then joined by gift or trade, all seven maps: {'freed clan then joined by gift': 1, 'of them back to its old owner': 1}.

### D6: each ClanFreed of an AI civ's clan: did its civ answer within 5 turns, and had it an army within 5 steps

"Freed from X" is the event's `other`. Answered: X's army stood on the clan's home on any of the next 5 turns (units list), or X got the clan back
(ClanJoined for X) within 5 turns. Near: X had a camp within 5 steps of the home at the freeing turn.

| map | freed from an AI civ | X had an army within 5 steps | of those, answered (stood on it / won it back) | no army near, answered anyway | far or unarmed, unanswered |
|---|---|---|---|---|---|
| small 2 | 8 | 2 | 0 | 1 | 5 |
| small 3 | 12 | 12 | 10 | 0 | 0 |
| small 6 | 1 | 1 | 0 | 0 | 0 |
| small 9 | 8 | 7 | 7 | 0 | 1 |
| medium 8 | 0 | 0 | 0 | 0 | 0 |
| medium 9 | 0 | 0 | 0 | 0 | 0 |
| large 8 | 2 | 2 | 2 | 0 | 0 |

All seven: 31 freed from an AI civ; X had an army within 5 steps for 24; answered with one near 19; answered with none near 1; no army near and not answered 6. (Near but unanswered: 5.)


### D6: the AI armies' latest reason, every 20 turns past the pick (small 2, medium 8)

#### small 2

| turn | civ | army | people | at | latest reason |
|---|---|---|---|---|---|
| 301 | 453 | 466 | 2 | (-9, -1) | lost 1 warrior(s) to hunger; they rejoin clan 55 | (none in its notes) |
| 301 | 455 | 468 | 3 | (-8, 7) | stopped at (-8, 7): a rival's people are there | (none in its notes) |
| 301 | 454 | 493 | 2 | (-5, 4) | went hungry: its pack covered 57% of its need | (none in its notes) |
| 321 | 453 | 466 | 3 | (-10, 0) | went hungry: its pack covered 68% of its need | (none in its notes) |
| 321 | 455 | 468 | 3 | (-6, 5) | its line is cut: it can't carry a turn's food for its warriors | (none in its notes) |
| 321 | 454 | 493 | 2 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour | (none in its notes) |
| 341 | 453 | 466 | 3 | (-12, 3) | lost 1 warrior(s) to hunger; they rejoin clan 55 | (none in its notes) |
| 341 | 455 | 468 | 3 | (-14, 9) | went hungry: its pack covered 19% of its need | (none in its notes) |
| 341 | 454 | 493 | 3 | (-3, 4) | its line brings food from its capital, 22.0 days: the least labour of the stores that hold a turn of its food | (none in its notes) |
| 361 | 453 | 466 | 4 | (-14, 6) | went hungry: its pack covered 19% of its need | (none in its notes) |
| 361 | 455 | 468 | 4 | (-13, 12) | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food | (none in its notes) |
| 361 | 454 | 493 | 3 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour | (none in its notes) |
| 381 | 453 | 466 | 3 | (-8, -6) | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food | (none in its notes) |
| 381 | 455 | 468 | 3 | (-11, 1) | its line brings food from its capital, 30.7 days: the least labour of the stores that hold a turn of its food  | (none in its notes) |
| 381 | 454 | 493 | 3 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour | (none in its notes) |
| 401 | 453 | 466 | 3 | (-8, -4) | marching to (-13, 12), 20 steps away | (none in its notes) |
| 401 | 455 | 468 | 3 | (-14, 5) | its line brings food from its capital, 20.7 days: the least labour of the stores that hold a turn of its food  | (none in its notes) |
| 401 | 454 | 493 | 3 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour | (none in its notes) |
| 421 | 453 | 466 | 3 | (-12, 3) | its line is cut: it can't carry a turn's food for its warriors | (none in its notes) |
| 421 | 455 | 468 | 3 | (-13, 11) | went hungry: its pack covered 67% of its need | (none in its notes) |
| 421 | 454 | 493 | 3 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other st | (none in its notes) |
| 441 | 453 | 466 | 3 | (-7, -4) | went hungry: its pack covered 79% of its need | (none in its notes) |
| 441 | 455 | 468 | 3 | (-14, 9) | marching to (-8, -6), 20 steps away | (none in its notes) |
| 441 | 454 | 493 | 3 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other st | (none in its notes) |
| 461 | 453 | 466 | 3 | (-8, -6) | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food | (none in its notes) |
| 461 | 455 | 468 | 3 | (-10, 1) | its line is cut: it can't carry a turn's food for its warriors | (none in its notes) |
| 461 | 454 | 493 | 3 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other st | (none in its notes) |
| 481 | 453 | 466 | 3 | (-8, -6) | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food | (none in its notes) |
| 481 | 455 | 468 | 3 | (-13, 4) | went hungry: its pack covered 26% of its need | (none in its notes) |
| 481 | 454 | 493 | 3 | (3, 2) | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other st | (none in its notes) |

#### medium 8

| turn | civ | army | people | at | latest reason |
|---|---|---|---|---|---|
| 300 | 744 | 755 | 4 | (8, 13) | its line brings food from its capital, 19.3 days: the least labour of the stores that hold a turn of its food  | (none in its notes) |
| 320 | 744 | 755 | 4 | (9, 11) | went hungry: its pack covered 0% of its need | (none in its notes) |
| 340 | 744 | 755 | 4 | (4, 15) | its line brings food from its capital, 28.7 days: the least labour of the stores that hold a turn of its food  | (none in its notes) |
| 360 | 744 | 755 | 4 | (5, 15) | its line is cut: it can't carry a turn's food for its warriors | (none in its notes) |
| 380 | 744 | 755 | 4 | (8, 9) | 1.0 of its 1 new warriors took obsidian blades from the store | (none in its notes) |
| 400 | 744 | 755 | 4 | (4, 15) | its line brings food from its capital, 28.7 days: the least labour of the stores that hold a turn of its food  | (none in its notes) |
| 420 | 744 | 755 | 4 | (0, 17) | went hungry: its pack covered 19% of its need | (none in its notes) |
| 440 | 744 | 755 | 4 | (8, 13) | its line is cut: it can't carry a turn's food for its warriors | (none in its notes) |
| 460 | 744 | 755 | 4 | (8, 8) | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food ( | (none in its notes) |
| 480 | 744 | 755 | 3 | (8, 13) | its line brings food from its capital, 18.7 days: the least labour of the stores that hold a turn of its food  | (none in its notes) |


### D6: how often an army's notes name a clan to win or defend (every 4th turn over the 200 turns, every army)

| map | army-turns sampled | notes `goes to win/free clan`, `defends clan`, `keeps its capital` (distinct, by army and turn) | first examples |
|---|---|---|---|
| small 2 | 150 | 0 | - |
| small 6 | 101 | 0 | - |
| medium 8 | 62 | 0 | - |

