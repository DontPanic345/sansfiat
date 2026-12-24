# #554 build-3 (glaze): what a route is worth

The rule runs, the page shows it, and AC3's direction holds at the starting numbers. Tune what a route is worth until trade is worth watching and costs the world little. You may change the rule and the page.
Read `probe.md`, `clay.md` and `page.md` first.

## What to work on

1. **Starving.** The sketch raises starving clan-turns by about 0.45 of a point on 24 small maps and 1.1 on the seven retro ones. A clan that trades should eat better for it. Find who starves: the trader, those it buys from, or a clan whose days went to a route that didn't pay. Aim for no more than 0.3 over the control on the 24. If trade can't do that, say why and what it costs.
2. **Dropping routes.** On small 2 the sketch starts 664 routes in 200 turns, most lasting under ten. A route on the map should mean something: aim for a median life of ten turns or more.
3. **Traders.** No clan in the sketch gives more than 0.40 of its days. See whether one with a good place, between a salt pan and markets with none, or with a herd to carry, can live by trade in an ordinary game. Don't force it: the rule is that days go where they return most. Write down the count.
4. **Leaning.** build-1 made a trader lean to the civ whose market it trades at, which nobody has measured. Check that no civ gathers clans from across the map by it.
5. **Feel.** Lead Blue on small 2 for sixty turns with `live.mjs`. Do routes tell you anything? Can you cut a rival's, and does it hurt them? Do the moving goods read at the zoom you play at? Change what doesn't work.

The numbers are `TRADE` in `core/src/data/trading.rs`. The harness is `relay/specs/554/trade.rs`: the seven maps in about 20 s, `SMALL=24` in about 35 s. It takes no sweep. One game's figures are noise: of settings that differ little, starving reads half a point apart on the seven maps, so choose by the 24 (seeds 20 to 43). **Don't run seeds 60 to 83**: build-4 and the review keep them unseen.

## What proves it

- AC3's bounds in `checks.md`, on the seven maps and on 20 to 43.
- `relay/specs/554/glaze.md`: the settings tried, with a bold row for the one you chose and why; the five points above; the game you led.
- `sansfiat bench --size large 8 --after 50` still at most 5% over `263a1d2`, if you changed what a turn weighs.
- The tests, stage tests and `trade.mjs` moved by a new number are retuned, not loosened. `engine/check.sh` passes: background it, wait with one call. `SAVE_VERSION` and its pins move once.

**Yours from `checks.md`**:

- AC3: In the sweep, against the control with trade off, goods are found further from their source at +200, and a larger share of trades cross from one market to another (motion). On main, 2 civ stores hold salt or obsidian, 7 armies carry obsidian, and 21 army-turns in 1,400 are fed at a foreign market.
- D2: Trading is a row in the jobs table. Its share follows what the route returns a day, like any job.

Commit as `#554 build-3: what a route is worth`.
