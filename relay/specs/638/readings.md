# #638 build-5 · Readings

| Line | Reading |
| --- | --- |
| Goal | **Met.** Red wins clan 2 and frees then wins clan 343. Chrome and the text view both show the intermediate freed turn. Watched armies win clans on all seven maps. |
| AC1 | **Met.** The Red warrior wins clan 2 at the end of its arrival turn. The watched games record 524 army joins across all seven maps. |
| AC2 | **Met.** Clan 343 is unaligned with freer 453 on event turn 292 and joins Red on 293. The watched runs log 190 freeings and each clan’s next join below. |
| AC3 | **Met.** Clan 2 remains Red after army 468 leaves and through turn 304. |
| AC4 | **Met.** Red claims the home of clan 429 with no join. Reach names warrior and clan 2. There are zero land joins on each of the seven maps. |
| AC6 | **Met.** The page’s people sum, 270.775 / 962.586, gives the displayed 28.1%. Standing at the pick agrees with the base to its displayed precision for all 21 civs. |
| D2 | **Not met for the event field.** Zero post-pick joins or leaves by land. All 190 freeings are army actions, and all 190 lack the required structured `by` value. See the repro in [notes.md](notes.md). |
| D3 | **Met.** Eight direct clan-home readings preserve alignment. In each, the clan already belongs to the taker. The other 148 have separate alignment events. The staged claim test covers a clan staying with its former tile owner. |
| D4 | **Met.** 12 gift joins and 13 trade joins, versus 7 and 9 on the base. The staged Chrome check in build-2 records a freed clan rejoining Red by gift before Blue frees it again. |
| D6 | **Not met.** Every surviving civ wins by army, 101 of 190 reachable freeings are answered, and AI-led beats idle on 16 of 21 rows. Red on small 6 ties idle at 0%, with a 42.2-point Reach lead versus 25.0 points in m5. The watched small 2 page records freeings for two of three civs. 47 of 111 latest notes lack a clan, rival army, capital or post. |
| D8 | **Met.** 21 rows with Standing and place for all four controls. The benchmark base has three controls. |

D5 shares the pick and page evidence for AC6. D7 shares the panel, feed and inspect evidence for AC2.
See [page.md](page.md) for the player’s turn-by-turn evidence and both shots.

## Sweep against relay/638-base

Release `sansfiat sweep --judge --json` on this branch and on a clean `origin/relay/638-base` worktree at b3a4146, then `sansfiat judge --compare base.json piece.json`. The complete reports are [base.json.gz](base.json.gz) and [piece.json.gz](piece.json.gz).

### Led Standing and place at each game’s end

| Map | Civ | Reach | AI-led | Idle | Unled |
| --- | --- | --- | --- | --- | --- |
| small 2 | Red 453 | 41.7% / 1 | 39.1% / 1 | 27.8% / 2 | 42.8% / 1 |
| small 2 | Blue 454 | 43.1% / 1 | 46.9% / 1 | 0.0% / 3 | 0.0% / 3 |
| small 2 | Gold 455 | 7.9% / 3 | 9.9% / 3 | 3.4% / 3 | 26.8% / 2 |
| small 3 | Red 174 | 43.5% / 1 | 0.0% / 3 | 0.0% / 3 | 0.0% / 3 |
| small 3 | Blue 175 | 5.5% / 2 | 12.9% / 2 | 7.7% / 2 | 25.0% / 1 |
| small 3 | Gold 176 | 0.0% / 3 | 0.0% / 3 | 0.0% / 3 | 11.0% / 2 |
| small 6 | Red 410 | 42.2% / 1 | 0.0% / 3 | 0.0% / 3 | 34.2% / 1 |
| small 6 | Blue 411 | 22.2% / 3 | 27.9% / 2 | 0.0% / 3 | 21.0% / 3 |
| small 6 | Gold 412 | 29.9% / 1 | 20.2% / 2 | 8.8% / 2 | 22.2% / 2 |
| small 9 | Red 347 | 31.1% / 1 | 22.9% / 1 | 0.0% / 3 | 38.9% / 1 |
| small 9 | Blue 348 | 21.1% / 2 | 17.2% / 2 | 8.6% / 3 | 17.7% / 2 |
| small 9 | Gold 349 | 47.0% / 1 | 0.0% / 3 | 9.9% / 3 | 0.0% / 3 |
| medium 8 | Red 744 | 22.2% / 1 | 15.1% / 1 | 10.7% / 1 | 14.4% / 1 |
| medium 8 | Blue 745 | 7.7% / 3 | 5.2% / 3 | 3.2% / 3 | 8.3% / 2 |
| medium 8 | Gold 746 | 7.6% / 3 | 7.1% / 3 | 7.1% / 3 | 7.4% / 3 |
| medium 9 | Red 590 | 6.7% / 3 | 10.1% / 3 | 5.6% / 3 | 10.5% / 3 |
| medium 9 | Blue 591 | 17.7% / 2 | 21.9% / 1 | 9.9% / 2 | 15.5% / 2 |
| medium 9 | Gold 592 | 19.5% / 1 | 22.0% / 1 | 3.2% / 3 | 23.0% / 1 |
| large 8 | Red 1599 | 4.5% / 2 | 10.2% / 2 | 4.8% / 2 | 8.6% / 2 |
| large 8 | Blue 1600 | 6.8% / 2 | 0.0% / 3 | 0.0% / 3 | 17.7% / 1 |
| large 8 | Gold 1601 | 0.0% / 3 | 16.2% / 1 | 0.0% / 3 | 0.1% / 3 |

### Red versus the m5 readings

| Map | Piece Reach | Piece AI-led | m5 Reach | m5 AI |
| --- | --- | --- | --- | --- |
| small 2 | 41.7% | 39.1% | 89.5% | 33.8% |
| small 6 | 42.2% | 0.0% | 51.7% | 26.7% |
| medium 8 | 22.2% | 15.1% | 51.9% | 16.3% |

### Score totals

| Score | Base | Piece |
| --- | --- | --- |
| doubt.lead_changes | 9 | 9 |
| doubt.maps_with_lead_change | 5 | 4 |
| doubt.spread_100 | 0.2096 | 0.1712 |
| doubt.spread_200 | 0.2172 | 0.2256 |
| doubt.swings | 14 | 29 |
| doubt.no_claims_lead_changes | 5 | 17 |
| doubt.no_claims_maps_with_lead_change | 2 | 6 |
| end.early | 1 | 0 |
| end.of | 7 | 7 |
| end.no_fight_early | 0 | 0 |
| end.turns_mean | 205.0000 | 228.5714 |
| end.no_fight_turns_mean | 228.5714 | 228.5714 |
| end.capitals_fallen | 5 | 4 |
| end.no_fight_capitals_fallen | 0 | 0 |
| standing.top_200 | 0.2572 | 0.2810 |
| standing.aligned_200 | 0.4049 | 0.4925 |
| health.pregame_by_centres | 7 | 7 |
| health.panics | 0 | 0 |
| health.digest_mismatches | 0 | 0 |

### Map health and ends

