# Reach on small 2

Chrome loads the 12-turn Reach save at turn 293 and plays on to 294.

The staged test reinforces the capital from three warriors to four and marches the second army to the named clan, which joins Red. The CLI test judges a 12-turn Reach save.

Sweep clan motion covers the first 200 judged turns and uses the no-army game as its control. The game judge reports the full played interval beside the all-AI and idle games.

D8 is not met in this step. The four-column report compiles. Build-5 runs the sweep and records the 21 rows in readings.md.

```text
$ sansfiat story reach --seed 2 --size small --civ 1 --save /tmp/sansfiat-651-reach.json
reach on small seed 2: led civ Red against Gold, 200 turns past the pick (3 civs alive, 0 capitals fallen), saved to /tmp/sansfiat-651-reach.json; game over at +200: Red won by the limit; largest army 4, farthest 19 steps (at +122), most at a rival capital 0.0, first at one never, first capital fell never
$ sansfiat judge /tmp/sansfiat-651-reach.json
turn 281 (+0): civ 453 21.5%, civ 454 21.2%, civ 455 8.4%; leader civ 453
turn 291 (+10): civ 453 27.2%, civ 454 24.4%, civ 455 6.1%; leader civ 453
turn 301 (+20): civ 453 33.1%, civ 454 27.5%, civ 455 5.2%; leader civ 453
turn 311 (+30): civ 453 35.6%, civ 454 27.6%, civ 455 5.1%; leader civ 453
turn 321 (+40): civ 453 38.3%, civ 454 27.4%, civ 455 5.5%; leader civ 453
turn 331 (+50): civ 453 40.7%, civ 454 28.9%, civ 455 4.7%; leader civ 453
turn 341 (+60): civ 453 42.3%, civ 454 28.3%, civ 455 4.2%; leader civ 453
turn 351 (+70): civ 453 43.1%, civ 454 28.3%, civ 455 4.2%; leader civ 453
turn 361 (+80): civ 453 43.5%, civ 454 28.1%, civ 455 4.3%; leader civ 453
turn 371 (+90): civ 453 43.4%, civ 454 28.7%, civ 455 4.0%; leader civ 453
turn 381 (+100): civ 453 43.6%, civ 454 28.5%, civ 455 3.9%; leader civ 453
turn 391 (+110): civ 453 44.1%, civ 454 26.8%, civ 455 4.2%; leader civ 453
turn 401 (+120): civ 453 45.1%, civ 454 28.7%, civ 455 3.4%; leader civ 453
turn 411 (+130): civ 453 47.3%, civ 454 28.1%, civ 455 4.1%; leader civ 453
turn 421 (+140): civ 453 45.8%, civ 454 26.1%, civ 455 5.4%; leader civ 453
turn 431 (+150): civ 453 46.5%, civ 454 26.3%, civ 455 4.3%; leader civ 453
turn 441 (+160): civ 453 45.5%, civ 454 27.8%, civ 455 3.3%; leader civ 453
turn 451 (+170): civ 453 46.2%, civ 454 26.0%, civ 455 5.0%; leader civ 453
turn 461 (+180): civ 453 46.7%, civ 454 26.4%, civ 455 3.5%; leader civ 453
turn 471 (+190): civ 453 47.7%, civ 454 26.4%, civ 455 3.5%; leader civ 453
turn 481 (+200): civ 453 46.9%, civ 454 26.0%, civ 455 4.4%; leader civ 453
led civ 453: Standing at +200 46.9% (rank 1) in the game, 32.9% (rank 1) with every civ on the AI, 28.7% (rank 1) idle led civ
end (game / control / idle): limit +200 rank 1 / limit +200 rank 1 / limit +200 rank 1
land (game / control): 44 / 60 tiles claimed
doubt (game / control): lead changes 2 / 2, spread +200 0.424 / 0.286, swings 5 / 2
motion (game / control): clans changed 146 / 18, people 706.2 / 71.9, land tiles 180 / 45, clans left 6 / 1, claimed tiles taken 70 / 6
clan motion civ 453 (game / control): won by army 46/2, freed 23/2, lost to army 9/6, joined by gift 0/0, joined by trade 0/0
clan motion civ 453 (game / idle): won by army 46/0, freed 23/0, lost to army 9/0, joined by gift 0/0, joined by trade 0/0
clan motion civ 454 (game / control): won by army 13/4, freed 14/2, lost to army 29/4, joined by gift 0/0, joined by trade 0/0
clan motion civ 454 (game / idle): won by army 13/1, freed 14/0, lost to army 29/1, joined by gift 0/0, joined by trade 0/0
clan motion civ 455 (game / control): won by army 20/3, freed 19/6, lost to army 18/0, joined by gift 9/1, joined by trade 2/0
clan motion civ 455 (game / idle): won by army 20/4, freed 19/1, lost to army 18/0, joined by gift 9/1, joined by trade 2/2
fight (game / control): people fallen 26.33 / 9.13, tiles taken 13 / 4, armies surrendered 4 / 0
fight by civ (game): 453: fallen 3.00 taken 0 surrendered 3; 454: fallen 7.11 taken 7 surrendered 0; 455: fallen 16.22 taken 6 surrendered 1
fields (game / control): farming share at +200 0.075 / 0.095, field tiles at +200 21 / 18, store turns at a pack 189 / 198 of 200
trade (game): army-turns fed at a foreign market 5 (food 0.6 of 25.0 needed), at its own 0, unit-turns trading 5; trades 28393, largest count share at +200 grain 19.2%, by worth grain 36.4%
settling, led civ (game / control): settled at +100 7/60 clans (101/428 people) / 5/36 clans (79/327 people), at +200 7/65 clans (104/470 people) / 5/35 clans (84/339 people), settles 5 / 4, back to gathering 1 / 0; towns at +200 1 / 0, capital towns 0 / 0
player orders: 204 (move 179, raise 25), 102.00 per 100 turns; turns with none 0 of 200, longest run 0
player lines: 0 refused, 0 noted
```
