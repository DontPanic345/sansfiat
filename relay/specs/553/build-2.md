# #553 build-2 (easel): the feast on the page

Show beer, brewing and the feast on the page and in the text view, and give the player the lever. build-1 made the rules
(`core/src/beer.rs`); read its result and `stages.md`. Change no rule: a number that looks wrong is build-3's, so leave it a line in `notes.md`.

## The view

`web/src/stores.rs` (not `lib.rs`): a civ row gets `beer` (its gift) and `feasts`, one per market it gives at: `{market, tile, given, clans, feast}`. The engine makes the
rows as `gifts::gift_places` does. A clan row gets `brew`: `{days, beer, grain}` last turn, or null. A market row gets `feast` (0 to 1) and the civ that gives. `rules()` gets the numbers the tooltips quote.

## The page

1. **The civ's panel** (`panels-store.js`, called from `panels.js`):
   - a **Beer** row beside Salt and Obsidian. `wareRows` picks a tooltip by position and calls every later good obsidian: give each good its own words. Beer's says what it is for, that it spoils fast, and what was used and spoiled last turn (`feast` joins `CAUSES`);
   - a **Feast** row after Gift: "4.0 beer a turn, last turn gave 3.9 at the capital · 17 clans drank". With nothing given it says why: no beer in the store, or the gift is 0;
   - buttons **Beer −1** and **Beer +1**, beside the Gift buttons, greyed with a reason at 0 and at the cap.
2. **A settlement's panel**: its Beer row, and what its feast gave.
3. **A clan's panel**: a **Brews** row, only when it brews: "2.9 beer from 2.9 grain · 1.5 days". Its Store tooltip lists beer apart from food.
4. **A festival's panel**: a **Feast** row naming the civ, the beer, how full the cups were, and the days it adds to the walk clans will make.
5. **The map**: a feast's festival is marked so the eye finds it among plain ones: a small jar with foam above the ring, drawn in code in its own layer, `www/map/layers/feasts.js`, stronger with a fuller feast. It
   must read at the default zoom and beside a capital's and a town's mark. Add it to the legend. The flow layer gets a colour for beer, so a click on the Beer row shows the brewers' chains.
6. **The feed**: `FeastHeld` shows as other events do; a click centres on the market. Add it to `sounds.json` if the feed's kinds are listed there.

## The text view

The civ's block gives the beer gift, the beer held and each feast; a clan's line says what it brews; the orders list has `{"type":"setFeast","beer":<0 to 20>}`. The view at the pick has a 90-line bound (`cli/tests/play.rs`) and sits just under it: put these on
existing lines. New code goes in `view_goods.rs`, since `view.rs` is near 500 lines.

## Proof

- **`www/play/feast.mjs`**, in `all.mjs`: a staged game with a brewer and a clan in reach of the capital. `Beer −1` to 0: no feast in the feed, and the clan stays away. `Beer +1`: the feed names the feast, the Feast row says who drank, the map has the mark, and the clan's panel says it walks there. Also the Brews row and the Beer row's tooltip.
- `www/play/buttons.mjs` presses both buttons and checks the gift moved. `check.mjs` covers the rows' data.
- **Small 9, leading Gold**, with `live.mjs`: do the Page lines of AC1, AC2 and D3 in `checks.md`, the hungry clan that keeps its beer among them, and record what you saw, with the turns, in `relay/specs/553/page.md`. Screenshots at laptop and phone go in `page/`: Gold's panel, clan 318's, the festival's, and the map at +1 and +9. Look at each. Run the default game and its control at once, in two `--dir`s.
- `engine/check.sh` passes: background it and wait with one call. Update `engine/AGENTS.md` within its 8 KB.

**Yours from `checks.md`**:

- AC1: On the page, a settled clan with fields brews beer, the store shows it, and it spoils faster than grain and isn't eaten against hunger.
- AC2: On the page, a civ gives beer at a market, the feed names the feast, and clans walk to that market.
- D3: A civ's gift may be beer. Beer given at a market counts for more than its weight in food toward a clan's leaning there. How much more is one number in `data/`.

Commit as `#553 build-2: the feast on the page`.