| Map | Base pick | Piece pick | Base end / +turn | Piece end / +turn | Base / piece pre-game by centres | Base / piece digest mismatches |
| --- | --- | --- | --- | --- | --- | --- |
| small 2 | 281 | 281 | limit / +200 | limit / +200 | 1 / 1 | 0 / 0 |
| small 3 | 179 | 179 | limit / +200 | limit / +200 | 1 / 1 | 0 / 0 |
| small 6 | 250 | 250 | conquest / +35 | limit / +200 | 1 / 1 | 0 / 0 |
| small 9 | 249 | 249 | limit / +200 | limit / +200 | 1 / 1 | 0 / 0 |
| medium 8 | 280 | 280 | limit / +250 | limit / +250 | 1 / 1 | 0 / 0 |
| medium 9 | 294 | 294 | limit / +250 | limit / +250 | 1 / 1 | 0 / 0 |
| large 8 | 309 | 309 | limit / +300 | limit / +300 | 1 / 1 | 0 / 0 |

All fourteen pre-games finish by centres. Neither sweep reports a panic or a digest mismatch. Sweep wall time is 338 seconds on the base and 354 seconds on the piece, with both runs sharing the runner.

AI-led is ahead of idle in 16/21 games (base 13/21). Mean piece Reach minus AI-led is 5.85 percentage points. The base sweep does not run Reach.


## Small 2 in the text view

The same orders in `sansfiat play --game FILE --size small --seed 2 --civ 1`
confirm the intermediate unaligned state and the next turn’s join.

~~~text
unaligned clan 343 at 446 (1, 5): freed by you on turn 292: an army of yours ending a turn on its home makes it yours
292   Clan 343 is freed from Blue by Red's army: one more turn makes it Red's
293   Clan 343 joins Red: won by Red's army standing on its home
~~~

## Watched games

200 turns after the pick. The event slice starts after founding, including the first main turn (events are stamped before the turn counter advances). The base counts in base.md use an approximate pick cut.

| Map | Pick | Piece R/B/G % | Base R/B/G % | Match |
| --- | --- | --- | --- | --- |
| small 2 | 281 | [21.5, 21.2, 8.4] | [21.5, 21.2, 8.4] | True |
| small 3 | 179 | [13.7, 6.4, 5.4] | [13.7, 6.4, 5.4] | True |
| small 6 | 250 | [11.5, 9.6, 10.0] | [11.5, 9.6, 10.0] | True |
| small 9 | 249 | [9.9, 6.3, 13.6] | [9.9, 6.3, 13.6] | True |
| medium 8 | 280 | [5.9, 3.8, 4.2] | [5.9, 3.8, 4.2] | True |
| medium 9 | 294 | [7.6, 5.1, 5.1] | [7.6, 5.1, 5.1] | True |
| large 8 | 309 | [2.6, 4.3, 2.6] | [2.6, 4.3, 2.6] | True |

| Map | Army joins | Army frees | Gift joins | Trade joins | ClaimTaken | Capitals fell | All alignment event causes | Base land joins / leaves / gift / trade / claim taken / capitals fell |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small 2 | 83 | 38 | 1 | 0 | 31 | 1 | clanFreed/None: 38, clanJoined/army: 83, clanJoined/gift: 1 | 30 / 8 / 1 / 1 / 14 / 1 |
| small 3 | 60 | 22 | 0 | 0 | 33 | 1 | clanFreed/None: 22, clanJoined/army: 60 | 54 / 3 / 0 / 0 / 5 / 1 |
| small 6 | 119 | 70 | 1 | 3 | 101 | 0 | clanFreed/None: 70, clanJoined/army: 119, clanJoined/gift: 1, clanJoined/trade: 3, clanLeft/gift: 1 | 28 / 4 / 0 / 6 / 3 / 2 |
| small 9 | 89 | 38 | 6 | 6 | 43 | 1 | clanFreed/None: 38, clanJoined/army: 89, clanJoined/gift: 6, clanJoined/trade: 6, clanLeft/gift: 1, clanLeft/trade: 1 | 45 / 1 / 5 / 0 / 5 / 0 |
| medium 8 | 25 | 0 | 0 | 0 | 0 | 0 | clanJoined/army: 25 | 19 / 0 / 0 / 0 / 0 / 0 |
| medium 9 | 44 | 2 | 2 | 1 | 2 | 0 | clanFreed/None: 2, clanJoined/army: 44, clanJoined/gift: 2, clanJoined/trade: 1 | 35 / 0 / 1 / 0 / 0 / 0 |
| large 8 | 104 | 20 | 2 | 3 | 32 | 1 | clanFreed/None: 20, clanJoined/army: 104, clanJoined/gift: 2, clanJoined/trade: 3, clanLeft/gift: 3, clanLeft/trade: 1 | 41 / 2 / 0 / 2 / 6 / 1 |

| Map | Civ | Won | Freed | Lost by freeing | Recovered by army | Answered ≤5 |
| --- | --- | --- | --- | --- | --- | --- |
| small 2 | Red 453 | 20 | 8 | 6 | 0 | 0 |
| small 2 | Blue 454 | 16 | 5 | 21 | 7 | 8 |
| small 2 | Gold 455 | 47 | 25 | 11 | 2 | 2 |
| small 3 | Red 174 | 24 | 2 | 12 | 10 | 10 |
| small 3 | Blue 175 | 23 | 9 | 5 | 1 | 2 |
| small 3 | Gold 176 | 13 | 11 | 5 | 2 | 3 |
| small 6 | Red 410 | 56 | 32 | 38 | 14 | 19 |
| small 6 | Blue 411 | 46 | 30 | 26 | 15 | 21 |
| small 6 | Gold 412 | 17 | 8 | 6 | 2 | 2 |
| small 9 | Red 347 | 45 | 27 | 11 | 5 | 6 |
| small 9 | Blue 348 | 15 | 0 | 0 | 0 | 0 |
| small 9 | Gold 349 | 29 | 11 | 27 | 15 | 16 |
| medium 8 | Red 744 | 17 | 0 | 0 | 0 | 0 |
| medium 8 | Blue 745 | 7 | 0 | 0 | 0 | 0 |
| medium 8 | Gold 746 | 1 | 0 | 0 | 0 | 0 |
| medium 9 | Red 590 | 13 | 0 | 0 | 0 | 0 |
| medium 9 | Blue 591 | 11 | 1 | 1 | 0 | 1 |
| medium 9 | Gold 592 | 20 | 1 | 1 | 0 | 0 |
| large 8 | Red 1599 | 30 | 0 | 0 | 0 | 0 |
| large 8 | Blue 1600 | 67 | 17 | 3 | 3 | 2 |
| large 8 | Gold 1601 | 7 | 3 | 17 | 7 | 9 |

### D3 · ClaimTaken at a clan home

148 alignment differences in 156 readings. The before state is immediately before the claim step. The after state is the next turn. The tile is the event’s explicit target. Secondary tiles cut off from the claim are only represented by a count.

