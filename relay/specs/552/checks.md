# #552 checks

Games are played through `www/play/live.mjs`. "Both games" are build-3's: small 61288 led as Gold and medium 9 led as
Red, 100 turns past the pick, saved in `relay/specs/552/play/`. The crew's play step plays a third there, small 2 led as Red. Scripts are in `engine/www/play/`.

## Goal

Every lever a player pulls on the page shows a result. The gift reaches clans at every market the civ has a store at, and when it reaches nobody it says where it could. The view says what spends the store. The alerts are the led civ's own. A session plays the page in Chrome for 100 turns, on small 61288 and on a map chosen for herds, and fixes the worst of what a player meets there.

- **Step:** build-3, on build-1 and build-2.
- **Page:** both games, with `play/levers.md` and the faults found and fixed in `canvas.md`.
- **Support:** the scripts under each line below; `node www/play/all.mjs`.
- **Met:** AC1 to AC5 are met. Not met: any lever in either game leaves a player unable to say what it did.

## AC1

In a 100-turn page play on small 61288 and on a herds map, each lever the page offers shows a result there. In M5's play check (`relay/retro/m5/play.md`), the gift gave 0.0 all game, the store sat near 50, and the army, scout and guard levers showed no result.

- **Step:** build-3.
- **Page:** `play/levers.md`: a row for each lever on each map: the turn it was pulled, what the page showed, and a screenshot or the line in the `.live.jsonl`. The levers are Raise… (warriors, archers, horsemen, a scout; at the capital, at a settlement, into an army), Gift, Keep, Claim, Unclaim, Signpost… and its removal; an army's Move to…, Stop, Paint and Unpaint (the guard), Undeploy, Forage, Pillage, Resupply, Auto-forage, Auto-supply, Pack animals, Disband; a scout's Move to…, Route from…, Route to…, Clear route, Disband.
- **Support:** `buttons.mjs` presses each button staged; `results.mjs` holds the results build-2 adds.
- **Met:** each row names a change on the page the lever caused, or the greyed button's reason and what would let it act. A lever one map never let act is pressed on the other, and the row says so; one that neither let act is named as unproved in play, with its staged script beside it, for the review to weigh. Not met: a lever live and pressed with nothing shown, or a row with `inspect` as its evidence.

## AC2

A gift that reaches nobody names, on the page, the nearest market where clans that aren't the civ's trade.

- **Step:** build-1 (the engine), build-2 (the page).
- **Page:** `gift.mjs`: on a stage whose led civ has no visitor, the civ's Gift row names the market by its hex, the steps and the store they run from, and the clans there; clicking the map there selects that festival. Also seen on medium 9 as Red at the pick, where the market is at (18, -7), 4 steps from the capital, with 2 clans.
- **Support:** `core/tests/gifts.rs`: the nearest of two markets is named from a settlement nearer than the capital; no such market says so (on the eight maps, every turn for 100, there is one). The text view gives the same words.
- **Met:** the row itself names it, without the tooltip. Not met: only `reaches no clan`.

## AC3

The page says what spent the store this turn, and its alerts are only the led civ's trouble or a rival's gain from its land.

- **Step:** build-1, build-2; seen over 100 turns in build-3.
- **Page:** `store.mjs`: after a turn that levied, gave, fed an army, raised and spoiled, the rows name each amount and their sum is the store's change. Every alert of both games is read against `build-1.md`'s table.
- **Support:** `core/tests/ledger.rs`: before + the ledger = after, good by good, for every store on small 2 over 60 turns. `core/tests/alerts.rs`: each row of the table. `play/alerts.md`: the alerts of both games by kind.
- **Met:** the amounts add up to the store's change, and no alert in either game is a rival's gain elsewhere or the led civ's own gain. Not met: food leaves with no line, or one such alert.

## AC4

Orders a player gives per hundred turns, and levers pulled more than once, rise against that check and the page play in #338 (decisions).

- **Step:** build-3 for its two games; the crew's play step for small 2 as Red, the map and civ of M5's check and of #338's play step.
- **Page:** the logs of the three saved games.
- **Support:** `play/decisions.md`: turns, orders by kind, orders per 100, the same without claims, and levers pulled more than once, beside `probe.md`'s baselines, counted as `sansfiat judge`'s `player orders` line counts, by its kinds. The play step's row is added by it or by the review.
- **Met:** each game passes both figures of its own map and civ: small 61288 as Gold, more than 57.4 orders per 100 and more than 4 levers repeated; small 2 as Red, more than M5's 16.4 and 2 and more than #338's 101.0 and 3. Medium 9 has no earlier play, so it passes M5's 16.4 and 2. Each order has its reason in the notes. Not met: any of these at or below, or reached by orders the notes give no reason for. A game that passes one baseline and not the other is `partly`, said plainly. The rate without claims explains a figure and never replaces it.

## AC5

Each fix has a page script, and the play is saved under the spec folder with screenshots.

