# #553 probe

A sketch of the whole piece on `b5def2c` (`probe.diff`): every civ on the AI, from the pick to +200. With beer off
its `run --events-json` output is byte for byte main's on small 2 and small 9, and its `run` output on medium 8. To run it:
apply the diff in a detached worktree, `cargo build --release -p engine --examples` from `engine/`, then
`target/release/examples/beer "ON=0" "FED=1 MEM=0.8 ALL=1 DRAW=20 HOME_=1"`. The first value given for a name wins.

**Columns.** `capT200`: capitals that read as towns at +200, of `alive`. `capTurns`: the same, a mean over the 200 turns, so
less noisy. `atciv200`, `share%`, `atcivAvg`: clans whose market is a living civ's (capital or settlement) at +200, their
share of all clans (a mean of the maps), and the count's mean over the turns. `atcap200`: at a capital's only. `caphomes`: clans living on a
capital at +200. `brewers`: settled clans with fields at +200, whether or not they brew. `beerMade`: beer a turn. `feastT`: the feasts' strengths, summed, a mean turn. `starve%`:
starving clan-turns. `joined`, `land`: clans joined, clans that changed civ.

## The seven retro maps

| Setting | capT200 | capTurns | alive | atciv200 | share% | atcivAvg | caphomes | beerMade | starve% | people | joined |
|---|---|---|---|---|---|---|---|---|---|---|---|
| no beer (main) | 3 | 2.0 | 17 | 285 | 19.6 | 236 | 29 | 0 | 4.36 | 11148 | 442 |
| **the start** (draw 20, home 1, gift 4) | 5 | 5.5 | 16 | 365 | 22.2 | 311 | 40 | 184 | 4.43 | 10780 | 581 |
| draw 10 | 6 | 5.4 | 18 | 370 | 27.0 | 320 | 37 | 185 | 4.63 | 10870 | 577 |
| home 0.5 | 3 | 3.8 | 17 | 410 | 28.7 | 349 | 30 | 182 | 4.62 | 10718 | 562 |
| home 0 | 3 | 2.6 | 16 | 365 | 24.5 | 365 | 32 | 181 | 4.55 | 10830 | 664 |
| gift 2 | 3 | 3.0 | 17 | 349 | 23.8 | 291 | 29 | 163 | 4.77 | 10827 | 559 |
| a beer costs a day, not half | 7 | 6.5 | 16 | 349 | 23.7 | 310 | 39 | 179 | 4.54 | 11051 | 546 |
| beer no better than nothing toward leaning | 6 | 6.9 | 15 | 376 | 25.4 | 346 | 42 | 204 | 4.72 | 10812 | 638 |
| brewed, never given | 1 | 0.7 | 15 | 226 | 15.6 | 203 | 21 | 170 | 4.03 | 10792 | 368 |

## Twelve small maps nothing was tuned on (seeds 20 to 31)

| Setting | capT200 | capTurns | alive | atciv200 | share% | atcivAvg | caphomes | starve% | people | joined |
|---|---|---|---|---|---|---|---|---|---|---|
| no beer (main) | 3 | 3.1 | 31 | 450 | 26.0 | 413 | 31 | 4.64 | 9073 | 608 |
| **the start** | 7 | 5.8 | 30 | 524 | 30.7 | 462 | 42 | 4.56 | 8991 | 673 |
| draw 10 | 5 | 5.4 | 30 | 511 | 30.0 | 474 | 40 | 4.62 | 8957 | 700 |
| home 0.5 | 4 | 4.5 | 30 | 516 | 30.6 | 478 | 39 | 4.62 | 8922 | 718 |
| home 0 | 2 | 2.1 | 29 | 495 | 29.3 | 455 | 31 | 4.84 | 8989 | 730 |
| brewed, never given | 3 | 3.5 | 30 | 471 | 27.7 | 429 | 31 | 4.54 | 8966 | 708 |

## What it says

- **The draw brings clans to the market; the home pull makes the town.** Without the home pull, capital towns stay at the
  control's on both sets. Without the feast, brewing gains nothing.
