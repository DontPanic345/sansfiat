# #554 build-2 (kiln): trade on the page

Show trading routes, the goods on them and what cuts them, on the page and in the text view. build-1 made the rule (`core/src/trading.rs`); read its result and `clay.md`.
Keep its shape. Where it doesn't hold, make the smallest fix that works and record it as a decision. Change no number: one that looks wrong is a line in `notes.md` for build-3.

## The view

A clan row gets `trading`: `{market, path, share, days, out, back, returned, trader}`, or null, `path` running from its festival's tile to the far market's; and `cut`: `{market, path, at, by, turn}`, or null.
A market row gets `traders_far`, the clans that trade there from another festival. New code goes in `web/src/stores.rs`: `lib.rs` is 553 lines. `rules()` gets the numbers the tooltips quote.

## The page

1. **The flow layer** (`www/map/layers/flow.js`, which today draws a picked good's chains and still does):
   - every trading route, thin and faint, from market to market;
   - the selected clan's, or those of the selected market, bright;
   - goods moving along the bright ones: small marks in the good's colour, one side of the line going out and the other coming back. The most of a load in food is one food colour. More marks for more goods, a few at most.
   - A route cut in the last ten turns: its old path dashed, with the cross `layers/lines.js` draws at the barred tile.
   The marks need a clock: the page draws on demand today (`map/view.js`, `redraw`). Run frames only while a bright route is on screen, draw the marks over the cached map rather than redrawing it, and stop when nothing is selected or the page is hidden. With the reader's reduced motion set, the marks stand still. `window.game` offers a way to hold the clock at a time, so a shot is the same twice.
2. **A clan's panel** (`panels-clan.js`): a **Trades** row, only when it trades or was just cut: "to festival 291 · 3.1 salt out · 2.7 food back · 20% of its days". The tooltip gives the route's days and what it has returned a turn. Cut: "cut: Blue's land at (q, r) lies across its route to 291". A trader's "Lives by" is "trading: a trader".
3. **A festival's panel**: a **Traders** row: the clans that come from another market.
4. **The feed**: `RouteCut`, as `LineCut` is worded and shown. A click centres on the barred tile.
5. The legend names the route and the moving goods.

## The text view

A clan's line says what it trades and where, or what cut it. `view_clans.rs`; the view at the pick stays under its 90 lines (`cli/tests/play.rs`).

## Proof

- **`www/play/trade.mjs`**, in `all.mjs`, on a stage with build-1's spec fields: a clan takes up a route; its Trades row and `inspect` agree; the flow layer draws from one market's tile to the other's; the marks are elsewhere half a second later; the led civ claims the only way across, through the page's own claim control, and the next turn the cross, the row and the feed say so; a clan at a full share reads "Trader" and reaps nothing.
- `pan.mjs` still passes, with a route selected too. `check.mjs` covers the new rows.
- **Small 2** with `live.mjs`: the Page lines of AC1, AC2, D1 and D4 in `checks.md`. `who.rs` finds the clans and turns. Write what you saw in `relay/specs/554/page.md`, with shots at laptop and phone in `page/`: a trading clan selected (two, half a second apart), its festival, a cut, and the whole map with nothing selected. Look at each. If the faint routes make the whole map harder to read, thin them.
- `engine/check.sh` passes: background it and wait with one call. `engine/AGENTS.md` stays within 8 KB.

**Yours from `checks.md`**:

- AC1: On the page, the flow layer draws a trading clan's route between two markets, and goods move along it.
- AC2: On the page and in a stage test, a rival's land across a route cuts it, and trading makes no goods.

Commit as `#554 build-2: trade on the page`.
