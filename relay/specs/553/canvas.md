# #553 build-3: what a feast is worth

## The numbers left (`data/beer.rs`)

| | Was | Is | Why |
|---|---|---|---|
| `draw` | 15 days | 35 days | Felt by clans that live near. It fades with the walk, so a clan 5 days out reads 25 |
| `far` | none | 18 days | The draw fades evenly to nothing at an 18-day walk there and back |
| `memory` | 0.8 | 0.65 | The cups count sooner, up and down. At 0.5 a dozen clans come in one turn |
| `habit` | none | 0.95 | What clans are used to (`Market.usual`) follows the feast up at once and falls 5% a turn |
| `miss` | none | 1 | A feast short of the usual loses that much again: stopped, it takes from the festival's worth |

`gift` 4, `cap` 20, `each` 0.1, `worth` 3, `home` 1, `least` 0.05, `quiet` 10 and brewing are as they were. `SAVE_VERSION` is 47.

**Two rules are new**, both in `beer::draw`: the pull fades with the walk, and a feast that runs short is missed.

## What changed my mind

1. **Stopping the beer cost a host nothing it would notice.** At the old numbers Gold (small 9) stopped at +25 and went from 22 clans to 22, 22
   and 20 over 15 turns. By then the clans had company there and had joined it, and those hold them without beer. No setting of the draw,
   the memory or the cup changed that without starving clans. The habit does: Gold goes 23 to 15 in ten turns and gets them back.
2. **The clans that starved were the ones that walked furthest** (`who.rs`, the 19 maps). With a 30-day draw and no fade, a civ's clans walking 8 days or more
   went from 2.1% of clan-turns to 5.7%, and 12.3% of them starved. With the fade at 18 they are 3.7% and 11.1%. Telling hungry clans
   to ignore the feast didn't help (5.09% and 5.38% starving), so that rule isn't in.
3. **`miss` at 2 empties a market** (291 clans to 79 in 12 turns), so it is 1.

## Settings tried

`stop` and `double`: the clans at 18 to 25 feasting civs' capital markets when the beer gift is set to 0, or to 8, at +40, against the same
turn left alone (`lever.rs`, 19 maps). Then `beer.rs`: retro seven / small 20 to 31. `F` is `far`, `h` is `habit`; blank means no such rule.

| Setting | stop +5 | stop +12 | stop +20 | double +12 | capTurns | atciv200 | atcivAvg | starve% |
|---|---|---|---|---|---|---|---|---|
| no beer (control) | | | | | 2.0 / 3.1 | 285 / 450 | 236 / 413 | 4.36 / 4.64 |
| as build-2 left it | −6% | −13% | −15% | +7% | 7.2 / 5.4 | 476 / 503 | 390 / 463 | 4.60 / 4.92 |
| memory 0.5 | −6% | −7% | −6% | +4% | 5.9 / 5.0 | 438 / 614 | 383 / 527 | 4.81 / 4.94 |
| memory 0.5, draw 30 | −10% | −19% | −20% | +5% | 6.0 / 5.4 | 534 / 576 | 400 / 502 | **5.05** / 5.06 |
| the same, the hungry ignore it | −13% | −17% | −22% | +8% | 6.6 / 6.4 | 390 / 597 | 366 / 502 | **5.09** / **5.38** |
| memory 0.5, draw 30, F 10 | −2% | −1% | −5% | +3% | 6.6 / 5.2 | 327 / 474 | 279 / 438 | 4.53 / 4.28 |
| memory 0.5, draw 30, F 20 | −6% | −8% | −9% | +2% | 7.3 / 4.8 | 413 / 539 | 357 / 484 | 4.61 / 4.69 |
| memory 0.65, draw 35, F 18 | −5% | −12% | −14% | +3% | 7.2 / 5.1 | 382 / 556 | 339 / 503 | 4.49 / 4.58 |
| the same, miss 1, h 0.9 | −13% | −17% | −14% | +5% | 6.3 / 4.7 | 417 / 539 | 347 / 499 | **4.91** / 4.72 |
| the same, miss 2, h 0.9 | −66% | −72% | −61% | +1% | 3.9 / 4.9 | 374 / 557 | 310 / 475 | **5.03** / 4.82 |
| **left: miss 1, h 0.95** | −19% | −34% | −30% | +2% | 6.8 / 4.8 | 413 / 592 | 348 / 514 | 4.77 / 4.59 |
| the same, F 16 | −16% | −36% | −37% | +1% | 5.8 / 5.2 | 291 / 499 | 302 / 462 | 4.43 / 4.58 |
| the same, F 14 | −19% | −33% | −29% | +2% | 6.9 / 5.3 | 353 / 464 | 319 / 448 | 4.70 / 4.28 |

