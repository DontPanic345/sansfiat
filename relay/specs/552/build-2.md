# #552 build-2 (easel): the page

You make each lever on the page say what it did. The engine side is build-1's; its summary and `notes.md` say what it named
things. `probe.md` has the table of faults you fix. Work in `engine/www/`; build the wasm with `./build-web.sh`.
Read `panels.js`, `panels-army.js`, `panels-land.js`, `panels-clan.js`, `panel.js`, `screens/orders.js`, `screens/play.js`,
`play-stage.mjs` and two scripts of `play/`.

`screens/play.js` is 780 lines: the tooltip (`showTip` to `placeTip`) moves to a new `screens/tip.js`, where the new tooltip lines go.
The store and gift rows go in a new `panels-store.js`, which the civ and the settlement both use.
The rows below are what to say. How they are laid out, and shorter words that say the same, are yours: look at a screenshot
at laptop, wide and phone (`open`'s `size` in `play.mjs`) and keep each readable.

## 1. The civ and its stores

- **Gift**: last turn and now are told apart. `3.0 a turn, last turn gave 3.0: 2.0 at the capital, 1.0 at (3, 4) - now reaches 3
  clans`. With nobody to reach: `reaches no clan: the nearest market where others trade is at (3, 4), 6 steps from your capital: 4
  clans`. The text is in the row, not only in the tooltip.
- **Came in** and **Spent**, for the civ and for a settlement, from the ledger, food only, largest first, amounts under 0.05
  left out: `levy 8.0 - market 0.4` and `spoiled 5.3 - scout 2.0 - army 1.0 - gift 0`. The Store row gives its change.
  `kept - posted` goes, since these say it. The Salt and Obsidian rows' tooltips say what used them last turn.
- **Keep**: the row says what it holds back: `10: gifts and the market take only what the store holds past it`.

## 2. An army

- **Attack** and **Defence** from the view's `attack` and `defence`; the page's own sum (`strengthOf`) goes.
- **Raise...**: beside Go, `adds 2.0 attack, 2.0 defence; obsidian arms 1: 0.25 of it`, from `Sim.raiseAdds`, updated with the
  count and the kind. It holds at the capital, at a settlement and into an army.
- **Pay**: what its civ pays it, or a greyed `none` with the view's reason in the row: it stands for D5's fill order.
- **Cut off**: the line says what comes next: `Cut off: its line brings 0.8 of the 1.0 it eats; its pack lasts 2 turns, and its
  nearest store is 2 turns' march`.
- **Move here** (the tile tooltip) and `Marching to`: days and turns. For an army the tooltip adds what its line would
  carry there against what it eats (`Sim.lineFrom`) and the turns its pack lasts.
- **Forage, Resupply, the switches**: after the turn, a row says what came in: `last turn: foraged 0.5, its line brought 0.8`.
  If the view lacks the numbers, add them as derived fields.
- **Pack animals** on with none led: the row says why: no animals in the store, or a line that can't carry a turn's food
  (`pack::load`).
- **Paint** when the zone can take no tile more: greyed, `2 warriors hold at most 2 tiles: raise more to hold more`.

## 3. A scout, a signpost, the feed

- **Known route** and **Possible route**: days and turns. A built route's line says what it saves: its days now, against the days
  before the trail, where the engine can give it; else the days and turns now.
- **Signpost...** armed: a tile's tooltip gives what it would feed a daughter (`settle`'s worth, as the panel shows it after) or
  the engine's refusal. An armed click that is refused stays armed, and the refusal shows in the panel beside its hint.
- `settle` as a verb for coming to live goes from the page's words: the Signpost and Founded tooltips in `panels-land.js`.
- The alert box holds what build-1 flags; nothing on the page adds to it.

## 4. The scripts (`www/play/`), each staged through `../play-stage.mjs`, each failing on main

| Script | Holds |
|---|---|
| `gift.mjs` | gifts at a capital and a settlement; the named market with nobody to reach |
| `store.mjs` | Came in and Spent add up to the store's change; the army fed before the gift |
| `raise.mjs` | the preview equals the army's Attack after Go; the Pay row, with salt and without |
| `alerts.mjs` | a rival's far win in the feed alone, its win on the led civ's land in the box |
| `results.mjs` | the results of section 2 and the signpost's worth |

`scout.mjs` and `army.mjs` gain the turns; the arrival is checked by ending them. `check.mjs` pins some labels: update them.
Press through `page.press`, `page.click`, `page.command` and `page.stepper`, as a player does.
Run `node www/play/all.mjs` and `engine/check.sh` once each before you finish, in the background.
Save the three sizes of the civ's, an army's and a settlement's panel in `relay/specs/552/page/` and look at them.

Done is: every row above on the page, the scripts green, `all.mjs` green, the screenshots saved.
Leave the panel's button row where it is unless the fix is plain: build-3 judges the panel as a whole.

## The lines you own (from `checks.md`)

### AC2

A gift that reaches nobody names, on the page, the nearest market where clans that aren't the civ's trade.