- **Step:** build-2 and build-3.
- **Page:** `node www/play/all.mjs` passes with `gift.mjs`, `store.mjs`, `raise.mjs`, `results.mjs`, `alerts.mjs` and one for each fix of build-3.
- **Support:** `canvas.md` maps each fix to its script; `play/` holds each game's save, `.live.jsonl`, notes and PNGs.
- **Met:** every fix is named with a script that fails without it. Not met: a fix with no script, or a save that doesn't load.

## D1

A civ gives at every market where it has a store, now that a settlement's store is an actor. A gift that reaches nobody names the nearest market where clans that aren't the civ's trade.

- **Step:** build-1, build-2.
- **Page:** `gift.mjs`: a led civ with visitors at its capital and at a settlement; a turn ends and the Gift row gives what each place gave; both visiting clans' panels say they received a gift and lean to the civ.
- **Support:** a stage test, `gift-at-a-settlement.json`; `core/tests/gifts.rs` on the split, the passing on and conservation; `gifts.md`, from `probe/reach.rs`: the turns with a clan to reach and the food given, on eight maps, before and after.
- **Met:** a settlement's store pays its visitors, and on small 61288 and small 2 the food Red gives on the AI rises (the prototype: 0.03 to 0.21 a turn, and 0.00 to 0.46). The turns with a clan to reach may fall, since a clan given to joins. Not met: only the capital gives.

## D2

A store feeds its civ's units before it gives, and the view says what spent the store this turn.

- **Step:** build-1, build-2.
- **Page:** `store.mjs`: Keep at 0, a gift of 10 and a hungry army on a store with less than both; after the turn the army is fed and the gift gave only the rest, and the rows show it.
- **Support:** `core/tests/gifts.rs`, at a capital and at a settlement; `core/tests/ledger.rs`; the text view's store lines.
- **Met:** the army eats and the gift takes what is left. Not met: an army goes hungry for food its store gave away: the store ends the turn with less than the army was short of, and its line could have carried it. An army that starves because it marched, or because its line carries too little, while its store still holds food, is not this fault.

## D3

An alert is the led civ's own trouble, or a rival's gain from its land. A rival's clan joining elsewhere goes to the feed.

- **Step:** build-1; the script in build-2.
- **Page:** `alerts.mjs`: staged, a rival's army wins a clan far off and one on the led civ's land in the same game: the feed has both, the alert box has the second alone.
- **Support:** `core/tests/alerts.rs`; `play/alerts.md`.
- **Met:** as the page says. Not met: the box holds the far one, or misses the near one.

## D4

The feed says "founds" when a daughter founds a settlement, and "settles" only for the way of life.

- **Step:** build-1.
- **Page:** `settle.mjs`: the founding line reads `founds`, names the clan and its mother, and no line about it says `settles`.
- **Support:** `core/tests/events.rs`; no other `settle` as a verb for coming to live in the page's or the view's words, tooltips and notes included.
- **Met:** both words are used as the line says. Not met: either crosses over.

## D5

A raise shows the strength obsidian adds. The fill order shows greyed, with the reason, when the store holds no salt.

- **Step:** build-1 (the numbers), build-2 (the page).
- **Page:** `raise.mjs`: a capital with obsidian for one of two warriors: before Go the count shows the attack and defence they add and obsidian's part; after Go the army's Attack is that number. An army whose store holds no salt has a greyed Pay row that reads `none` with the reason; with salt, and a market in reach that trades it, it says what it would be paid.
- **Support:** `core/tests/goods.rs`: the preview equals `fight::might` after the raise. The Fill order is gone since #356 (`spec.md`, decision 1).
- **Met:** the preview and the army agree, and the Pay row gives the reason. Not met: the strength shows only after the raise, or salt's absence says nothing.

## D6

A march along a scout's route says its turns as well as its days.

- **Step:** build-2.
- **Page:** `scout.mjs`: the scout's Known route and Possible route give days and turns; `army.mjs`: an army marching the built route gives both, and arrives in the turns it said.
- **Support:** `turns` in the view comes from `units::turns`, as the march does.
- **Met:** both numbers, and the arrival matches. Not met: days alone, or an arrival off by a turn.

## D7

The play is saved under the piece's spec folder, with screenshots, for the next page play to compare.

- **Step:** build-3.
- **Page:** `live.mjs load` opens both saves on the branch's build.
- **Support:** in `play/`, for each game: `<map>.json`, `<map>.live.jsonl`, `<map>.notes.md`, and PNGs at the pick, about every 25 turns and at the end; `decisions.md` in a table the next play can add a column to.
- **Met:** all are there and both saves load. Not met: a file missing.

## D8

The session presses only what a player can press, through `game.ui` and `page.press`. A debug control is allowed where a player has its equivalent on the page. `inspect` explains a failure; it is never the evidence for a pass.

- **Step:** build-3.
- **Page:** the commands in both `.live.jsonl` files.
- **Support:** a count of commands by kind in `play/levers.md`.
- **Met:** the world changed only by `press`, `button`, `stepper`, `click`, `right`, `drag`, `key`, `end`, `lead`; `inspect` appears only beside a failure and in no row's evidence. Not met: an `act` or an `eval` that orders, or an `inspect` cited for a pass.
