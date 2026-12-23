# #552 QA

Branch `relay/552` at b516371; control `main` at 495ff0a. Binaries: `engine/target/release/sansfiat`, `/tmp/main/engine/target/release/sansfiat`.

## Verdicts

| Line | Verdict | Evidence |
|---|---|---|
| Goal | partly | Levers, the store's ledger and the alerts hold on real maps; the gift's "where it could" can name a market no path reaches (bug 2). |
| D1 | partly | Settlement stores give (Red on the AI, small 2 0.00 → 0.46 a turn, small 61288 0.03 → 0.21, main beside); the market named "nearest" can be unreachable (bug 2). |
| D2 | met | No army went hungry for food its store gave away: every flagged army-turn drew nothing from a full store too, because it was marching (`qa/march.mjs`); the Spent row names each cause. |
| D3 | met | 3 AIs' seats idle on 7 maps and both builders' saves: every alert is the led civ's own loss or trouble, or a rival taking its land (`qa/sample.mjs`, `qa/alerts.mjs`). |
| D4 | met | `founds Blue's settlement`, `founds Red's settlement` in AI games on small 2, 61288, medium 8; no other `settles` in any event text there. |
| D5 | met | 119 new-army raises (29 with obsidian) and 246 raises from saved positions (153 with obsidian, into armies too): preview = army, 0 mismatches. The Fill order no longer exists (#356); the Pay row stands for it, greyed with its reason. |
| D6 | met | Page: "8.67 days, 2 turns", arrived in 2; scout "Known route 7.33 days, 2 turns". 177 of 202 marches on four maps took exactly the turns said; the rest met a fight, hunger or a changed trail. |
| D7 | met | `play/` holds both saves, logs, notes and PNGs; both saves load on this build. |
| D8 | met | Both `play/*.live.jsonl` hold only player commands; no `inspect`, `act` or `eval`. |
| AC1 | met | `play/levers.md`, one map or the other; the two levers it left unproved besides Pillage I pressed on the page (below). Pillage only ever shows its greyed reason, as the spec settles it. |
| AC2 | partly | Medium 9 as Red at the pick names (18, -7), 4 steps, 2 clans, and a click there selects the festival; medium 8 at turn 321 names (12, -5), which no path reaches, while 18 other markets with foreign clans are reachable. |
| AC3 | met | The ledger adds up on every store on 4 maps watched, led idle and scripted (the only breaks are a fallen capital's store, which starts afresh); page state = CLI `inspect` at turn 306; alerts as D3. |
| AC4 | partly | Small 61288 Gold 115.8 vs 57.4, 8 levers vs 4; medium 9 Red 91.0 vs 16.4, 7 vs 2 (`play/count.py`, `judge`: same counts). Small 2 as Red, the map of M5's check and #338's second game, is not played yet: the spec leaves it to the play step. |
| AC5 | met | `canvas.md` maps each of 12 fixes to a script in `engine/www/play/`; `play/` holds the saves and PNGs. I did not rerun `all.mjs`: build-3 ran it on this code. |

## Bugs, most serious first

1. **A scout's route order hangs the text view** (health; introduced by this piece, main has no route turns there). `cli/src/view.rs:385` calls
   `units::turns` on a `route_plan` path, which crosses passes no trail lies on, so it never returns. Build-3 fixed the same fault in the page
   (`web/src/stores.rs::way` counts days over a day's labour) and not here. The order is never saved, so the game isn't stuck, but that route
   can't be ordered in `sansfiat play`. Repro: `cp relay/specs/552/qa/medium8-t321.json /tmp/r.json; echo '{"type":"order","civ":744,"order":{"type":"route","unit":747,"from":1184,"to":212}}' | timeout 30 engine/target/release/sansfiat play --game /tmp/r.json` exits 124.
   The page's engine takes the same order in under a second (`qa/route-hang.mjs`).
2. **A gift that reaches nobody can name a market no one can walk to** (D1, AC2). `gifts::gift_near` ranks by hex steps and never asks for a
   path. Medium 8, turn 321 of the general game: it names (12, -5), "13 steps from your capital"; `path(capital, there)` is none and a march
   there is refused `no route there`; the nearest reachable one is 16 hex steps off at (-8, 20). Repro: `node relay/specs/552/qa/gift-unreachable.mjs`
   from the repo root, after `engine/build-web.sh`. Main has no such row.

Not reported as new:

- Ranking by hex steps also names a market over twice the walk of the closest one in 61 of 619 samples (`qa/near.txt`: small 9, medium 8,
  large 8, all Gold). Bug 2's fix (rank by the walk) settles this too.
- A lone rider wins a clan (feature game: 14.4% → 53.6% with one-rider armies): the open idea "A lone cut-off rider wins clans".
- A cut-off or hungry army's alert repeats every other turn as its line flickers (small 61288 from turn 236): the open `CampCutOff` idea.
- A settlement's store gives away all it holds beyond its units' draw (Keep is the capital's alone), so at a gift of 20 its Raise stayed
  greyed for good; at gift 0 it filled and raised. The player's own setting.

## The two games

Both players drove most of their game with scripts that probe orders, so their order counts, refusals and notes are thin evidence of how a
person plays. Game files are in `qa/` (the feature lines gzipped).

- **Feature, small 61288, Red, turns 231-331.** `judge`: Standing 53.6% (rank 1) against 23.4% with every civ on the AI and 0.6% idle.
  Reached: the gift at a settlement (turn 236, 4 clans), the "reaches no clan" row, the store's flow, own-civ alerts. Stopped: no
  obsidian figure and no march turns on the text view's raise and move orders (the page has both).
- **General, medium 8, Red, turns 280-380.** `judge`: 37.6% (rank 1) against 21.9% AI and 10.8% idle. Stopped by bug 1 (no trail ever laid)
  and by bug 2 (the gift pointed where no army could go).

Play note findings, by kind:

- **no choice**: none found beyond the scripts' own repeats.
- **reason**: general, turns 280-321: claims made "for levy"; after founding a claim moves no clan or levy (founding ledger, clans.md 7).
- **no result**: general `setGift`, the whole game: no clan reached. Feature: thousands of refused claims from one probing script.
- **idle**: 64 (feature) and 53 (general) of 100 turns with no order, longest run 5 and 4: marches.
- **missed line**: general never tried the guard, a signpost or Keep; feature never the guard or a zone.
- Never tried: general: zone, signpost, unclaim, resupply, pack animals. Feature: zone, switches, resupply, unclaim.

## The page

Medium 9 as Red from the pick to turn 306, through `live.mjs`: the Gift row and a click on its market; the store rows before and after a raise;
Pay, Attack and Defence; a march's days and turns and its arrival; the cut-off alert; the scout's Move to on land (a lever build-3 left
unproved) and Route to. Page `inspect '#628'` equals `sansfiat inspect` on the saved game at turn 306, state and notes.

Small 61288 from the feature game's turn 237 (`qa/settlement-t237.json`): the Gift row splits "6.4 at the capital, 0.9 at (-11, 11)"; with
the gift at 0 the settlement's store filled, and **Raise at the settlement** (the other lever left unproved) made army 359 there at turn 251,
the store 6.71 → 1.71. Screenshots: `qa/panel-civ.png`, `qa/scout-route.png`, `qa/settlement-raise.png`.

## Other runs

- `run` for 600 turns on small 5, small 11, medium 3, medium 21, large 4: no panic; saves replay under `digest --game`.
- `gifted` a turn over 100 AI turns, branch beside main (`qa/gifted.mjs`): up on small 2 (Red 0.00 → 0.46, Blue 0.00 → 0.04) and small 61288
  (Red 0.03 → 0.21); unchanged on small 3, 6, 9, medium 8, 9, large 8.
- Edge orders (raise 0, disband 0, gift 61, keep -1, a zone past its cap) are refused with reasons.

## Checklist (set before looking)

Every line starts unmet.

### Goal

> Every lever a player pulls on the page shows a result. The gift reaches clans at every market the civ has a store at, and when it reaches nobody it says where it could. The view says what spends the store. The alerts are the led civ's own. A session plays the page in Chrome for 100 turns, on small 61288 and on a map chosen for herds, and fixes the worst of what a player meets there.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| each lever shows a result | every lever pressed by me shows a change or a greyed reason | row/reason changes / nothing | page run via live.mjs | build-3: three levers unproved in play |
| gift at every store | settlement store's gift reaches clans on a real map | settlement row gave > 0 / 0 | AI games, ledger | |
| unreached gift says where | 100% of unreached turns name a market | gift_words / "reaches no clan" alone | sample views | |
| store spending shown | ledger sums to store change, 0 error | | wasm sample | |
| alerts own only | 0 foreign alerts over 100+ turns | | led games + script | |
| played and fixed | two saved games load; no new severe fault in my runs | | live.mjs load, my play | build-3 "mostly met" |

### D1

> A civ gives at every market where it has a store, now that a settlement's store is an actor. A gift that reaches nobody names the nearest market where clans that aren't the civ's trade.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| gives at capital and every settlement market | every settlement with foreign visitors and spare food gives > 0 | gift_places given > 0 / 0 | wasm sample over AI games, small 61288 and small 2, main beside | |
| nobody: names nearest market with foreign clans | named market = nearest by my own computation, all sampled turns | | wasm sample against inspect of clans' markets | |

### D2

> A store feeds its civ's units before it gives, and the view says what spent the store this turn.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| units fed before gift | 0 army-turns hungry for food its store gave | | sample all AI + led games | |
| view says what spent | before + ledger = after, every store every sampled turn | | wasm sample | |

### D3

> An alert is the led civ's own trouble, or a rival's gain from its land. A rival's clan joining elsewhere goes to the feed.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| alerts are own trouble or rival gain from land | 0 others | | dump alerts for each civ led over 8 games | |
| rival joins elsewhere: feed only | present in feed, absent from alerts | | same | |
| rival gain from land alerts | every such event alerts | | same | |

### D4

> The feed says "founds" when a daughter founds a settlement, and "settles" only for the way of life.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| founding says founds | all founding lines | | events of AI games | |
| "settles" only way of life | 0 other uses in events, notes, page words | | grep events and www | |

### D5

> A raise shows the strength obsidian adds. The fill order shows greyed, with the reason, when the store holds no salt.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| raise preview shows obsidian's strength | preview = army after raise, to 0.01 | | wasm on real maps, page | |
| no salt: greyed with reason | Pay row `none` + reason | | page | Fill order gone since #356 |

### D6

> A march along a scout's route says its turns as well as its days.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| days and turns shown | both on scout route and army march | | page | |
| turns correct | arrival within 0 turns of said, on real maps | | wasm sample of marches | build-2: built route has no before-trail figure |

### D7

> The play is saved under the piece's spec folder, with screenshots, for the next page play to compare.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| saves, logs, PNGs present | 2 games, pick/25s/end PNGs | | ls; live.mjs load | |

### D8

> The session presses only what a player can press, through `game.ui` and `page.press`. A debug control is allowed where a player has its equivalent on the page. `inspect` explains a failure; it is never the evidence for a pass.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| only player presses | 0 act/eval orders, 0 inspect as evidence | | read the live.jsonl | |

### AC1

> In a 100-turn page play on small 61288 and on a herds map, each lever the page offers shows a result there. In M5's play check (`relay/retro/m5/play.md`), the gift gave 0.0 all game, the store sat near 50, and the army, scout and guard levers showed no result.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| each lever shows a result in the 100-turn plays | all levers in levers.md, checked against logs | | read logs; load saves | build-3: Raise at settlement, Pillage, scout Move unproved |

### AC2

> A gift that reaches nobody names, on the page, the nearest market where clans that aren't the civ's trade.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| page Gift row names hex, steps, clans | on 2 real maps | | live.mjs | |

### AC3

> The page says what spent the store this turn, and its alerts are only the led civ's trouble or a rival's gain from its land.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| page rows sum to change | 0 error over 0.1 | | live.mjs + inspect | |
| alerts only own | 0 other | | as D3 | |

### AC4

> Orders a player gives per hundred turns, and levers pulled more than once, rise against that check and the page play in #338 (decisions).

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| small 61288 Gold: > 57.4 orders/100, > 4 levers repeated | | | play/count.py, judge | |
| small 2 Red: > 101.0 and > 3 | | | later play step; my general game if on it | the spec leaves small 2 to the play step |

### AC5

> Each fix has a page script, and the play is saved under the spec folder with screenshots.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| each fix has a script that passes | all.mjs passes; canvas fixes 1–12 mapped | | node www/play/all.mjs | |
| play saved | as D7 | | | |
