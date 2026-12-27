# Build 3 · Reach control and the easel front

## D8 · Opening, independent replay and four controllers

**Met.** The page check runs first (`node relay/specs/639/play-reach.mjs relay/specs/639/reach-page.json`). Small 2, Lead Red from the pick at 281, select the Red chip, Raise… one warrior, P, click tile 307, Escape, End turn. The page save and full readings are `reach-page.json` and `reach-page-reading.json`.

| Reading | Capital #453 tile 166 | Clan #429 tile 307 | Red Standing | Blue Standing | Gold Standing |
|---|---|---|---:|---:|---:|
| Pick 281 | No army, 43 claim tiles | Unaligned, 6.2217847052599 people | 0.1291696092250113 | 0.12455627292682148 | 0.06868627668762864 |
| After Raise and connected Claim | #459, 1 warrior, 44 tiles | Unaligned, same people | 0.1291696092250113 | 0.12455627292682148 | 0.06868627668762864 |
| End 282 | #459, 1 warrior, 44 tiles | Unaligned, 7.155052411048885 people | 0.1336850524331412 | 0.1347365381173502 | 0.06461272398605225 |

The judge's first Reach orders for #453 are Raise 1 into a new camp and Claim the existing 43 tiles plus 307. Both are selected at the start of 281. The page paint sends 43 tiles, omitting implicit root 166, which the claim rule restores. The actual claim, capital camp, clan and state are identical. Page log digest at 282 is `74a82873c33ce1a6`; exact historical order log digest is `dee944fbf31106b3`, matching `reach_first_digest` in the report. The independent native replay of both orders has identical log-free state digest `b3fadaf3aa528660`. The log-shape difference explains the full digest difference; the two repeat watched runs have no digest mismatches.

`measure-reach.rs` rebuilds the pick from the page save, independently sends the exact native opening, runs the rest of the Reach game and replays the resulting full save (`reach-red-end.json`). The replay's end is 481 (+200), limit, Blue wins. The action log replays to digest `a2d20c472c7517bd`. Independently summing every clan and unit gives 1074.8400284605689 total people and these numerators.

| Civ | People | Share | Place |
|---|---:|---:|---:|
| Red 453 | 169.9927541996022 | 0.15815632996388584 | 2 |
| Blue 454 | 195.93668016025015 | 0.18229380649405 | 1 |
| Gold 455 | 74.49651136659197 | 0.06930939432288265 | 3 |

The independently counted rank and `rank_of` are both 2. Judge Reach is exactly 0.15815632996388584, place 2, limit +200. See `reach-replay.json`. The harness uses actual logged orders through `act`.

The historical `claim_to` path search and ties are identical to the reference source (fewest new tiles, more people, lower home tile, then existing clan ID order). The control reads the capital guard as the old text printed it, to one decimal. It raises one warrior below four, into a legal capital army first, then other legal existing armies in ID order, then a new army at the capital. It reads the legal claim offer before raising, sorts the combined claim, then sends it after Raise. Every policy action passes through the led player's door. No march, gift, zone or additional orders are issued by Reach.

## Measured reports

Easel revision 907c000 on relay/699, run `sansfiat sweep --judge --json` (214.43 seconds; no stderr or panics). The evidence executable adds a call to the ordinary `print_text(&report)` before the JSON serialization, so both files read the same report from one sweep. The extra print and delimiter are absent from the committed engine. `judge.json` is the unmodified serialized report and `judge.txt` the actual text renderer. Both preserve the other report scores. The new column keys are `ai` and `reach`; existing `auto` is the piece and `idle` the idle controller. Each has measured Standing, rank, why and turns since pick. The watched run already goes to its end and at least +200. The AI row uses its recorded end's Standing history, including an early conquest before +200 or the later medium/large limit. The three led runs stop at their own end, including led fall. The fresh pick is cloned for each led controller; the same null draws apply after choosing, including in floor mode.