| Map | Event turn | Tile | Owner | Taker | Clan | Before | Turn after | Alignment events in the same turn |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small 2 | 283 | 346 | 454 | 455 | 461 | unaligned | 455 | clanFarming/None, clanJoined/army |
| small 2 | 284 | 475 | 454 | 455 | 330 | 454 | unaligned | clanFreed/None |
| small 2 | 319 | 123 | 453 | 455 | 529 | 453 | unaligned | clanFreed/None |
| small 2 | 360 | 102 | 453 | 455 | 89 | unaligned | 455 | clanJoined/army |
| small 2 | 381 | 346 | 454 | 455 | 636 | 454 | unaligned | clanFreed/None |
| small 2 | 384 | 476 | 454 | 455 | 474 | 454 | unaligned | clanFreed/None |
| small 2 | 388 | 286 | 453 | 455 | 625 | unaligned | 455 | clanJoined/army |
| small 2 | 390 | 447 | 454 | 455 | 639 | 454 | unaligned | clanFreed/None |
| small 2 | 392 | 475 | 454 | 455 | 603 | 454 | unaligned | clanFreed/None |
| small 2 | 392 | 475 | 454 | 455 | 667 | 454 | unaligned | clanFreed/None |
| small 2 | 393 | 443 | 454 | 455 | 493 | 454 | unaligned | clanFreed/None |
| small 2 | 395 | 503 | 454 | 455 | 423 | 454 | unaligned | clanFreed/None |
| small 2 | 395 | 503 | 454 | 455 | 661 | 454 | unaligned | clanFreed/None |
| small 2 | 406 | 38 | 453 | 455 | 39 | unaligned | 455 | clanJoined/army |
| small 2 | 408 | 286 | 453 | 455 | 625 | unaligned | 455 | clanJoined/army |
| small 2 | 409 | 411 | 455 | 454 | 677 | unaligned | 454 | clanJoined/army |
| small 2 | 410 | 56 | 453 | 455 | 13 | 453 | unaligned | clanFreed/None |
| small 2 | 414 | 102 | 453 | 455 | 89 | 455 | 455 | — |
| small 2 | 415 | 38 | 453 | 455 | 720 | 453 | unaligned | clanFreed/None |
| small 2 | 427 | 38 | 453 | 455 | 56 | 453 | unaligned | clanFreed/None |
| small 3 | 192 | 307 | 174 | 175 | 166 | 175 | 175 | — |
| small 3 | 192 | 128 | 174 | 176 | 54 | 174 | unaligned | clanFreed/None |
| small 3 | 198 | 278 | 174 | 175 | 19 | 174 | unaligned | clanDivided/None, clanFreed/None, clanSettled/None |
| small 3 | 198 | 173 | 174 | 176 | 3 | 174 | unaligned | clanFreed/None |
| small 3 | 200 | 103 | 174 | 176 | 44 | 174 | unaligned | clanFreed/None |
| small 3 | 201 | 249 | 175 | 174 | 42 | 174 | 174 | — |
| small 3 | 202 | 172 | 174 | 176 | 55 | 174 | unaligned | clanFreed/None |
| small 3 | 204 | 103 | 174 | 176 | 44 | 174 | unaligned | clanFreed/None |
| small 3 | 206 | 222 | 175 | 176 | 184 | 174 | unaligned | clanFreed/None |
| small 3 | 207 | 307 | 175 | 176 | 166 | 175 | unaligned | clanFreed/None |
| small 3 | 207 | 307 | 175 | 176 | 19 | 175 | unaligned | clanFreed/None |
| small 3 | 207 | 307 | 175 | 176 | 208 | 175 | unaligned | clanFreed/None |
| small 3 | 221 | 307 | 175 | 174 | 166 | unaligned | 174 | clanJoined/army |
| small 3 | 221 | 307 | 175 | 174 | 19 | unaligned | 174 | clanJoined/army |
| small 3 | 221 | 307 | 175 | 174 | 208 | unaligned | 174 | clanJoined/army |
| small 3 | 226 | 128 | 174 | 176 | 54 | 174 | unaligned | clanFreed/None |
| small 3 | 228 | 307 | 175 | 174 | 166 | unaligned | 174 | clanFarming/None, clanJoined/army |
| small 3 | 228 | 307 | 175 | 174 | 19 | unaligned | 174 | clanJoined/army |
| small 3 | 228 | 307 | 175 | 174 | 208 | unaligned | 174 | clanJoined/army |
| small 3 | 231 | 178 | 176 | 174 | 68 | 176 | unaligned | clanFreed/None |
| small 3 | 232 | 178 | 174 | 176 | 68 | unaligned | 176 | clanJoined/army |
| small 3 | 238 | 307 | 175 | 176 | 19 | unaligned | 176 | clanJoined/army |
| small 3 | 238 | 307 | 175 | 176 | 208 | unaligned | 176 | clanJoined/army |
| small 6 | 267 | 505 | 410 | 411 | 222 | 410 | unaligned | clanFreed/None |
| small 6 | 272 | 505 | 410 | 411 | 222 | 410 | unaligned | clanFreed/None |
| small 6 | 282 | 564 | 411 | 410 | 506 | 410 | 410 | — |
| small 6 | 288 | 669 | 411 | 410 | 517 | unaligned | 410 | clanJoined/army |
| small 6 | 293 | 593 | 411 | 410 | 487 | unaligned | 410 | clanJoined/army |
| small 6 | 324 | 564 | 410 | 411 | 574 | 410 | unaligned | clanFreed/None |
| small 6 | 327 | 285 | 412 | 410 | 518 | unaligned | 410 | clanJoined/army |
| small 6 | 328 | 669 | 411 | 410 | 591 | 411 | unaligned | clanFreed/None |
| small 6 | 328 | 567 | 411 | 410 | 286 | 411 | unaligned | clanFreed/None |
| small 6 | 329 | 623 | 411 | 410 | 477 | 411 | unaligned | clanFreed/None |
| small 6 | 337 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 339 | 567 | 411 | 410 | 286 | 411 | unaligned | clanFreed/None |
| small 6 | 347 | 229 | 412 | 410 | 648 | 412 | unaligned | clanFreed/None |
| small 6 | 350 | 204 | 412 | 410 | 676 | 412 | unaligned | clanFreed/None |
| small 6 | 351 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 353 | 594 | 411 | 410 | 609 | 411 | unaligned | clanFreed/None |
| small 6 | 356 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 357 | 594 | 411 | 410 | 609 | 411 | unaligned | clanFreed/None |
| small 6 | 358 | 564 | 410 | 411 | 574 | 410 | unaligned | clanFreed/None |
| small 6 | 366 | 594 | 411 | 410 | 609 | 411 | unaligned | clanFreed/None |
| small 6 | 368 | 474 | 410 | 411 | 612 | 410 | unaligned | clanFreed/None |
| small 6 | 372 | 474 | 410 | 411 | 612 | 410 | unaligned | clanFreed/None |
| small 6 | 377 | 257 | 412 | 410 | 712 | 410 | 410 | — |
| small 6 | 378 | 230 | 412 | 410 | 676 | 412 | unaligned | clanFreed/None |
| small 6 | 380 | 230 | 410 | 412 | 676 | 410 | unaligned | clanDivided/None, clanFreed/None |
| small 6 | 381 | 474 | 410 | 411 | 612 | 410 | unaligned | clanFreed/None |
| small 6 | 381 | 259 | 410 | 412 | 429 | 410 | unaligned | clanFreed/None |
| small 6 | 382 | 410 | 410 | 411 | 657 | 410 | unaligned | clanFreed/None |
| small 6 | 384 | 474 | 410 | 411 | 612 | 410 | unaligned | clanFreed/None |
| small 6 | 387 | 259 | 412 | 410 | 733 | 410 | 410 | — |
| small 6 | 388 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 389 | 594 | 411 | 410 | 609 | 411 | unaligned | clanFreed/None |
| small 6 | 392 | 527 | 410 | 411 | 110 | 410 | unaligned | clanFreed/None |
| small 6 | 393 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 395 | 594 | 411 | 410 | 609 | 411 | unaligned | clanFreed/None |
| small 6 | 396 | 527 | 411 | 410 | 110 | unaligned | 410 | clanJoined/army |
| small 6 | 396 | 202 | 410 | 412 | 676 | 410 | unaligned | clanFreed/None |
| small 6 | 397 | 609 | 411 | 410 | 153 | unaligned | 410 | clanJoined/army |
| small 6 | 399 | 202 | 410 | 412 | 676 | unaligned | 412 | clanJoined/army |
| small 6 | 402 | 346 | 410 | 411 | 508 | 410 | unaligned | clanFreed/None |
| small 6 | 402 | 346 | 410 | 411 | 527 | 410 | unaligned | clanFreed/None |
| small 6 | 404 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 411 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 412 | 260 | 410 | 412 | 542 | 410 | unaligned | clanDivided/None, clanFreed/None |
| small 6 | 413 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 416 | 260 | 412 | 410 | 542 | unaligned | 410 | clanDivided/None, clanJoined/army |
| small 6 | 417 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 418 | 564 | 410 | 411 | 574 | unaligned | 411 | clanJoined/army |
| small 6 | 419 | 564 | 411 | 410 | 574 | 411 | unaligned | clanFreed/None |
| small 6 | 422 | 564 | 410 | 411 | 574 | 410 | unaligned | clanFreed/None |
| small 6 | 422 | 594 | 411 | 410 | 609 | 411 | unaligned | clanFreed/None |
| small 6 | 427 | 527 | 410 | 411 | 110 | 410 | unaligned | clanFreed/None |
| small 6 | 428 | 208 | 412 | 410 | 759 | 412 | unaligned | clanFreed/None |
| small 6 | 431 | 474 | 410 | 411 | 612 | 410 | unaligned | clanFreed/None |
| small 6 | 432 | 346 | 410 | 411 | 527 | 410 | unaligned | clanFreed/None |
| small 6 | 434 | 474 | 411 | 410 | 612 | 411 | unaligned | clanFreed/None |
| small 6 | 435 | 527 | 411 | 410 | 110 | unaligned | 410 | clanJoined/army |
| small 6 | 442 | 178 | 412 | 410 | 750 | 412 | unaligned | clanFreed/None |
| small 9 | 260 | 384 | 349 | 347 | 414 | 349 | unaligned | clanFreed/None |
| small 9 | 311 | 291 | 349 | 347 | 81 | 349 | unaligned | clanFreed/None |
| small 9 | 312 | 291 | 347 | 349 | 81 | unaligned | 349 | clanJoined/army |
| small 9 | 319 | 353 | 347 | 349 | 86 | unaligned | 349 | clanJoined/army |
| small 9 | 323 | 230 | 349 | 347 | 304 | unaligned | 347 | clanJoined/army |
| small 9 | 323 | 230 | 349 | 347 | 32 | unaligned | 347 | clanJoined/army |
| small 9 | 323 | 230 | 349 | 347 | 478 | unaligned | 347 | clanJoined/army |
| small 9 | 323 | 230 | 349 | 347 | 513 | unaligned | 347 | clanJoined/army |
| small 9 | 338 | 258 | 349 | 347 | 260 | 349 | unaligned | clanFreed/None |
| small 9 | 338 | 258 | 349 | 347 | 267 | 349 | unaligned | clanFreed/None |
| small 9 | 338 | 258 | 349 | 347 | 378 | unaligned | 347 | clanJoined/army |
| small 9 | 338 | 258 | 349 | 347 | 41 | 349 | unaligned | clanFreed/None |
| small 9 | 338 | 258 | 349 | 347 | 437 | 349 | unaligned | clanFreed/None |
| small 9 | 338 | 258 | 349 | 347 | 478 | 347 | 347 | — |
| small 9 | 338 | 258 | 349 | 347 | 530 | unaligned | 347 | clanJoined/army |
| small 9 | 375 | 567 | 347 | 349 | 23 | 347 | unaligned | clanFreed/None |
| small 9 | 397 | 323 | 347 | 349 | 86 | unaligned | 349 | clanJoined/army |
| small 9 | 399 | 321 | 349 | 347 | 81 | 349 | unaligned | clanFreed/None |
| small 9 | 401 | 321 | 349 | 347 | 81 | 349 | unaligned | clanFreed/None |
| small 9 | 403 | 236 | 349 | 347 | 80 | 349 | unaligned | clanFreed/None |
| small 9 | 405 | 290 | 349 | 347 | 610 | 349 | unaligned | clanFreed/None |
| small 9 | 407 | 290 | 349 | 347 | 610 | 349 | unaligned | clanFreed/None |
| small 9 | 407 | 321 | 349 | 347 | 81 | 349 | unaligned | clanFreed/None |
| small 9 | 409 | 321 | 347 | 349 | 81 | 347 | unaligned | clanStarving/None, clanFreed/None |
| small 9 | 409 | 290 | 349 | 347 | 610 | 349 | unaligned | clanFreed/None |
| small 9 | 411 | 290 | 349 | 347 | 610 | 349 | unaligned | clanFreed/None |
| small 9 | 413 | 290 | 347 | 349 | 610 | 347 | unaligned | clanFreed/None |
| small 9 | 415 | 290 | 349 | 347 | 610 | unaligned | 347 | clanJoined/army |
| medium 9 | 344 | 268 | 591 | 592 | 260 | unaligned | 592 | clanJoined/army |
| medium 9 | 440 | 205 | 591 | 592 | 263 | 591 | unaligned | clanFreed/None |
| large 8 | 314 | 2629 | 1601 | 1600 | 264 | 1601 | unaligned | clanFreed/None |
| large 8 | 315 | 2680 | 1601 | 1600 | 853 | 1601 | unaligned | clanFreed/None |
| large 8 | 316 | 2731 | 1601 | 1600 | 814 | 1601 | unaligned | clanFreed/None |
| large 8 | 321 | 2731 | 1601 | 1600 | 814 | 1601 | unaligned | clanFreed/None |
| large 8 | 324 | 2731 | 1601 | 1600 | 814 | 1601 | unaligned | clanFreed/None |
| large 8 | 328 | 2871 | 1601 | 1600 | 1095 | unaligned | 1600 | clanJoined/army |
| large 8 | 328 | 2871 | 1601 | 1600 | 1250 | unaligned | 1600 | clanJoined/army |
| large 8 | 328 | 2871 | 1601 | 1600 | 597 | unaligned | 1600 | clanJoined/army |
| large 8 | 330 | 2872 | 1601 | 1600 | 1332 | unaligned | 1600 | clanJoined/army |
| large 8 | 331 | 2731 | 1601 | 1600 | 814 | 1601 | unaligned | clanFreed/None |
| large 8 | 336 | 2577 | 1601 | 1600 | 1769 | 1601 | unaligned | clanFreed/None |
| large 8 | 339 | 2778 | 1601 | 1600 | 1744 | 1601 | unaligned | clanFreed/None |
| large 8 | 341 | 2730 | 1601 | 1600 | 1105 | 1601 | unaligned | clanFreed/None |
| large 8 | 342 | 2779 | 1601 | 1600 | 1888 | 1601 | unaligned | clanFreed/None |
| large 8 | 344 | 2730 | 1601 | 1600 | 1105 | 1601 | unaligned | clanFreed/None |
| large 8 | 346 | 2630 | 1601 | 1600 | 783 | 1601 | unaligned | clanFreed/None |
| large 8 | 347 | 2681 | 1601 | 1600 | 1937 | 1600 | 1600 | clanStarving/None |
| large 8 | 348 | 2630 | 1601 | 1600 | 783 | 1601 | unaligned | clanFreed/None |
| large 8 | 351 | 2630 | 1600 | 1601 | 783 | 1600 | unaligned | clanFreed/None |
| large 8 | 352 | 2731 | 1600 | 1601 | 1105 | 1600 | unaligned | clanFreed/None |
| large 8 | 352 | 2630 | 1601 | 1600 | 783 | unaligned | 1600 | clanJoined/army |
| large 8 | 353 | 2731 | 1601 | 1600 | 1105 | unaligned | 1600 | clanJoined/army |
| large 8 | 354 | 2578 | 1601 | 1600 | 1232 | 1601 | unaligned | clanFreed/None |
| large 8 | 354 | 2578 | 1601 | 1600 | 1846 | 1601 | unaligned | clanFreed/None |
| large 8 | 354 | 2525 | 1601 | 1600 | 350 | 1601 | unaligned | clanFreed/None |