- **Step:** build-1 (the engine), build-2 (the page).
- **Page:** `gift.mjs`: on a stage whose led civ has no visitor, the civ's Gift row names the market by its hex, the steps and the store they run from, and the clans there; clicking the map there selects that festival. Also seen on medium 9 as Red at the pick, where the market is at (18, -7), 4 steps from the capital, with 2 clans.
- **Support:** `core/tests/gifts.rs`: the nearest of two markets is named from a settlement nearer than the capital; no such market says so (on the eight maps, every turn for 100, there is one). The text view gives the same words.
- **Met:** the row itself names it, without the tooltip. Not met: only `reaches no clan`.

### AC3

The page says what spent the store this turn, and its alerts are only the led civ's trouble or a rival's gain from its land.

- **Step:** build-1, build-2; seen over 100 turns in build-3.
- **Page:** `store.mjs`: after a turn that levied, gave, fed an army, raised and spoiled, the rows name each amount and their sum is the store's change. Every alert of both games is read against `build-1.md`'s table.
- **Support:** `core/tests/ledger.rs`: before + the ledger = after, good by good, for every store on small 2 over 60 turns. `core/tests/alerts.rs`: each row of the table. `play/alerts.md`: the alerts of both games by kind.
- **Met:** the amounts add up to the store's change, and no alert in either game is a rival's gain elsewhere or the led civ's own gain. Not met: food leaves with no line, or one such alert.

### AC5

Each fix has a page script, and the play is saved under the spec folder with screenshots.

- **Step:** build-2 and build-3.
- **Page:** `node www/play/all.mjs` passes with `gift.mjs`, `store.mjs`, `raise.mjs`, `results.mjs`, `alerts.mjs` and one for each fix of build-3.
- **Support:** `canvas.md` maps each fix to its script; `play/` holds each game's save, `.live.jsonl`, notes and PNGs.
- **Met:** every fix is named with a script that fails without it. Not met: a fix with no script, or a save that doesn't load.

### D1

A civ gives at every market where it has a store, now that a settlement's store is an actor. A gift that reaches nobody names the nearest market where clans that aren't the civ's trade.

- **Step:** build-1, build-2.
- **Page:** `gift.mjs`: a led civ with visitors at its capital and at a settlement; a turn ends and the Gift row gives what each place gave; both visiting clans' panels say they received a gift and lean to the civ.
- **Support:** a stage test, `gift-at-a-settlement.json`; `core/tests/gifts.rs` on the split, the passing on and conservation; `gifts.md`, from `probe/reach.rs`: the turns with a clan to reach and the food given, on eight maps, before and after.
- **Met:** a settlement's store pays its visitors, and on small 61288 and small 2 the food Red gives on the AI rises (the prototype: 0.03 to 0.21 a turn, and 0.00 to 0.46). The turns with a clan to reach may fall, since a clan given to joins. Not met: only the capital gives.

### D2

A store feeds its civ's units before it gives, and the view says what spent the store this turn.

- **Step:** build-1, build-2.
- **Page:** `store.mjs`: Keep at 0, a gift of 10 and a hungry army on a store with less than both; after the turn the army is fed and the gift gave only the rest, and the rows show it.
- **Support:** `core/tests/gifts.rs`, at a capital and at a settlement; `core/tests/ledger.rs`; the text view's store lines.
- **Met:** the army eats and the gift takes what is left. Not met: an army goes hungry for food its store gave away: the store ends the turn with less than the army was short of, and its line could have carried it. An army that starves because it marched, or because its line carries too little, while its store still holds food, is not this fault.

### D3

An alert is the led civ's own trouble, or a rival's gain from its land. A rival's clan joining elsewhere goes to the feed.

- **Step:** build-1; the script in build-2.
- **Page:** `alerts.mjs`: staged, a rival's army wins a clan far off and one on the led civ's land in the same game: the feed has both, the alert box has the second alone.
- **Support:** `core/tests/alerts.rs`; `play/alerts.md`.
- **Met:** as the page says. Not met: the box holds the far one, or misses the near one.

### D5

A raise shows the strength obsidian adds. The fill order shows greyed, with the reason, when the store holds no salt.

- **Step:** build-1 (the numbers), build-2 (the page).
- **Page:** `raise.mjs`: a capital with obsidian for one of two warriors: before Go the count shows the attack and defence they add and obsidian's part; after Go the army's Attack is that number. An army whose store holds no salt has a greyed Pay row that reads `none` with the reason; with salt, and a market in reach that trades it, it says what it would be paid.
- **Support:** `core/tests/goods.rs`: the preview equals `fight::might` after the raise. The Fill order is gone since #356 (`spec.md`, decision 1).
- **Met:** the preview and the army agree, and the Pay row gives the reason. Not met: the strength shows only after the raise, or salt's absence says nothing.

### D6

A march along a scout's route says its turns as well as its days.

- **Step:** build-2.
- **Page:** `scout.mjs`: the scout's Known route and Possible route give days and turns; `army.mjs`: an army marching the built route gives both, and arrives in the turns it said.
- **Support:** `turns` in the view comes from `units::turns`, as the march does.
- **Met:** both numbers, and the arrival matches. Not met: days alone, or an arrival off by a turn.