Reference `origin/relay/639-base` = 0bebbeadec303a6a2be40564c8f88a3800a4e5d2, engine tree `b6418d47b8c964735bd56dc64bad8ac99168e018`. The cached `relay/specs/546/judge-wear.json.gz` is the build-3 report at the tree landed in 4d6e171 (the #546 judge records no further engine changes). `git ls-tree 4d6e171 engine`, `git ls-tree fe5fe53 engine`, and `git ls-tree origin/relay/639-base engine` all give the same tree. The gzip SHA-256 is `cae65a92c9553422a0180cc72a75823b676477b7db2d5e0725866d5d338910c3`. Hence its idle, piece, and ordinary judge scores are reused. The earlier `judge-main.json` is from a different tree and is excluded. A detached worktree at 0bebbea runs `reference-reach.rs` with the identical policy and the guard constant, no other engine changes, measuring all 21 Reach games and all seven watched games to their actual ends. Output is `judge-base-reference.json`; no panic. The AI end ranks and all nine shares from the three maps ending at +200 agree with the cache where its +200 sample is the end. The small 6 watched game ends at +35 conquest on the reference; its new easel counterpart ends at +200. Medium and large watched actual ends are +250 and +300.

Each cell below is Standing (fraction) / place / horizon and ending. The old Standing formula credits land, so absolute Standing comparisons include the rule change. Reach's mean across the 21 games goes from 0.367477 (16 first places) to 0.070114 (3 first places); piece from 0.099574 (6 first places) to 0.073467 (6); idle 0.055423 (1) to 0.036593 (2); AI 0.134848 (7) to 0.080330 (7). All values measure independent games. No noise floor was requested.

### Easel, 907c000

| Map · pick · civ ID | AI | idle | piece | Reach |
|---|---|---|---|---|
| small 2 · 281 · 453 | 0.228193 / 1 / +200 limit | 0.169267 / 2 / +200 limit | 0.188349 / 2 / +200 limit | 0.158156 / 2 / +200 limit |
| small 2 · 281 · 454 | 0.000000 / 3 / +200 limit | 0.000000 / 3 / +6 fell | 0.176892 / 2 / +200 limit | 0.185527 / 2 / +200 limit |
| small 2 · 281 · 455 | 0.072860 / 2 / +200 limit | 0.000000 / 3 / +49 fell | 0.000000 / 3 / +28 fell | 0.050134 / 3 / +200 limit |
| small 3 · 179 · 174 | 0.196046 / 1 / +200 limit | 0.000000 / 3 / +3 fell | 0.173058 / 1 / +200 limit | 0.093779 / 2 / +200 limit |
| small 3 · 179 · 175 | 0.062472 / 2 / +200 limit | 0.064941 / 2 / +200 limit | 0.133923 / 1 / +200 limit | 0.060023 / 2 / +200 limit |
| small 3 · 179 · 176 | 0.000000 / 3 / +200 limit | 0.000000 / 3 / +3 fell | 0.000000 / 3 / +4 fell | 0.000000 / 3 / +13 fell |
| small 6 · 250 · 410 | 0.167119 / 1 / +200 limit | 0.000000 / 3 / +4 fell | 0.000000 / 3 / +10 fell | 0.109259 / 2 / +200 limit |
| small 6 · 250 · 411 | 0.000000 / 3 / +200 limit | 0.000000 / 3 / +4 fell | 0.121061 / 2 / +200 limit | 0.100950 / 3 / +200 limit |
| small 6 · 250 · 412 | 0.092797 / 2 / +200 limit | 0.090030 / 2 / +200 limit | 0.095802 / 2 / +200 limit | 0.091018 / 2 / +200 limit |
| small 9 · 249 · 347 | 0.124556 / 2 / +200 limit | 0.000000 / 3 / +5 fell | 0.000000 / 3 / +69 fell | 0.112652 / 2 / +200 limit |
| small 9 · 249 · 348 | 0.092651 / 3 / +200 limit | 0.107911 / 2 / +200 limit | 0.114075 / 1 / +200 limit | 0.098977 / 2 / +200 limit |
| small 9 · 249 · 349 | 0.172449 / 1 / +200 limit | 0.000000 / 3 / +94 fell | 0.163899 / 1 / +200 limit | 0.000000 / 3 / +162 fell |
| medium 8 · 280 · 744 | 0.102296 / 1 / +250 limit | 0.096539 / 1 / +250 limit | 0.096529 / 1 / +250 limit | 0.088808 / 1 / +250 limit |
| medium 8 · 280 · 745 | 0.030298 / 3 / +250 limit | 0.022593 / 2 / +250 limit | 0.027140 / 2 / +250 limit | 0.022802 / 3 / +250 limit |
| medium 8 · 280 · 746 | 0.032005 / 2 / +250 limit | 0.012609 / 3 / +250 limit | 0.028023 / 3 / +250 limit | 0.010452 / 3 / +250 limit |
| medium 9 · 294 · 590 | 0.037933 / 2 / +250 limit | 0.025279 / 3 / +250 limit | 0.032465 / 2 / +250 limit | 0.025127 / 3 / +250 limit |
| medium 9 · 294 · 591 | 0.126693 / 1 / +250 limit | 0.108283 / 1 / +250 limit | 0.121848 / 1 / +250 limit | 0.104072 / 1 / +250 limit |
| medium 9 · 294 · 592 | 0.034706 / 3 / +250 limit | 0.028840 / 3 / +250 limit | 0.036588 / 2 / +250 limit | 0.031034 / 3 / +250 limit |
| large 8 · 309 · 1599 | 0.028730 / 2 / +300 limit | 0.042157 / 2 / +300 limit | 0.033153 / 2 / +300 limit | 0.035016 / 2 / +300 limit |
| large 8 · 309 · 1600 | 0.085122 / 1 / +300 limit | 0.000000 / 3 / +15 fell | 0.000000 / 3 / +10 fell | 0.066323 / 1 / +300 limit |
| large 8 · 309 · 1601 | 0.000000 / 3 / +300 limit | 0.000000 / 3 / +4 fell | 0.000000 / 3 / +4 fell | 0.028279 / 3 / +300 limit |

### Reference, origin/relay/639-base at 0bebbea

| Map · pick · civ ID | AI | idle | piece | Reach |
|---|---|---|---|---|
| small 2 · 281 · 453 | 0.369649 / 1 / +200 limit | 0.287476 / 2 / +200 limit | 0.341801 / 1 / +200 limit | 0.909239 / 1 / +200 limit |
| small 2 · 281 · 454 | 0.000000 / 3 / +200 limit | 0.000000 / 3 / +6 fell | 0.000000 / 3 / +155 fell | 0.588013 / 1 / +200 limit |
| small 2 · 281 · 455 | 0.077900 / 2 / +200 limit | 0.000000 / 3 / +51 fell | 0.106440 / 3 / +200 limit | 0.216295 / 3 / +200 limit |
| small 3 · 179 · 174 | 0.545082 / 1 / +200 limit | 0.000000 / 3 / +3 fell | 0.000000 / 3 / +20 fell | 0.233655 / 2 / +200 limit |
| small 3 · 179 · 175 | 0.186317 / 2 / +200 limit | 0.055823 / 2 / +200 limit | 0.279357 / 2 / +200 limit | 0.541091 / 1 / +200 limit |
| small 3 · 179 · 176 | 0.000000 / 3 / +200 limit | 0.000000 / 3 / +3 fell | 0.000000 / 3 / +4 fell | 0.000000 / 3 / +13 fell |
| small 6 · 250 · 410 | 0.237361 / 1 / +35 conquest | 0.000000 / 3 / +4 fell | 0.000000 / 3 / +10 fell | 0.575461 / 1 / +200 limit |
| small 6 · 250 · 411 | 0.000000 / 2 / +35 conquest | 0.000000 / 3 / +4 fell | 0.000000 / 3 / +24 fell | 0.305898 / 2 / +200 limit |
| small 6 · 250 · 412 | 0.000000 / 2 / +35 conquest | 0.088759 / 2 / +200 limit | 0.000000 / 2 / +76 fell | 0.378386 / 1 / +200 limit |
| small 9 · 249 · 347 | 0.197988 / 1 / +200 limit | 0.000000 / 3 / +5 fell | 0.000000 / 3 / +51 fell | 0.188590 / 1 / +200 limit |
| small 9 · 249 · 348 | 0.169569 / 2 / +200 limit | 0.103321 / 2 / +200 limit | 0.162885 / 3 / +200 limit | 0.353517 / 1 / +200 limit |
| small 9 · 249 · 349 | 0.169190 / 3 / +200 limit | 0.163907 / 2 / +200 limit | 0.349879 / 1 / +200 limit | 0.000000 / 3 / +67 fell |
| medium 8 · 280 · 744 | 0.155327 / 1 / +250 limit | 0.097680 / 1 / +250 limit | 0.155392 / 1 / +250 limit | 0.554198 / 1 / +250 limit |
| medium 8 · 280 · 745 | 0.031969 / 3 / +250 limit | 0.031686 / 3 / +250 limit | 0.035112 / 3 / +250 limit | 0.359717 / 1 / +250 limit |
| medium 8 · 280 · 746 | 0.087366 / 2 / +250 limit | 0.069421 / 2 / +250 limit | 0.074842 / 2 / +250 limit | 0.317866 / 1 / +250 limit |
| medium 9 · 294 · 590 | 0.078350 / 3 / +250 limit | 0.055147 / 3 / +250 limit | 0.085648 / 3 / +250 limit | 0.198926 / 1 / +250 limit |
| medium 9 · 294 · 591 | 0.156906 / 2 / +250 limit | 0.120414 / 2 / +250 limit | 0.141851 / 2 / +250 limit | 0.603003 / 1 / +250 limit |
| medium 9 · 294 · 592 | 0.200618 / 1 / +250 limit | 0.048308 / 3 / +250 limit | 0.191708 / 1 / +250 limit | 0.293353 / 1 / +250 limit |
| large 8 · 309 · 1599 | 0.083487 / 2 / +300 limit | 0.041934 / 2 / +300 limit | 0.082885 / 1 / +300 limit | 0.486332 / 1 / +300 limit |
| large 8 · 309 · 1600 | 0.084727 / 1 / +300 limit | 0.000000 / 3 / +121 fell | 0.083249 / 1 / +300 limit | 0.136521 / 1 / +300 limit |
| large 8 · 309 · 1601 | 0.000000 / 3 / +300 limit | 0.000000 / 3 / +4 fell | 0.000000 / 3 / +4 fell | 0.476958 / 1 / +300 limit |

Both runs cover all seven retro maps and all 21 civs in ID order. Easel text has exactly 21 rows and each of its 84 Standing/place/end triples matches JSON at text precision. Reference watched end ranks match the cache.

| Score | Reference 0bebbea | Easel 907c000 |
|---|---:|---:|
| Standing top at +200 | 0.257223 | 0.153454 |
| Standing aligned at +200 | 0.404922 | 0.24046 |
| Lead changes | 9 | 4 |
| Swings | 14 | 10 |
| Spread at +200 | 0.217228 | 0.130827 |
| Orders per 100 | 66.5762 | 66.1381 |
| People changed | 1975.52 | 1284.39 |
| Claims taken | 56 | 81 |
| Land changed | 703 | 653 |
| Camps kept | 16 | 15 |
| Camps lost | 27 | 25 |
| Warriors starved | 124 | 227 |
| People vs no-army control | 0.98572 | 0.984689 |
| Pre-games by centres | 7 | 7 |
| Panics | 0 | 0 |
| Digest mismatches | 0 | 0 |

## Short front readings for the canvas

The bounded watcher traces `small-2-front.json` and `small-6-front.json` cover 13 ends each, starting at the pick. Each row reads starting camps, pack turns, candidate clan IDs, locations, population, reach cost, allegiance, and threats; it then records order-kind count differences, actual surviving camps, destinations, new reasons, selected events and Standing. A candidate is a living non-capital neutral or rival clan with a legal move and a path within the pack or a supply ring below 1, without a rival army already standing on its home. A threat observation is an aligned non-capital home within two hex steps of a rival camp or its destination. These are opportunities, with repeats across turns/armies; they are not strategic scores. Terrain costs, reasons and subsequent survival remain in the trace.

| Small map | Ends | Candidate observations | Threat observations | Military joins / people at event-end | Military frees / people at event-end |
|---|---|---:|---:|---:|---:|
| 2 | 281–293 | 393 | 22 | 5 / 29.636917 | 2 / 13.870067 |
| 6 | 250–262 | 385 | 10 | 6 / 31.495338 | 1 / 3.879996 |

No home-prioritising march reason occurs in these windows. The joins are incidental to capital, post, food or retreat orders. At small 2 Red 465 and Blue 466 march toward Gold's capital and Gold 467 toward Blue's. At turn 282 Gold 467 is at 132, pack 3.9 turns, 31 legal candidates. #120 at 231 (7.332 people, cost 4.0, 4 steps), #441 at 159 (4.259 people, cost 5, 4 steps), #231 at 136 (3.663 people, cost 5, 4 steps) are competing homes. Gold raises and moves for Blue's capital instead. At end of 284 (visible 285) Red 465 stands on #19 at 44 (5.740 people, wins) and Gold 467 arrives on Blue #300 at 410 (9.719 people, frees). Gold has 0.534 pack turns at 285; the only immediate candidate is freed #300! Blue 466 is at 132 with 0.388 pack turns, 7 threatened own residents near Gold 467, including #330 at 475 (10.392 people) and #100 at 474 (5.722 people). Both armies halt to forage because of the low pack, and Gold joins #300 at visible 286 (9.718 people). Blue's lost people remain lost even as Gold returns toward its capital. Red/Blue/Gold aligned clan people at 285 are 114.439/103.133/43.274. At turn 293 before the last end they are 143.880/128.664/43.814. The final visible 294 Standing is 0.167756/0.148935/0.054482. No capital falls in the window.

To replay: Watch small 2, end four times, inspect #300 and #467 on tile 410 at 285, end once. The two led forks are already documented in rules.md and view.md: Lead Gold at 281, Raise 2 (camp 459), move to 410, end four times; one more end holds the release and wins, moving to 443 leaves it free. Lead Red at 281, Raise 1 (#459), move to 307, end once; either end again or halt at 248. The home changes independent of the army; inspect by ID. These give the canvas same-home hold/withdraw and neutral-home alternatives without long runs.

Small 6 Watch: at 251 Red 417 at home 505 has 37 candidates. At 252 Red at 619, 2 people, pack 2.825 turns, 25 candidates: neutral #324 at 593 is 5.292 people one step away (cost 1), Blue #394 at 669 is 5.549 people two steps away (cost 2), Blue #369 at 668 is 4.130 people two steps away (cost 3). Red keeps its earlier capital order to 755; Blue 418 at 592 has 14 alternative candidates including Red #222 at 505 (6.349, three steps). Blue sees Red on its land and orders a march back to the capital, stops at 619. Own #369 and #394 are threatened by Red. At the end of 252 Red 417 stands on #116 at 714 (3.880 people) and frees it. At 253 Blue 418 has five threatened own homes (for instance #138 at 734, 6.837 people, and #283 at 737, 2.990 people). Blue continues toward the capital; Red arrives first at 755 and Blue falls at visible 254. Blue's remaining allegiance is released by fall. Red gains #117 at the capital (8.328 people) and later #394 at 669 (2.260). Gold loses one warrior to hunger on each of turns 256–258. Red then turns from the Gold capital march to its own capital at 255 because of Gold's threat, and targets Gold 419 at 314 at 256 because it outweighs it; it returns to fill at 257. At the end of the 13-end window, Standing is 0.139056 Red, 0 Blue, 0.082103 Gold.

**A small 6 led attack that keeps the capitals standing.** Load `small-6-red-approach.json` at visible turn 252. From the normal pick (250) Lead Red, Raise 2 warriors at 472, Move #416 to Blue's #116 home 714, end twice. The other two civs are on the easel AI. Blue 418 is two steps away at 592 when Red is at 619, and #116 is Blue with 3.8896265118349955 people. Fork from there.

| Save / order | Visible turn | Red #416 tile / people | Blue #418 tile / people | #116 at 714 civ / people / freedBy |
|---|---:|---|---|---|
| approach | 252 | 619 / 2 | 592 / 2 | Blue / 3.8896265118349955 / null |
| release, end | 253 | 714 / 2 | 619 / 2 | null / 3.8799955887047974 / 410 |
| withdraw, Move 619 then end from approach | 253 | 619 / 1.6 | 619 / 1.56 | Blue / 3.8799955887047974 / null |
| hold, end from release | 254 | 714 / 1.6 | 714 / 1.56 | Blue / 3.8799955887047974 / null |

Names are `small-6-red-{approach,release,withdraw,hold}.json`. On the hold fork Blue's army reaches the contested home and the resident joins Blue by trade (event 253). The army does not win it as both camps survive on the home. The withdraw fork has a fight on 619 instead and #116 never frees. The approach is a deterministic quick defence fork with real nearby alternatives #394, #369, #324; the lead's move and legal raise pin the pressure on the opposing planner without requiring a capital conquest. The watch fork and the led fork put defence, supply, rival movement, release and market credit into the same short interval. The canvas can compare its planner by giving Red the same actions from the pick. Inspect #116 and #418 through the page after each end; replay saves, since the planner's future orders may change.

## Reproduction

The full report comes from the easel branch. `python relay/specs/639/judge-read.py` verifies matching coverage, each of the 84 text/JSON Standing/place/end triples, the page's first order and its connected claim equivalent, the exact native opening digest and the independent complete replay's rank/share. It emits the tables above.

For the independent native harness, temporarily make `engine/core/examples/measure-reach/`, copy `measure-reach.rs` there as `main.rs` and copy `engine/cli/src/sweep_reach.rs` there as `policy.rs`. From engine run `cargo run --release -p engine --example measure-reach -- ../relay/specs/639/reach-page.json /tmp/reach-proof` with the output directory already created. Remove the temporary example afterwards. Reference: detached worktree at 0bebbea, same Reach policy copied as `core/examples/reference/reach_policy.rs`, `reference-reach.rs` copied as its `main.rs`, and append the `ReachRules`/ `REACH` declarations to base `core/src/data/game.rs`. Run `cargo run --release -p engine --example reference`. This leaves the reference game tree untouched apart from the scratch harness and its policy constant.

## Engine checks

On 77cb50f (same game and report code as 907c000, plus the watched recorded-end regression test), the targeted regression test and CLI clippy pass. The single foreground `timeout 600 engine/check.sh` reaches its 600-second timeout after formatting, workspace clippy, 521 Rust tests passed (7 ignored, 0 failed, no test file over 60 seconds), wasm build, all five cross-build comparisons (1755 digests), both Node checks and atlas check pass. The page suite has not returned its verdict at the timeout. Completed that remaining command directly, `node www/play/all.mjs`, on the same revision: all 32 scripts pass, exit 0. No change to the engine follows the checks. The D8 evidence verifier and both measured report readings pass.