### D6 · Every freeing

101 of 190 freeings with a former owner’s army within five turns’ walk are answered. Walk uses the engine’s land path, stride and banked labour at the end of the freeing turn. Standing means the former owner has a camp on the home in the sampled end state. A reply is standing there or an army rejoin within five turns. Dashes indicate no observation through +200.

| Map | Event turn | Clan | Former | Freer | Next civ | By | Wait | Min walk | Stood after | Answered |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small 2 | 284 | 330 | 454 | 455 | 455 | army | 1 | 1 | 4 | yes |
| small 2 | 289 | 330 | 455 | 454 | 454 | army | 1 | 2 | — | no |
| small 2 | 289 | 495 | 454 | 455 | 455 | army | 1 | 2 | — | no |
| small 2 | 295 | 502 | 454 | 455 | 455 | army | 1 | 4 | — | no |
| small 2 | 300 | 477 | 453 | 455 | 455 | army | 1 | 5 | — | no |
| small 2 | 319 | 529 | 453 | 455 | 455 | army | 1 | 1 | — | no |
| small 2 | 337 | 590 | 454 | 455 | 455 | army | 5 | 3 | — | no |
| small 2 | 349 | 612 | 454 | 455 | 455 | army | 1 | 3 | — | no |
| small 2 | 353 | 625 | 454 | 453 | 455 | army | 35 | 2 | — | no |
| small 2 | 354 | 611 | 455 | 453 | — | — | — | 4 | — | no |
| small 2 | 363 | 645 | 453 | 455 | — | — | — | 3 | — | no |
| small 2 | 381 | 636 | 454 | 455 | 454 | army | 1 | 1 | 1 | yes |
| small 2 | 384 | 474 | 454 | 455 | 454 | army | 1 | 1 | 1 | yes |
| small 2 | 390 | 639 | 454 | 455 | 455 | army | 1 | 2 | — | no |
| small 2 | 390 | 668 | 454 | 453 | 453 | army | 1 | 3 | — | no |
| small 2 | 392 | 603 | 454 | 455 | 454 | army | 1 | 1 | 1 | yes |
| small 2 | 392 | 667 | 454 | 455 | 454 | army | 1 | 1 | 1 | yes |
| small 2 | 393 | 493 | 454 | 455 | 455 | army | 1 | 1 | — | no |
| small 2 | 393 | 672 | 454 | 455 | — | — | — | 3 | — | no |
| small 2 | 395 | 423 | 454 | 455 | 454 | army | 1 | 1 | 1 | yes |
| small 2 | 395 | 661 | 454 | 455 | 454 | army | 1 | 1 | 1 | yes |
| small 2 | 404 | 693 | 455 | 454 | 454 | army | 1 | 3 | — | no |
| small 2 | 405 | 613 | 454 | 455 | 455 | army | 1 | 4 | — | no |
| small 2 | 407 | 625 | 455 | 453 | 455 | army | 1 | 1 | 1 | yes |
| small 2 | 407 | 677 | 454 | 455 | 454 | army | 2 | 1 | 2 | yes |
| small 2 | 408 | 39 | 455 | 453 | — | — | — | 1 | — | no |
| small 2 | 410 | 13 | 453 | 455 | 455 | army | 1 | 2 | — | no |
| small 2 | 410 | 712 | 455 | 454 | 454 | army | 1 | 1 | — | no |
| small 2 | 411 | 625 | 455 | 453 | — | — | — | 1 | — | no |
| small 2 | 412 | 717 | 454 | 455 | 455 | army | 1 | 3 | — | no |
| small 2 | 414 | 493 | 455 | 454 | 455 | army | 4 | 3 | 4 | yes |
| small 2 | 414 | 710 | 454 | 455 | 455 | army | 1 | 4 | — | no |
| small 2 | 415 | 720 | 453 | 455 | 455 | army | 1 | 1 | — | no |
| small 2 | 415 | 722 | 455 | 454 | 454 | army | 1 | 3 | — | no |
| small 2 | 417 | 693 | 454 | 455 | 455 | army | 1 | 1 | — | no |
| small 2 | 422 | 13 | 455 | 453 | 453 | army | 1 | 3 | — | no |
| small 2 | 427 | 56 | 453 | 455 | 455 | army | 1 | 2 | — | no |
| small 2 | 465 | 89 | 455 | 453 | 453 | army | 1 | 5 | — | no |
| small 3 | 192 | 54 | 174 | 176 | 174 | army | 1 | 1 | 1 | yes |
| small 3 | 196 | 19 | 175 | 174 | 174 | army | 1 | 2 | 2 | yes |
| small 3 | 198 | 3 | 174 | 176 | 174 | army | 1 | 1 | 1 | yes |
| small 3 | 198 | 19 | 174 | 175 | 175 | army | 6 | 2 | — | no |
| small 3 | 200 | 44 | 174 | 176 | 174 | army | 1 | 1 | 1 | yes |
| small 3 | 202 | 55 | 174 | 176 | 174 | army | 1 | 1 | 1 | yes |
| small 3 | 204 | 44 | 174 | 176 | 174 | army | 1 | 1 | 1 | yes |
| small 3 | 206 | 184 | 174 | 176 | 174 | army | 1 | 1 | 1 | yes |
| small 3 | 207 | 19 | 175 | 176 | 174 | army | 14 | 3 | — | no |
| small 3 | 207 | 166 | 175 | 176 | 174 | army | 14 | 3 | — | no |
| small 3 | 207 | 208 | 175 | 176 | 174 | army | 14 | 3 | — | no |
| small 3 | 210 | 211 | 174 | 175 | 175 | army | 7 | 2 | — | no |
| small 3 | 223 | 19 | 174 | 175 | 174 | army | 5 | 2 | 5 | yes |
| small 3 | 223 | 166 | 174 | 175 | 174 | army | 5 | 2 | 5 | yes |
| small 3 | 223 | 208 | 174 | 175 | 174 | army | 5 | 2 | 5 | yes |
| small 3 | 226 | 54 | 174 | 176 | 174 | army | 1 | 1 | 1 | yes |
| small 3 | 231 | 68 | 176 | 174 | 176 | army | 1 | 1 | 1 | yes |
| small 3 | 240 | 19 | 176 | 175 | 176 | army | 2 | 1 | 2 | yes |
| small 3 | 240 | 208 | 176 | 175 | — | — | — | 1 | 2 | yes |
| small 3 | 241 | 2 | 175 | 176 | 175 | army | 2 | 1 | 2 | yes |
| small 3 | 257 | 19 | 176 | 175 | 175 | army | 1 | 3 | — | no |
| small 3 | 257 | 234 | 176 | 175 | 175 | army | 1 | 3 | — | no |
| small 6 | 266 | 462 | 410 | 411 | 411 | army | 1 | 2 | — | no |
| small 6 | 267 | 222 | 410 | 411 | 410 | army | 1 | 1 | 1 | yes |
| small 6 | 272 | 222 | 410 | 411 | 410 | army | 1 | 1 | 1 | yes |
| small 6 | 278 | 485 | 412 | 410 | 410 | army | 1 | 4 | — | no |
| small 6 | 280 | 478 | 410 | 411 | 411 | army | 1 | 1 | — | no |
| small 6 | 285 | 517 | 410 | 411 | 410 | army | 3 | 2 | — | yes |
| small 6 | 290 | 487 | 410 | 411 | 410 | army | 3 | 1 | — | yes |
| small 6 | 291 | 517 | 410 | 411 | 411 | army | 2 | 1 | — | no |
| small 6 | 294 | 545 | 410 | 411 | 411 | army | 1 | 1 | — | no |
| small 6 | 302 | 567 | 410 | 411 | 411 | army | 1 | 2 | — | no |
| small 6 | 318 | 598 | 410 | 411 | 411 | army | 1 | 3 | — | no |
| small 6 | 322 | 574 | 411 | 410 | 410 | army | 1 | 2 | 2 | yes |
| small 6 | 324 | 518 | 410 | 412 | 410 | army | 3 | 1 | 3 | yes |
| small 6 | 324 | 574 | 410 | 411 | 410 | army | 3 | 1 | 3 | yes |
| small 6 | 328 | 286 | 411 | 410 | 410 | army | 1 | 2 | 2 | yes |
| small 6 | 328 | 591 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 329 | 477 | 411 | 410 | 411 | army | 8 | 2 | — | no |
| small 6 | 330 | 286 | 410 | 411 | 411 | army | 1 | 1 | — | no |
| small 6 | 330 | 574 | 410 | 411 | 411 | army | 1 | 1 | — | no |
| small 6 | 337 | 574 | 411 | 410 | 410 | army | 1 | 2 | 2 | yes |
| small 6 | 339 | 286 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 339 | 574 | 410 | 411 | 411 | army | 3 | 1 | — | no |
| small 6 | 347 | 648 | 412 | 410 | 410 | army | 1 | 2 | — | no |
| small 6 | 350 | 676 | 412 | 410 | 410 | army | 1 | 1 | — | no |
| small 6 | 351 | 574 | 411 | 410 | 410 | army | 1 | 1 | 2 | yes |
| small 6 | 353 | 574 | 410 | 411 | 411 | army | 1 | 1 | 3 | yes |
| small 6 | 353 | 609 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 356 | 574 | 411 | 410 | 410 | army | 1 | 2 | 2 | yes |
| small 6 | 357 | 609 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 358 | 574 | 410 | 411 | 411 | army | 3 | 1 | — | no |
| small 6 | 366 | 609 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 366 | 676 | 410 | 412 | 412 | army | 6 | 2 | — | no |
| small 6 | 368 | 612 | 410 | 411 | 410 | army | 1 | 1 | 1 | yes |
| small 6 | 372 | 612 | 410 | 411 | 410 | army | 1 | 1 | 1 | yes |
| small 6 | 373 | 574 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 378 | 676 | 412 | 410 | 410 | army | 1 | 2 | 2 | yes |
| small 6 | 380 | 676 | 410 | 412 | 410 | army | 2 | 1 | 1 | yes |
| small 6 | 381 | 429 | 410 | 412 | — | — | — | 1 | — | no |
| small 6 | 381 | 612 | 410 | 411 | 410 | army | 1 | 1 | 1 | yes |
| small 6 | 382 | 657 | 410 | 411 | 411 | army | 1 | 1 | 2 | yes |
| small 6 | 384 | 612 | 410 | 411 | 410 | army | 1 | 1 | 1 | yes |
| small 6 | 384 | 657 | 411 | 410 | 410 | army | 3 | 1 | — | no |
| small 6 | 385 | 724 | 410 | 412 | 412 | army | 1 | 3 | — | no |
| small 6 | 386 | 729 | 410 | 411 | 411 | army | 1 | 4 | — | no |
| small 6 | 388 | 574 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 389 | 609 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 392 | 110 | 410 | 411 | 410 | army | 4 | 2 | 4 | yes |
| small 6 | 393 | 574 | 411 | 410 | 410 | army | 1 | 2 | 2 | yes |
| small 6 | 395 | 574 | 410 | 411 | 411 | army | 1 | 1 | — | no |
| small 6 | 395 | 609 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 396 | 676 | 410 | 412 | 412 | army | 3 | 1 | — | no |
| small 6 | 402 | 508 | 410 | 411 | 411 | army | 2 | 1 | 1 | yes |
| small 6 | 402 | 527 | 410 | 411 | 411 | army | 2 | 1 | 1 | yes |
| small 6 | 404 | 574 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 408 | 527 | 411 | 410 | 410 | army | 1 | 1 | — | no |
| small 6 | 409 | 771 | 410 | 412 | — | — | — | 2 | — | no |
| small 6 | 411 | 574 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 412 | 542 | 410 | 412 | 410 | army | 4 | 2 | 4 | yes |
| small 6 | 413 | 574 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 417 | 574 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 419 | 574 | 411 | 410 | 410 | army | 2 | 1 | 3 | yes |
| small 6 | 422 | 574 | 410 | 411 | 411 | army | 2 | 1 | — | no |
| small 6 | 422 | 609 | 411 | 410 | 411 | army | 1 | 1 | 1 | yes |
| small 6 | 427 | 110 | 410 | 411 | 410 | army | 8 | 2 | — | no |
| small 6 | 428 | 759 | 412 | 410 | 412 | army | 8 | 1 | — | no |
| small 6 | 431 | 612 | 410 | 411 | 411 | army | 2 | 1 | 3 | yes |
| small 6 | 432 | 527 | 410 | 411 | 411 | army | 2 | 1 | 1 | yes |
| small 6 | 434 | 612 | 411 | 410 | 410 | army | 1 | 1 | — | no |
| small 6 | 435 | 527 | 411 | 410 | 410 | army | 2 | 1 | — | no |
| small 6 | 442 | 750 | 412 | 410 | 412 | army | 1 | 1 | 1 | yes |
| small 9 | 256 | 173 | 349 | 347 | 347 | army | 1 | 1 | — | no |
| small 9 | 260 | 414 | 349 | 347 | 347 | army | 1 | 2 | — | no |
| small 9 | 307 | 523 | 349 | 347 | 347 | army | 1 | 4 | — | no |
| small 9 | 311 | 81 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 317 | 86 | 349 | 347 | 349 | army | 2 | 1 | 2 | yes |
| small 9 | 320 | 86 | 349 | 347 | 347 | army | 1 | 1 | 2 | yes |
| small 9 | 322 | 86 | 347 | 349 | 347 | army | 1 | 1 | 1 | yes |
| small 9 | 336 | 564 | 349 | 347 | — | — | — | 2 | — | no |
| small 9 | 338 | 41 | 349 | 347 | 347 | army | 1 | 3 | — | no |
| small 9 | 338 | 260 | 349 | 347 | 347 | army | 1 | 3 | — | no |
| small 9 | 338 | 267 | 349 | 347 | 347 | army | 1 | 3 | — | no |
| small 9 | 338 | 437 | 349 | 347 | 347 | army | 1 | 3 | — | no |
| small 9 | 363 | 86 | 347 | 349 | 347 | army | 1 | 1 | 1 | yes |
| small 9 | 368 | 260 | 347 | 349 | — | — | — | 3 | — | no |
| small 9 | 368 | 267 | 347 | 349 | — | — | — | 3 | — | no |
| small 9 | 368 | 478 | 347 | 349 | — | — | — | 3 | — | no |
| small 9 | 368 | 530 | 347 | 349 | — | — | — | 3 | — | no |
| small 9 | 372 | 86 | 347 | 349 | 349 | army | 1 | 1 | 2 | yes |
| small 9 | 374 | 86 | 349 | 347 | 349 | army | 6 | 1 | — | no |
| small 9 | 375 | 23 | 347 | 349 | 349 | army | 1 | 3 | — | no |
| small 9 | 381 | 86 | 349 | 347 | 349 | army | 5 | 1 | 5 | yes |
| small 9 | 388 | 86 | 349 | 347 | 349 | army | 9 | 1 | — | no |
| small 9 | 389 | 81 | 349 | 347 | 349 | army | 2 | 1 | 1 | yes |
| small 9 | 392 | 81 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 394 | 81 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 397 | 81 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 399 | 81 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 401 | 81 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 403 | 80 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 405 | 610 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 407 | 81 | 349 | 347 | 347 | army | 1 | 1 | 2 | yes |
| small 9 | 407 | 610 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 409 | 81 | 347 | 349 | 347 | army | 1 | 1 | 1 | yes |
| small 9 | 409 | 610 | 349 | 347 | 349 | army | 1 | 1 | 1 | yes |
| small 9 | 411 | 610 | 349 | 347 | 347 | army | 1 | 1 | 2 | yes |
| small 9 | 413 | 610 | 347 | 349 | 347 | army | 2 | 1 | 2 | yes |
| small 9 | 420 | 610 | 347 | 349 | 347 | army | 1 | 1 | 1 | yes |
| small 9 | 428 | 134 | 349 | 347 | 347 | army | 8 | 1 | — | no |
| medium 9 | 440 | 263 | 591 | 592 | 592 | army | 1 | 3 | 4 | yes |
| medium 9 | 444 | 263 | 592 | 591 | 591 | army | 26 | 3 | — | no |
| large 8 | 313 | 1161 | 1600 | 1601 | 1600 | army | 7 | 1 | — | no |
| large 8 | 314 | 264 | 1601 | 1600 | 1601 | army | 1 | 1 | 1 | yes |
| large 8 | 315 | 853 | 1601 | 1600 | 1601 | army | 1 | 1 | 1 | yes |
| large 8 | 316 | 814 | 1601 | 1600 | 1601 | army | 1 | 1 | 1 | yes |
| large 8 | 321 | 814 | 1601 | 1600 | 1601 | army | 1 | 1 | 1 | yes |
| large 8 | 324 | 814 | 1601 | 1600 | 1601 | trade | 3 | 1 | — | no |
| large 8 | 330 | 1843 | 1601 | 1600 | 1601 | gift | 2 | 1 | — | no |
| large 8 | 331 | 814 | 1601 | 1600 | 1600 | army | 1 | 2 | — | no |
| large 8 | 336 | 1769 | 1601 | 1600 | 1601 | army | 5 | 1 | — | yes |
| large 8 | 339 | 1744 | 1601 | 1600 | 1600 | army | 1 | 2 | — | no |
| large 8 | 341 | 1105 | 1601 | 1600 | 1601 | army | 2 | 1 | 2 | yes |
| large 8 | 342 | 1888 | 1601 | 1600 | 1600 | army | 1 | 2 | — | no |
| large 8 | 344 | 1105 | 1601 | 1600 | 1600 | army | 1 | 1 | 2 | yes |
| large 8 | 346 | 783 | 1601 | 1600 | 1601 | army | 1 | 1 | 1 | yes |
| large 8 | 348 | 783 | 1601 | 1600 | 1600 | army | 2 | 1 | 3 | yes |
| large 8 | 351 | 783 | 1600 | 1601 | 1600 | army | 1 | 1 | 1 | yes |
| large 8 | 352 | 1105 | 1600 | 1601 | 1600 | army | 1 | 1 | 1 | yes |
| large 8 | 354 | 350 | 1601 | 1600 | 1600 | army | 2 | 1 | — | no |
| large 8 | 354 | 1232 | 1601 | 1600 | 1600 | army | 1 | 1 | — | no |
| large 8 | 354 | 1846 | 1601 | 1600 | 1600 | army | 1 | 1 | — | no |