- **What is brewed must be spare.** Brewing all the grain past what a clan eats in full, whether or not it left the clan fed,
  took starving clan-turns from 4.4% to between 5% and 7%. Only what leaves it fed: 4.4%.
- **Brewing only from last turn's store makes next to nothing**: 7 beer a turn over the seven maps. Clans hold little grain past their need; the
  spare is in the year's harvest.
- **One game's towns are noise.** Of settings that differ little, one reads 3 and another 7 on the seven maps. Read `capTurns` and both map sets.
- Feasts at the capital alone gave 7 capital towns and 378 clans at civs' markets, and at every store 8 and 436 (an earlier form in which
  the civ's own clans took no share). Every store it is.
- It isn't even: on small 3, one civ takes both others' capitals and clans at civs' markets end at 8 against 23.

## A led civ that does little (`led.rs` of #551, 60 turns)

Capitals fallen, of 21 led civs: with two warriors 3 with no beer and 4 with it; with four, 3 and 4.

## Small 9 from the pick, led Gold (civ 349, capital 235, market 346, pick 249), doing nothing

| Turn | No beer: clans at its market | Feast at the default | Feast strength | Beer gift 0 |
|---|---|---|---|---|
| +1 | 1 (its own clan, 318) | 1 | 0 | 1 |
| +2 | 1 | 1 | 0.20 | 1, store 2.8 beer |
| +5 | 1 | 9: 80, 81, 231, 245, 310, 319, 329 and 330 came | 0.45 | 1 |
| +6 | 1 | 16 | 0.44 | 1, store 5.4 |
| +9 | 1 | 17, two of them unaligned | 0.41 | 1 |
| +12 | 1 | 17, and 6 homes on the capital, from 1 | 0.38 | 1 |

Clan 318 brews 0.6 to 5.7 beer a turn. With no army, the feasting Gold falls between +12 and +20, and the one that keeps
its beer between +20 and +30: raise warriors when playing it on.

## Spec-review: 24 small maps nobody had run (seeds 40 to 63)

| Setting | capT200 | capTurns | alive | atciv200 | share% | atcivAvg | caphomes | starve% | people | joined |
|---|---|---|---|---|---|---|---|---|---|---|
| no beer (main) | 9 | 7.5 | 55 | 835 | 25.4 | 775 | 68 | 4.77 | 18623 | 1165 |
| **the start** | 13 | 12.4 | 57 | 1055 | 32.1 | 974 | 79 | 5.21 | 18031 | 1423 |
| brewed, never given | 5 | 3.5 | 57 | 802 | 24.1 | 765 | 61 | 4.84 | 18107 | 1061 |

The gain is real and is the feast's, not the brewing's. Starving rises by 0.44 points here, just inside build-3's half point.

More settings on the seven retro maps (the start and the control read as in the first table):

| Setting | capT200 | capTurns | alive | atciv200 | atcivAvg | starve% |
|---|---|---|---|---|---|---|
| gift 1 | 3 | 3.4 | 17 | 343 | 299 | 4.22 |
| gift 8 | 6 | 5.1 | 17 | 399 | 353 | 4.74 |
| brewing at most 0.09, 0.11 or all of its days | 5 | 5.5 | 16 | 365 | 311 | 4.43 |
| at most 0.03 of its days | 7 | 7.1 | 19 | 442 | 362 | 4.98 |
| hold 1 | 3 | 4.0 | 16 | 332 | 323 | 4.79 |

- The cap on brewing days (0.1) never binds; `hold` does. The plan drops the cap.
- Over six retro maps (all but large 8): beer traded at a market in 7 market-turns, so the levy is what fills a civ's cups; no army was ever
  paid in beer. A map has 10 to 126 clan-turns of a starving clan that holds beer.
- Small 9, led Gold, gift 0: clan 425 starves at +17 and +18 with no food, its beer going 0.92 to 0.64, which is spoiling alone.
  Watched: clan 463 at +31 and +32, 445 at +46, 499 at +47.
