# #554 the page, on the tuned rule

Small 2, replayed through +200 on review commit 55a43b8. `node relay/specs/554/replay.mjs` (after `engine/build-web.sh`) replays it, asserts each step, and writes
`page/readings.json` (every panel, row and mark) and the shots. `engine/www/play/trade.mjs` (in all.mjs) has the staged checks. Turns below are
the page's; the pick is 281. The replay's turns, ids and claim are constants at its top.

## Cut: lead Gold (455), clan 134 (Blue, 454), turn 300 (pick +19)

Clan 134 goes to festival 35 (tile 350) and trades at festival 36 (tile 155), over 350, 349, 318, 288, 259, 231, 204, 179, 155.

| | share | days | offered | back | worth that turn, in food |
|---|---:|---:|---|---|---:|
| Turn 300 | 5% | 1.51 | salt 1.60 | 0.20 of foods and animals, obsidian 0.03 | 0.37 |
| 301, no order | 5% | 1.51 | salt 1.80 | 0.22 of foods and animals, obsidian 0.05 | 0.47 |
| 301, after the claim | 0 | 0 | nothing | nothing | 0 |

The order, at 300 with Claim (P): tiles 179, 205, 204. None is clan 134's ground (349, 350, 351, 381), and it stays Blue's at festival 35.
The route ends `cut` at tile 204 by Gold: feed item, red dashes on the old path, a cross, no marks; the panel reads "Last cut turn 300 at
(-7, 6) by Gold's land". Shots `cut-before`, `cut-feed`, `open-after`.

## Watched

- **Flow (turn 284, clan 134, 35 → 114):** salt 0.30 out, four foods back, 2.5 days (10%), 0.23 food. Marks at clock 1000 and 1400 in
  readings.json; `flow-t1000`, `flow-t1400`, `flow-off`, `overview` (9 routes). `flow-phone` is the same turn at 390 × 844, taken by hand, not by the replay:
  the route, its marks and the panel read, and the panel scrolls.
- **A traced resale (turn 284):** clan 306 (festival 291) sells 0.82 salt at festival 114, all of it last traded elsewhere, for 0.59 food.
  The clearing's rows balance good by good. Clan 462 (festival 114) buys there and its lots read source 697 → market 291 → market 114.
- **A share decision (clan 19, 32 → 31, 20 days there and back):**

| Turn | share | days | food that turn | food a day, learnt | expected | read from |
|---:|---:|---:|---:|---:|---:|---|
| 290 | 5% | 1.34 | 0.135 | 0.100 | 0.108 | the markets |
| 291 | 5% | 1.34 | 0.134 | 0.100 | 0.134 | its returns |
| 292 | 10% | 2.68 | 0.272 | 0.100 | 0.251 | its returns |
| 293 | 10% | 2.68 | 0.275 | 0.101 | 0.176 | its returns |
| 294 | 5% | 0.66 | 0.067 | 0.101 | 0.066 | its returns |

  Five returns in, it trusts what the route has brought and adds a notch. Then what its salt would still fetch falls (0.66 left at 290, 0.30 at
  294), so it expects less and gives the notch back. The walk costs the same throughout.
- **At +200 (turn 481):** clan 654 (home 44) holds 0.66 salt dug at tiles 422 and 419, last traded at markets 236 then 32. No civ or settlement
  store holds a material two-market lot. The seven-map distances are in judge.md.
