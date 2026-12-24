# #554 checks

Page checks run on small 2: `live.mjs start "?size=small&seed=2&run=1"`, no civ led for AC1, `lead Blue` for AC2. IDs and turns are the sketch's (`probe.md`): the finished rule will move them.
Find the real ones with `who.rs`, record them, and make the same observation. Readings are in `judge.md`.

## Goal

A clan's days split into named jobs, and trading is one of them: a route between two markets that carries the clan's spare wares out and what it values more back, and produces nothing. A clan that trades with all its people is a trader. A rival's land across its route cuts it, as it cuts a line.

- **Step:** build-1 makes the rule, build-2 the page, build-3 what a route is worth.
- **Page:** AC1 and AC2, each in a game nobody staged. The trader: `www/play/trade.mjs`'s stage, where a clan at a full share reads "Trader".
- **Support:** `core/tests/trading.rs`; `judge.md`'s count of clans trading, and of traders.
- **Met:** a clan takes a route up by itself, its wares go out and what comes back feeds it, and rival land stops it. A clan at a full share is named a trader and reaps nothing. Not met: any of it needs a stage except the trader; the count of traders in play is written down whatever it is.

## AC1

On the page, the flow layer draws a trading clan's route between two markets, and goods move along it.

- **Step:** build-2, on build-1's rule.
- **Page:** end turns until a clan trades (sketch: clan 278, +9). Select it: the flow layer draws the route from festival 273 to 291, and marks move along it, salt out and food back. Take two shots half a second apart: the marks have moved. Its Trades row says the market, what went out, what came back, and the share. `game.inspect` agrees on every number. Select nothing: every route still shows, fainter.
- **Support:** `www/play/trade.mjs`. Over the next turns the row, the map and `inspect` change together, and the clan's fed share is higher than in the same game with trade off (sketch: 0.89 to 1.12).
- **Met:** the drawn route ends on two markets' tiles, its marks move, and what they show is what the clan traded that turn. Not met: the line runs from the clan's home, stands still, or shows goods it didn't carry.

## AC2

On the page and in a stage test, a rival's land across a route cuts it, and trading makes no goods.

- **Step:** build-1 for the stage tests, build-2 for the page.
- **Page:** in small 2, find a cut (sketch: clan 134 at +30, by Blue's land at tile 381; seven in 200 turns). The feed names the clan and whose land. The map shows the route with a cross on that tile. The clan's Trades row says it is cut and it sends nothing. Then leading Blue: claim a tile a rival's clan trades across, end the turn, and see that route cut or go round. For no goods made: `inspect` the clan and both markets' clearings at one turn; what it brought back was given by rows there.
- **Support:** stage tests `rival-land-cuts-a-route` (a way with no way round; the same stage without the claim keeps trading) and `trading-makes-no-goods` (a clan at a full share harvests and digs nothing). `core/tests/trading.rs`: over a `trade` step each good summed over every store is unchanged, but for beer drunk.
- **Met:** the same tile that shows a rival's land shows the cross, and trade stops that turn. Not met: it goes on trading, or stops with no word why.

## AC3

In the sweep, against the control with trade off, goods are found further from their source at +200, and a larger share of trades cross from one market to another (motion). On main, 2 civ stores hold salt or obsidian, 7 armies carry obsidian, and 21 army-turns in 1,400 are fed at a foreign market.

- **Step:** build-3 makes it hold; build-4 measures it.
- **Page:** small 2 at +100, no civ led: click the Salt or Obsidian row of a store that holds some: a chain runs through two or more markets.
- **Support:** `judge.md`: mean steps from source at +200 for salt and for obsidian, and the share of ware sales that cross, at +200 and over the turns, beside the control in the same sweep. The same from `trade.rs` on small 20 to 43, and on small 60 to 83, which no step tunes on. Beside them, with no bound: civ stores holding either, armies carrying obsidian, army-turns fed at a foreign market.
- **Met:** on the seven maps, on 20 to 43 and on 60 to 83: the crossing share is larger than the control's both at +200 and over the turns, and the mean of salt's and obsidian's steps is further out; on each set of 24, salt and obsidian are each further out too. (On seven maps obsidian alone is noise: neighbouring settings read 3.05 to 3.94 against 3.11.) Not met: any of these is at or under its control.

## D1

The clearing builds every row one way: one row per owner, with what it brought, what it kept and its worth. A clan is listed in every market its routes reach, so a trader sits in two (`relay/retro/m5/architecture.md` §4.3). The clearing moves to its own file.

- **Step:** build-1.
- **Page:** select each of a trading clan's two markets: the one lists it among its clans, the other among its traders.
- **Support:** `markets/clearing.rs` has one row type and one builder; `core/tests/trading.rs` finds a trader's row in both markets. With `Config.trade` off, `run --events-json` is main's on the seven retro maps.
- **Met:** all hold. Not met: an owner's row is built or read by a branch of its own in `clear_at`.

## D2

Trading is a row in the jobs table. Its share follows what the route returns a day, like any job.

- **Step:** build-1, weighed by build-3.
- **Page:** select a trading clan over ten turns: its share rises while the route pays and falls when it doesn't, and its reasons say why (sketch: clan 278, 0.05 to 0.20 from +9 to +12, then down).
- **Support:** `core/tests/trading.rs`: the trade row's days come out of every other row's; better prices at the far market raise the share, equal prices end it.
- **Met:** the share moves with the returns shown beside it. Not met: it holds a share for ten turns on a route that returns nothing.

## D3

A route is cut as a line is, by a rival's land across it.

- **Step:** build-1.
- **Page:** as AC2.
- **Support:** `core/tests/trading.rs`: the route and an army's line of the same civ between the same two tiles take the same path, and the same claim cuts both; its own civ's land and nobody's don't.
- **Met:** `line::may_cross` decides both. Not met: a route crosses ground a line can't.

## D4

A clan's second festival is a trading route. This ends `goods.md`'s #356 clause that clans don't walk to a second festival. The review rewrites that line.

- **Step:** build-1; the review rewrites the line.
- **Page:** the clan's panel shows both: Route to its festival, Trades to the second.
- **Support:** a clan has one `market` and at most one `trading.market`, never the same; `docs/design/goods.md` Decided 4.
- **Met:** nothing but a trading route takes a clan to a second market, and the ledger says so.
