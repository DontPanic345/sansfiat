# Reach and the recorded end

The easel is `099709c` (on build-2 `687a6de`). The reference is `origin/relay/639-base` at `0bebbeadec303a6a2be40564c8f88a3800a4e5d2`, game tree `b6418d47b8c964735bd56dc64bad8ac99168e018` (game from `fe5fe53`). The reference runs fresh in a detached worktree. Its only engine edits are the same Reach controller and guard number, the module declaration and four-way report adapter; its game systems and historical Standing calculation are the base's. The old Standing includes neutral people on claimed land and the easel counts aligned residents and units. Compare the scores with that change in mind.

The controller reads the capital guard as the text script does (one decimal), offers exactly one legal warrior Raise when below four, preferring a capital camp, and computes the connected claim offer before raising. The existing outlook `claim_to` uses the original 0–1 walk, shortest new path, largest clan, lowest tile, then unchanged clan ID iteration order. Both actions go through the led player's door, Raise before Claim. No movement or gift orders.

Each row is **Standing / place / turns past pick** at the individual controller's recorded end. AI is the shared watched game, idle leads the named civ without orders, piece leads it via `script::Auto`, Reach leads it via the historical policy. The existing JSON `auto` field is piece. AI's end is frozen via Standing history even when the +200 sample lies after conquest, or the limit lies after +200. End reasons are in JSON and text. Equal shares receive equal place through `rank_of`. All runs use default config for the retro map, draw perturbation zero, the same pick and end rules. With floor nulls all four use the same extra draws.

## D8 page and independent replay

