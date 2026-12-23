# Gifts: the turns with a clan to reach, and the food given (build-1)

`probe/reach.rs` on this build (run with `ai` and `idle`), beside `probe/reach.txt` (main). 100 turns past the pick. "Reach" is the turns with a clan to reach at any store of the civ; "given" is food a turn.

## ai

| map, civ | turns, build | reach, main | reach, build | given, main | given, build |
|---|---|---|---|---|---|
| small61288 Red 304 | 100 | 48 | 16 | 0.03 | 0.21 |
| small61288 Blue 305 | 100 | 4 | 4 | 0.03 | 0.03 |
| small61288 Gold 306 | 100 | 73 | 73 | 0.00 | 0.00 |
| small2 Red 453 | 100 | 35 | 22 | 0.00 | 0.46 |
| small2 Blue 454 | 100 | 29 | 8 | 0.00 | 0.04 |
| small2 Gold 455 | 64 | 4 | 4 | 0.00 | 0.00 |
| small3 Red 174 | 100 | 72 | 72 | 0.04 | 0.04 |
| small3 Blue 175 | 100 | 28 | 28 | 0.08 | 0.08 |
| small3 Gold 176 | 20 | 1 | 1 | 0.00 | 0.00 |
| small6 Red 410 | 47 | 22 | 22 | 0.00 | 0.00 |
| small6 Blue 411 | 100 | 27 | 27 | 0.00 | 0.00 |
| small6 Gold 412 | 100 | 85 | 85 | 0.04 | 0.04 |
| small9 Red 347 | 100 | 12 | 12 | 0.07 | 0.07 |
| small9 Blue 348 | 100 | 8 | 8 | 0.07 | 0.07 |
| small9 Gold 349 | 100 | 16 | 16 | 0.00 | 0.00 |
| medium8 Red 744 | 100 | 0 | 0 | 0.00 | 0.00 |
| medium8 Blue 745 | 100 | 0 | 0 | 0.00 | 0.00 |
| medium8 Gold 746 | 100 | 0 | 0 | 0.00 | 0.00 |
| medium9 Red 590 | 100 | 0 | 0 | 0.00 | 0.00 |
| medium9 Blue 591 | 100 | 0 | 0 | 0.00 | 0.00 |
| medium9 Gold 592 | 100 | 5 | 5 | 0.01 | 0.01 |
| large8 Red 1599 | 100 | 0 | 0 | 0.00 | 0.00 |
| large8 Blue 1600 | 100 | 0 | 0 | 0.00 | 0.00 |
| large8 Gold 1601 | 100 | 74 | 74 | 0.64 | 0.64 |

## idle

| map, civ | turns, build | reach, main | reach, build | given, main | given, build |
|---|---|---|---|---|---|
| small61288 Red 304 | 39 | 29 | 29 | 1.69 | 1.69 |
| small61288 Blue 305 | 100 | 0 | 0 | 0.00 | 0.00 |
| small61288 Gold 306 | 27 | 20 | 20 | 1.33 | 1.33 |
| small2 Red 453 | 41 | 1 | 1 | 0.00 | 0.00 |
| small2 Blue 454 | 50 | 1 | 1 | 0.00 | 0.00 |
| small2 Gold 455 | 100 | 7 | 7 | 0.16 | 0.16 |
| small3 Red 174 | 3 | 2 | 2 | 0.67 | 0.67 |
| small3 Blue 175 | 31 | 19 | 19 | 1.23 | 1.23 |
| small3 Gold 176 | 15 | 1 | 1 | 0.00 | 0.00 |
| small6 Red 410 | 4 | 2 | 2 | 1.00 | 1.00 |
| small6 Blue 411 | 4 | 2 | 2 | 0.50 | 0.50 |
| small6 Gold 412 | 100 | 5 | 5 | 0.10 | 0.10 |
| small9 Red 347 | 5 | 3 | 3 | 0.80 | 0.80 |
| small9 Blue 348 | 100 | 5 | 5 | 0.14 | 0.14 |
| small9 Gold 349 | 72 | 1 | 1 | 0.00 | 0.00 |
| medium8 Red 744 | 100 | 1 | 1 | 0.06 | 0.06 |
| medium8 Blue 745 | 100 | 5 | 5 | 0.10 | 0.10 |
| medium8 Gold 746 | 100 | 0 | 0 | 0.00 | 0.00 |
| medium9 Red 590 | 100 | 2 | 2 | 0.06 | 0.06 |
| medium9 Blue 591 | 100 | 5 | 9 | 0.12 | 0.24 |
| medium9 Gold 592 | 100 | 6 | 6 | 0.12 | 0.12 |
| large8 Red 1599 | 100 | 0 | 0 | 0.00 | 0.00 |
| large8 Blue 1600 | 51 | 1 | 1 | 0.00 | 0.00 |
| large8 Gold 1601 | 4 | 4 | 4 | 2.00 | 2.00 |

## Reading

- D1: a settlement gives. Red on the AI gives 0.21 a turn on small 61288 (main 0.03) and 0.46 on small 2 (main 0.00), the prototype's readings.
- The turns with a clan to reach fall where a civ gives more: a clan given to joins.
- Led and idle, no civ has a settlement, so the gift is as on main but for medium 9 Blue (0.12 to 0.24), as in the prototype.
- AC2 on the eight maps: turns, over both runs, on which the gift reached nobody and `gift_near` named no market: 0. The harness counted them with two added lines (`gifts::gift_reach == 0 && gifts::gift_near(..).is_none()`).
