# #554 the page: what build-3 saw

Small 2, built rule of build-2 (before build-5's tuning). `node relay/specs/554/replay.mjs` (after `engine/build-web.sh`,
about 15 s) replays it, asserts each step, and writes `page/readings.json` (every panel, row and mark) and the shots.
`engine/www/play/trade.mjs` (in all.mjs) has the staged checks. Turns below are the page's; the pick is 281.
Build-5 moves the numbers: its turns, ids and claim are constants at the top of replay.mjs.

## Cut: lead Gold (455), clan 682 (Blue, 454), turn 337 (pick +56)

Clan 682 goes to festival 236 (tile 544) and trades at festival 35 (tile 350, on Blue's ground), over
544, 514, 483, 451, 418, 417, 416, 415, 414, 381, 350.

| | share | days | offered | back | food that turn |
|---|---:|---:|---|---|---:|
| Turn 337 | 10% | 0.71 | salt 0.13 | 0.16 of five foods | 0.12 |
| 338, no order | 15% | 1.66 | salt 1.49 | 0.35 of foods, salt 0.09 unsold | 0.30 |
| 338, after the claim | 0 | 0 | nothing | nothing | 0 |

The order, at 337 with Claim (P): tiles 161, 186, 212, 239, 267, 296, 325, 355, 386, 418. None is clan 682's ground
(452, 453, 484), and it stays Blue's at festival 236. The route ends `cut` at tile 418 by Gold: feed item, red dashes on
the old path, a cross, no marks. Shots `cut-before`, `cut-feed`, `open-after`. The finder asked only for this shape; a
shorter claim at +13 (clan 516, tiles 45, 44, 43) takes that clan's own home.

## Watched

- **Flow (turn 285, clan 134, 35 → 451):** salt 0.56 out, five foods and animals back, 3.8 days (15%), 0.32 food.
  Marks at clock 1000 and 1400 in readings.json; `flow-t1000`, `flow-t1400`, `flow-off`, `overview` (14 routes).
- **A traced resale (turn 285):** clan 292 (festival 33) sells 1.63 salt at festival 34, of which 0.83 last changed
  hands elsewhere. The clearing's rows balance good by good. Clan 10 (festival 34) buys 10.9 salt and its lots read
  source 364 or 490 → market 33 → market 34.
- **A share decision (clan 175, 273 → 291, 12.7 days there and back):**

| Turn | share | days | food that turn | food a day, learnt | expected | read from |
|---:|---:|---:|---:|---:|---:|---|
| 296 | 20% | 4.4 | 0.57 | 0.126 | 1.08 | the markets |
| 297 | 25% | 5.5 | 0.72 | 0.128 | 0.69 | its returns |
| 298 | 30% | 6.6 | 0.95 | 0.133 | 0.84 | its returns |
| 299 | 35% | 7.7 | −0.19 | 0.085 | 1.02 | its returns |
| 300 | 30% | 6.6 | 0 (offered nothing) | 0.060 | 0.66 | its returns |

  The walk costs the same throughout: it gave a notch back when a fuller offer sold for less than it was worth at home.
- **At +200 (turn 481):** clan 173 (home 295) holds 12.4 salt dug at tile 419, last traded at markets 236 then 258.
  No civ or settlement store holds a material two-market lot. The two distance means are build-4's to read.
