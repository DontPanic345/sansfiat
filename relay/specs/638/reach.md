# #638 build-3: one `story reach` game on small 2, civ 1, judged

Run on the build-3 commit (the Reach player: `script::Reach`).

```
$ sansfiat story reach --seed 2 --size small --civ 1 --save reach.json
reach on small seed 2: led civ Red against Gold, 200 turns past the pick (3 civs alive, 0 capitals fallen), saved to /tmp/r/reach.json; game over at +200: Red won by the limit; largest army 4, farthest 19 steps (at +122), most at a rival capital 0.0, first at one never, first capital fell never

$ sansfiat judge reach.json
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
clan motion, led civ (game / control / idle): won 46 freed 23 lost 9 gift 0 trade 0 / won 2 freed 2 lost 6 gift 0 trade 0 / won 0 freed 0 lost 0 gift 0 trade 0
clan motion by civ (game): 453: won 46 freed 23 lost 9 gift 0 trade 0; 454: won 13 freed 14 lost 29 gift 0 trade 0; 455: won 20 freed 19 lost 18 gift 9 trade 2
clan motion by civ (control): 453: won 2 freed 2 lost 6 gift 0 trade 0; 454: won 4 freed 2 lost 4 gift 0 trade 0; 455: won 3 freed 6 lost 0 gift 1 trade 0
fight (game / control): people fallen 26.33 / 9.13, tiles taken 13 / 4, armies surrendered 4 / 0
fight by civ (game): 453: fallen 3.00 taken 0 surrendered 3; 454: fallen 7.11 taken 7 surrendered 0; 455: fallen 16.22 taken 6 surrendered 1
fields (game / control): farming share at +200 0.075 / 0.095, field tiles at +200 21 / 18, store turns at a pack 189 / 198 of 200
trade (game): army-turns fed at a foreign market 5 (food 0.6 of 25.0 needed), at its own 0, unit-turns trading 5; trades 28393, largest count share at +200 grain 19.2%, by worth grain 36.4%
settling, led civ (game / control): settled at +100 7/60 clans (101/428 people) / 5/36 clans (79/327 people), at +200 7/65 clans (104/470 people) / 5/35 clans (84/339 people), settles 5 / 4, back to gathering 1 / 0; towns at +200 1 / 0, capital towns 0 / 0
player orders: 204 (move 179, raise 25), 102.00 per 100 turns; turns with none 0 of 200, longest run 0
player lines: 0 refused, 0 noted
```

## Reading

- Red (civ 453), played by `script::Reach`, ends first at 46.9% against 32.9% when every civ is on the AI and 28.7% idle.
  The place is rank 1 in all three; the Standing is not the same: the Reach player wins 46 clans by army, frees 23 of
  Blue's and Gold's, and loses 9 to their armies (the control's Red: 2, 2, 6). It gives no gift (0) and trades none (0).
- Orders: 204 accepted in 200 turns (179 moves, 25 raises); refusals are ignored by `Reach` and are not in the log.
- Largest army 4 (the capital's garrison), farthest 19 steps out at +122. No capital fell.
- Clan motion (won / freed / lost / gift / trade) is the new block of `judge`: per civ in the game and in the control,
  and for the led civ beside idle. The AI civs (454, 455) win and free clans too: against a Reach player they
  win 13 and 20 and lose 29 and 18, so the clans change hands both ways.