Run `node relay/specs/639/play-reach.mjs` after `engine/build-web.sh`. From the pick on small 2, Lead Red (#453), select Red, Raise one warrior, select Red, press P, click tile 307, Escape, End turn. The page saves `field/reach-opening.json`; the native controller saves `field/reach-native-opening.json`. See `reach-page.txt` and `reach-trace.txt`.

| Checkpoint | Red Standing | Blue Standing | Gold Standing | #429 owner and people | capital #166 |
|---|---:|---:|---:|---|---|
| Pick 281 | 0.1291696092250113 | 0.12455627292682148 | 0.06868627668762864 | unaligned, 6.2217847052599 | no camp |
| Raise then connected Claim 281 | 0.1291696092250113 | 0.12455627292682148 | 0.06868627668762864 | unaligned, 6.2217847052599 | #459, 1 warrior |
| End 282 | 0.1336850524331412 | 0.1347365381173502 | 0.06461272398605225 | unaligned, 7.155052411048885 | #459, 1 warrior |

Native first orders: Raise n=1 camp (no into), Claim existing 42 tiles plus 307 (capital 166 included). The page omits the capital from the painted order because roots are added by the engine. Both produce the identical claim, units, owner and full-precision Standing at 282. Page digest `9225530cf68789b9` agrees with the native replay of the page save. The native policy log includes root 166 and has digest `034e7edabf760aa0`. The different log encodings account for the full digest difference; both paths use the same legal orders.

The support harness `reach-evidence.rs` is copied to `engine/cli/examples/reach_evidence.rs` and run from the root with `cargo run --manifest-path engine/Cargo.toml -p sansfiat --release --example reach_evidence`. It plays Red to the limit and replays `field/reach-red-end.json` independently through the logged actions. Native full digest and replay agree: `efee0752a3fae2cc`, absolute turn 481, +200, Blue wins. The replay sums all clan and unit people directly:

| Civ | People | People / 1074.8400284605689 | Place |
|---|---:|---:|---:|
| Red 453 | 169.9927541996022 | 0.15815632996388584 | 2 |
| Blue 454 | 195.93668016025015 | 0.18229380649405 | 1 |
| Gold 455 | 74.49651136659197 | 0.06930939432288265 | 3 |

Rank is one plus the number of strictly larger shares. The sweep comparison uses the Red row.

## Reference (0bebbea)

The reference took 180.9 seconds. Pre-games by centres 7/7, digest mismatches 0, panics 0. Seven maps, 21 civ rows. Raw JSON: `judge-base.json`.

| Map | Pick | Civ | AI | idle | piece | Reach |
|---|---:|---:|---|---|---|---|
| small 2 | 281 | 453 | 0.369649 / 1 / +200 | 0.287476 / 2 / +200 | 0.341801 / 1 / +200 | 0.909239 / 1 / +200 |
| small 2 | 281 | 454 | 0.000000 / 3 / +200 | 0.000000 / 3 / +6 | 0.000000 / 3 / +155 | 0.588013 / 1 / +200 |
| small 2 | 281 | 455 | 0.077900 / 2 / +200 | 0.000000 / 3 / +51 | 0.106440 / 3 / +200 | 0.216295 / 3 / +200 |
| small 3 | 179 | 174 | 0.545082 / 1 / +200 | 0.000000 / 3 / +3 | 0.000000 / 3 / +20 | 0.233655 / 2 / +200 |
| small 3 | 179 | 175 | 0.186317 / 2 / +200 | 0.055823 / 2 / +200 | 0.279357 / 2 / +200 | 0.541091 / 1 / +200 |
| small 3 | 179 | 176 | 0.000000 / 3 / +200 | 0.000000 / 3 / +3 | 0.000000 / 3 / +4 | 0.000000 / 3 / +13 |
| small 6 | 250 | 410 | 0.237361 / 1 / +35 | 0.000000 / 3 / +4 | 0.000000 / 3 / +10 | 0.575461 / 1 / +200 |
| small 6 | 250 | 411 | 0.000000 / 2 / +35 | 0.000000 / 3 / +4 | 0.000000 / 3 / +24 | 0.305898 / 2 / +200 |
| small 6 | 250 | 412 | 0.000000 / 2 / +35 | 0.088759 / 2 / +200 | 0.000000 / 2 / +76 | 0.378386 / 1 / +200 |
| small 9 | 249 | 347 | 0.197988 / 1 / +200 | 0.000000 / 3 / +5 | 0.000000 / 3 / +51 | 0.188590 / 1 / +200 |
| small 9 | 249 | 348 | 0.169569 / 2 / +200 | 0.103321 / 2 / +200 | 0.162885 / 3 / +200 | 0.353517 / 1 / +200 |
| small 9 | 249 | 349 | 0.169190 / 3 / +200 | 0.163907 / 2 / +200 | 0.349879 / 1 / +200 | 0.000000 / 3 / +67 |
| medium 8 | 280 | 744 | 0.155327 / 1 / +250 | 0.097680 / 1 / +250 | 0.155392 / 1 / +250 | 0.554198 / 1 / +250 |
| medium 8 | 280 | 745 | 0.031969 / 3 / +250 | 0.031686 / 3 / +250 | 0.035112 / 3 / +250 | 0.359717 / 1 / +250 |
| medium 8 | 280 | 746 | 0.087366 / 2 / +250 | 0.069421 / 2 / +250 | 0.074842 / 2 / +250 | 0.317866 / 1 / +250 |
| medium 9 | 294 | 590 | 0.078350 / 3 / +250 | 0.055147 / 3 / +250 | 0.085648 / 3 / +250 | 0.198926 / 1 / +250 |
| medium 9 | 294 | 591 | 0.156906 / 2 / +250 | 0.120414 / 2 / +250 | 0.141851 / 2 / +250 | 0.603003 / 1 / +250 |
| medium 9 | 294 | 592 | 0.200618 / 1 / +250 | 0.048308 / 3 / +250 | 0.191708 / 1 / +250 | 0.293353 / 1 / +250 |
| large 8 | 309 | 1599 | 0.083487 / 2 / +300 | 0.041934 / 2 / +300 | 0.082885 / 1 / +300 | 0.486332 / 1 / +300 |
| large 8 | 309 | 1600 | 0.084727 / 1 / +300 | 0.000000 / 3 / +121 | 0.083249 / 1 / +300 | 0.136521 / 1 / +300 |
| large 8 | 309 | 1601 | 0.000000 / 3 / +300 | 0.000000 / 3 / +4 | 0.000000 / 3 / +4 | 0.476958 / 1 / +300 |

## Before the canvas: twelve ends on small 2 and small 6

The watcher trace in `reach-trace.txt` records absolute turn, map, +offset, total people, Standing, each army's home, destination, people and notes, nearby non-capital homes in supply ring (distance, clan ID, home, affiliation, people), threatened own non-capital homes (clan ID, home, people, rival army, distance) and actual events. Four nearest candidates are listed per army; the supply ring is an opportunity screen and a full march check still matters. The threat screen includes a rival within two steps or with that home as destination.

### Small 2

- Pick 281, 765.65 people. Armies #465 Red, #466 Blue and #467 Gold are raised on the first end. Red and Blue initially aim at Gold capital 69, while Gold heads back toward Blue capital 506.
- Turn 285, 814.34 people. Red #465 (2 warriors) stands on 44 and joins #19 by army. Gold #467 (2 warriors) stands on 410; #300 is freed from Blue, then joins Gold after the next end, turn 286. #300 has 9.71895 people at release. At 285 Blue's own #469 (4 people, 442), #282 (5.71696, 378), #330 (10.39227, 475), #100 and #323 (shared 474) are within two steps of Gold #467. No defensive target appears in Blue's orders. On 286 all three armies halt for low packs. Blue's #466 forages at 132, ten steps from #300, and Gold holds 410. Total people 827.95.
- Turn 287, 836.29 people. Gold #467 has two competing supplied non-capital homes: Blue #485 at 134 (4 people, seven steps), neutral #477 at 86 (4 people, eight steps). It chooses capital 69 because “a rival army it can't beat is on its land”. On arrival at 286 it joins #472 by army; on the next end joins #231 by army. Red and Blue go home because their packs are low and the land bare.
- By 290, Blue #466 is back at 410 and joins #461 by army, while Gold is two steps from Blue #485 (2.97997 people). It still has destination 69. At 291 Red joins #27 en route, and by 293 Red #465 is at its own capital, Blue #466 heads for 69 again and Gold #467 heads to 506. Total people 875.17. Across the trace five army joins and one army release are separate from the orders that intended to take capitals; no army is lost.

### Small 6

- Pick 250, 568.81 people. On the first end Red #417 with one warrior moves to 505 aiming at Blue capital 755 (“it outweighs it”). Candidate homes at 251 include neutral #224 at 408 (4 steps, 4.61386 people), #143 at 529 (6 steps, 4.07738), #307 at 374 (6 steps, 7.20369) and #107 at 467 (8 steps, 5.53192). Gold #419 at 28 has #285 and #330 each two steps away (4.25623 and 4.03225 people); it posts toward the capital, then marches on Red. At 252 #285 joins incidentally. Red and Blue each join one clan on the first end.
- At 252 Blue #418 (2 warriors) at 592 aims at Red capital 472 despite Red #417 being two steps from its own #369 (4.12988 at 668) and #394 (5.54913 at 669). At 253 Blue redirects to its capital because “a rival army it can't beat is on its land”; it stops at 619 with its line cut by Red. Red stands on 714, frees Blue #116 (3.8799956 people). Blue's threatened #398 at 715 is one step from Red, #138 at 734, #283 at 737, #369 and #394 two away. Blue neither contests 714 nor holds the threatened non-capital homes. The alternative neutral #378 at 739 is five steps and 5.17319 people.
- At 254 Red takes Blue capital 755 and joins #117 there, Blue #418 disappears. #116 joins Blue by trade before the fall, so the release is not converted into a clean military two-end win. At 255 Red #417 joins #394 at 669, a previously Blue home; Gold #419 joins #316 at 314 by army. Red starts toward Gold capital 44. Total people 619.94.
- At 255–256 Gold #419 rests at 314 within one step of Red #206 at 345 (5.93218 then 6.74729 people). Red returns toward its capital 472 because a rival army it cannot beat stands on its land. At 257 Red #417 with 3 warriors instead marches toward the rival at 314 because it outweighs it, leaving neutral #224, #307, #434 and #143 in its ring. Gold retreats toward home hungry and loses a warrior each end 257–259, then disappears; the lost people rejoin clan #24. Gold's own #316 at 314 (3.23755 people) is threatened by Red's intended march at 257. At 258 Red resupplies at its capital. From there #224 (6.03821) and #307 (6.65583) are equal two-step opportunities. On 259 Red chooses Gold capital again; #224 joins Red by gift. At 262 the people total is 651.65 and Gold has raised #453. The planner has no deliberate sustained non-capital occupation or home defence in these cases.

### Canvas forks

- `field/front-2-pick.json`, `front-2-4.json` (285, rival on #300's home), `front-2-8.json` (289), `front-2-12.json` (293); watch or reload to follow the above. For Red led, `field/reach-opening.json` is at 282 after Raise and Claim with army #459 at home. March it to #429's home 307 for the same approach as build-1's `field/neutral-capture.json`; use the corresponding `field/neutral-control.json` short fork.
- `field/front-6-pick.json`, `front-6-4.json` (254 after Blue fall), `front-6-8.json` (258 with equal two-step neutral targets), `front-6-12.json` (262). From pick, watch two ends for the Blue threat at 252, then one end for release. To fork as a player, use the existing close-front led Blue save `field/release.json` (257, #375 freed), or remove its last EndTurn to start at 256 before the release. Build-2's feed stage gives the clean second end; the unmodified field fork surrenders, making the alternative approach and supply choices measurable.