Bold starving is over the half-point bound. About fifteen more (a cup of 0.15 or 0.2, home 2, draw 20, 25, 40 or 50, F 8, 14 or 16 without the miss, memory 0.7) did no better: a cup of 0.15 or 0.2 makes feasts weaker,
and three fades (F 8 or 10, and F 16 with draw 50) left fewer clans at +200 on the retro seven than the control (257 to 262).
At F 16 the retro count at +200 is 291 against the control's 285, too thin to hold, so F stays at 18.

## What must hold

| Bound | Reading | |
|---|---|---|
| AC3, seven retro | capital towns at +200 6 against 3, over the turns 6.8 against 2.0; clans 413 against 285, over the turns 348 against 236 | met |
| AC3, small 20 to 31 | 5 against 3, 4.8 against 3.1; 592 against 450, 514 against 413 | met |
| AC3, the 19 together | 11 against 6; 1005 against 735 | met |
| Starving within half a point | +0.41 on the retro seven, −0.05 on the twelve | met, with little room on the retro seven |
| Led civs that fall, of 21 | two warriors 5 against 3; four 4 against 3 | met, at the bound with two warriors |
| AC2's page check | below | met |

Maps 40 to 63 were not run.

## Small 9 led by Gold, on the page

Pick 249, market 346. Warriors raised from +9, six by +30.

- **AC2.** The feed names the feast at +2 ("Gold holds a feast at (-6, 10): 1 clan drinks its beer"). Clans at the market, from the Feast row: 1 at +2, 9, 14, 16, 17, 20, 19 and 20
  at +9. Build-2's game with no beer has 1 throughout. `watch.rs` reads 21 at +12.
- **Stop at +30.** 23, 23, 22, 21, 19, 18, 17, 17, 17, 16, 15 clans over ten turns. The civ's Feast row reads "its clans miss the beer and may leave", the
  festival's "cups 0% full · −9.1 days: less than its clans are used to" (`page/build3-stopped.png`), and a clan that left "went to the festival at (-3, 12): worth
  11.9 to it; the beer ran short at its old one".
- **Pour 8 from +40.** 20 clans after two turns, 25 after six, 24 at +60 (`page/build3-end60.png`). Clans 81, 86, 245, 329 and 370, gone by +40, are back.
- With no army Gold falls at +18, so a feast doesn't guard a capital.

## The five questions

1. **Is giving beer a choice?** Downward, yes: stopping costs a third of the clans in 12 turns. On small 2 (`choice.rs`) Red goes from 21 clans to 3 and its food store
   from 43 to 0, while Blue's market grows from 21 to 31 in the first ten turns; giving again brings back 19. Upward it is weak: doubling the gift adds 2%, because most stores
   run out. The reason to hold back is that clans get used to what they are given, and the store carries only two or three turns' beer, as 30% spoils a turn.
2. **Is the arrival too much?** Eight clans at +3 and five more at +4, almost all Gold's own that had been walking elsewhere. Red's and Blue's markets don't
   empty (small 9 to +80: Red 10 to 15 clans and Blue 9 to 15; with no beer 10 to 14 and 9 to 14). None to three of the 16 to 24 are hungry on a sampled turn.
3. **Does the town stand?** Gold's capital holds 5 to 9 homes from +10 to +80, through 20 dry turns, and no home there was starving on the turns sampled, one in five.
4. **Does it run away?** Civs alive at +200 are 18 against the control's 17, and 31 against 31. On small 3, watched on the page with no civ led, Red takes Gold at turn 198,
   before Red's first feast, so beer didn't do it; Blue goes from 7 clans to 9. Nothing here proves a rival can always answer: a civ with no settled clan has no beer to answer with.
5. **Does the map tell it?** The jar shows a feast and goes when it stops. The map alone doesn't say why clans leave; the panels and the clans' reasons do.

## Harnesses

`lever.rs`, `who.rs` and `choice.rs` run as `beer.rs` does (copy to `core/examples/`): 15 s, 15 s a setting, and a few seconds a game.