### D6 · Latest army reasons at +20 intervals

| Map | After pick | Civ | Army | Note turn | Latest note |
| --- | --- | --- | --- | --- | --- |
| small 2 | 20 | 453 | 466 | 300 | holds its capital post at (-8, -6) while parties seek clans |
| small 2 | 20 | 454 | 467 | 300 | holds its capital post at (3, 2) while parties seek clans |
| small 2 | 20 | 455 | 468 | 300 | went hungry: its pack covered 8% of its need |
| small 2 | 20 | 454 | 508 | 300 | its line brings food from its capital, 19.3 days: the least labour of the stores that hold a turn of its food |
| small 2 | 20 | 453 | 512 | 300 | forages at (-4, -4) |
| small 2 | 20 | 453 | 515 | 300 | hungry: it marches home |
| small 2 | 20 | 453 | 519 | 300 | forages at (3, -14) |
| small 2 | 20 | 455 | 522 | 300 | its line brings food from its capital, 14.0 days: the least labour of the stores that hold a turn of its food |
| small 2 | 40 | 453 | 466 | 320 | hungry: it marches home |
| small 2 | 40 | 454 | 467 | 320 | arrived at (3, -1) |
| small 2 | 40 | 455 | 468 | 320 | holds its capital post at (-13, 12) while parties seek clans |
| small 2 | 40 | 455 | 522 | 320 | marches to free an exposed rival clan 548 at (-9, 4) |
| small 2 | 40 | 455 | 551 | 320 | forages at (-10, 0) |
| small 2 | 40 | 453 | 564 | 320 | marches to free an exposed rival clan 423 at (3, -1) |
| small 2 | 60 | 453 | 466 | 340 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food |
| small 2 | 60 | 454 | 467 | 340 | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| small 2 | 60 | 455 | 468 | 340 | hungry: it marches home |
| small 2 | 60 | 455 | 551 | 340 | marches to free an exposed rival clan 49 at (-11, -3) |
| small 2 | 60 | 455 | 580 | 340 | went hungry: its pack covered 19% of its need |
| small 2 | 60 | 455 | 582 | 340 | went hungry: its pack covered 67% of its need |
| small 2 | 60 | 453 | 585 | 340 | marches to free an exposed rival clan 282 at (0, 2) |
| small 2 | 60 | 453 | 596 | 340 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 80 | 453 | 466 | 360 | its line brings food from its capital, 25.3 days: the least labour of the stores that hold a turn of its food |
| small 2 | 80 | 454 | 467 | 360 | went hungry: its pack covered 92% of its need |
| small 2 | 80 | 455 | 468 | 360 | holds its capital post at (-13, 12) while parties seek clans |
| small 2 | 80 | 455 | 582 | 360 | marches to free an exposed rival clan 435 at (-6, -4) |
| small 2 | 80 | 455 | 607 | 360 | went hungry: its pack covered 37% of its need |
| small 2 | 80 | 453 | 623 | 360 | marches to free an exposed rival clan 282 at (0, 2) |
| small 2 | 80 | 453 | 635 | 360 | hungry: it marches home |
| small 2 | 80 | 453 | 637 | 360 | went hungry: its pack covered 84% of its need |
| small 2 | 100 | 453 | 466 | 380 | holds its capital post at (-8, -6) while parties seek clans |
| small 2 | 100 | 454 | 467 | 380 | arrived at (1, 4) |
| small 2 | 100 | 455 | 468 | 380 | holds its capital post at (-13, 12) while parties seek clans |
| small 2 | 100 | 453 | 656 | 380 | marches to free an exposed rival clan 423 at (3, -1) |
| small 2 | 100 | 453 | 657 | 380 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food |
| small 2 | 100 | 453 | 658 | 380 | hungry: it marches home |
| small 2 | 100 | 455 | 659 | 380 | marches to free an exposed rival clan 435 at (-6, -4) |
| small 2 | 100 | 455 | 662 | 380 | marches to win clan 205 at (0, 13) |
| small 2 | 120 | 453 | 466 | 400 | holds its capital post at (-8, -6) while parties seek clans |
| small 2 | 120 | 454 | 467 | 400 | intercepts a rival at clan 462 at (3, -3) |
| small 2 | 120 | 455 | 468 | 400 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 120 | 455 | 663 | 400 | its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-8, 12) 14.7 days, its settlement at (-2, 12) 30.7 days) |
| small 2 | 120 | 453 | 675 | 400 | marches to free an exposed rival clan 462 at (3, -3) |
| small 2 | 120 | 453 | 683 | 400 | hungry: it marches home |
| small 2 | 120 | 453 | 685 | 400 | went hungry: its pack covered 84% of its need |
| small 2 | 120 | 455 | 689 | 400 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 140 | 453 | 466 | 420 | went hungry: its pack covered 31% of its need |
| small 2 | 140 | 455 | 468 | 420 | holds its capital post at (-13, 12) while parties seek clans |
| small 2 | 140 | 455 | 689 | 420 | went hungry: its pack covered 68% of its need |
| small 2 | 140 | 455 | 708 | 420 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 14.7 days, its settlement at (-2, 12) 30.0 days) |
| small 2 | 140 | 453 | 719 | 420 | hungry: it marches home |
| small 2 | 140 | 453 | 728 | 420 | marches to free an exposed rival clan 13 at (-13, -1) |
| small 2 | 140 | 455 | 729 | 420 | marches to free an exposed rival clan 435 at (-6, -4) |
| small 2 | 160 | 453 | 466 | 440 | lost 1 warrior(s) to hunger; they rejoin clan 55 |
| small 2 | 160 | 455 | 468 | 440 | intercepts a rival at clan 89 at (-11, 2) |
| small 2 | 160 | 455 | 689 | 440 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 160 | 453 | 754 | 440 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 160 | 453 | 760 | 440 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 160 | 453 | 761 | 440 | marches to free an exposed rival clan 89 at (-11, 2) |
| small 2 | 180 | 453 | 466 | 460 | holds its capital post at (-8, -6) while parties seek clans |
| small 2 | 180 | 455 | 468 | 460 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 14.7 days, its settlement at (-2, 12) 32.0 days) |
| small 2 | 180 | 455 | 689 | 460 | forages at (4, 1) |
| small 2 | 180 | 453 | 774 | 460 | went hungry: its pack covered 19% of its need |
| small 2 | 180 | 453 | 780 | 460 | went hungry: its pack covered 84% of its need |
| small 2 | 180 | 453 | 783 | 460 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 200 | 453 | 466 | 480 | holds its capital post at (-8, -6) while parties seek clans |
| small 2 | 200 | 455 | 468 | 480 | its line is cut: it can't carry a turn's food for its warriors |
| small 2 | 200 | 453 | 780 | 480 | hungry: it marches home |
| small 2 | 200 | 453 | 786 | 480 | hungry: it marches home |
| small 2 | 200 | 453 | 789 | 480 | marches to free an exposed rival clan 693 at (2, 2) |
| medium 8 | 20 | 744 | 755 | 299 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 20 | 745 | 756 | 299 | hungry: it marches home |
| medium 8 | 20 | 744 | 796 | 299 | forages at (5, 15) |
| medium 8 | 20 | 744 | 800 | 299 | marches to win clan 495 at (4, 5) |
| medium 8 | 20 | 744 | 803 | 299 | went hungry: its pack covered 47% of its need |
| medium 8 | 40 | 744 | 755 | 319 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 40 | 744 | 829 | 319 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food |
| medium 8 | 40 | 744 | 849 | 319 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food |
| medium 8 | 40 | 744 | 850 | 319 | went hungry: its pack covered 2% of its need |
| medium 8 | 60 | 744 | 755 | 339 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 60 | 744 | 861 | 339 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food |
| medium 8 | 60 | 744 | 867 | 339 | hungry: it marches home |
| medium 8 | 60 | 744 | 870 | 339 | its line is cut: it can't carry a turn's food for its warriors |
| medium 8 | 80 | 744 | 755 | 359 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 80 | 744 | 885 | 359 | marches to win clan 852 at (3, 5) |
| medium 8 | 80 | 744 | 889 | 359 | marches to win clan 345 at (8, -1) |
| medium 8 | 80 | 744 | 890 | 359 | marches to win clan 332 at (6, 1) |
| medium 8 | 100 | 744 | 755 | 379 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 100 | 744 | 904 | 379 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food |
| medium 8 | 100 | 744 | 907 | 379 | marches to win clan 852 at (3, 5) |
| medium 8 | 100 | 744 | 908 | 379 | marches to win clan 345 at (8, -1) |
| medium 8 | 120 | 744 | 755 | 399 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 120 | 744 | 920 | 399 | its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food |
| medium 8 | 120 | 744 | 924 | 399 | its line is cut: it can't carry a turn's food for its warriors |
| medium 8 | 120 | 744 | 926 | 399 | marches to win clan 345 at (8, -1) |
| medium 8 | 140 | 744 | 755 | 419 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 140 | 744 | 939 | 419 | went hungry: its pack covered 84% of its need |
| medium 8 | 140 | 744 | 941 | 419 | its line is cut: it can't carry a turn's food for its warriors |
| medium 8 | 140 | 744 | 942 | 419 | marches to win clan 332 at (6, 1) |
| medium 8 | 160 | 744 | 755 | 439 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 160 | 744 | 952 | 439 | marches to win clan 852 at (3, 5) |
| medium 8 | 160 | 744 | 956 | 439 | went hungry: its pack covered 84% of its need |
| medium 8 | 160 | 744 | 957 | 439 | its line is cut: it can't carry a turn's food for its warriors |
| medium 8 | 180 | 744 | 755 | 459 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 180 | 744 | 961 | 459 | marches to win clan 852 at (3, 5) |
| medium 8 | 180 | 744 | 968 | 459 | its line brings food from its capital, 31.3 days: the least labour of the stores that hold a turn of its food |
| medium 8 | 180 | 744 | 970 | 459 | marches to win clan 110 at (-1, 16) |
| medium 8 | 200 | 744 | 755 | 479 | holds its capital post at (8, 8) while parties seek clans |
| medium 8 | 200 | 744 | 978 | 479 | hungry: it marches home |
| medium 8 | 200 | 744 | 986 | 479 | its line brings food from its capital, 31.3 days: the least labour of the stores that hold a turn of its food |
| medium 8 | 200 | 744 | 987 | 479 | went hungry: its pack covered 84% of its need |

## Verification

`node relay/specs/638/page-small2.mjs` and `python3 -I relay/specs/638/readings.py`
pass. The single `engine/check.sh` call reaches the ten-minute limit during the CLI
bench tests. Formatting and Clippy pass, as do the native tests completed before
the limit. The remaining native tests and doctests pass when run separately.
The Wasm build, all five native/Wasm digest comparisons, the Node data and map
checks, the atlas check and all 33 existing Chrome scripts pass in the resumed stages.
