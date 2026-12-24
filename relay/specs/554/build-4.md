# #554 build-4 (kiln): the no-trade control and the readings

Add the no-trade control to `sweep --judge`, run it once, and write down what it says. Tune nothing. A missed bound is a finding: report it as it reads.

## What to build

1. **`core/src/judge_trade.rs`**: the trade group gains, from the pick to +200:
   - rows that sold a ware, and of those the rows that sold some last traded at another market, at +200 and over the turns; the same by amount (`Cleared`'s crossing, from build-1);
   - clans trading on a route and traders (`trading::trader`), a mean turn and at +200; routes started, cut, and the median turns one lasted.
   `relay/specs/554/trade.rs` counts the first: match it.
2. **`cli/src/sweep_routes.rs`**, on the pattern of `sweep_beer.rs`: each map also run with `Config.trade` off. `routes_vs_control` holds, per map and in total, each number above beside the control's, with: mean steps from source at +200 for salt and obsidian, civ stores holding either, armies carrying obsidian, army-turns fed at a foreign market, clans joined, starving clan-turns, people and capitals fallen. The text prints each beside its control, with no verdict. `sweep_trade.rs` stays the exchange-off control.
3. A test that the group counts what a small staged world holds, and that a map run twice gives the same group. `engine/AGENTS.md` names the control, within its 8 KB.

## The runs

Build first. Start the long one in the background and wait for it with one call (`timeout 590 tail --pid=PID -f /dev/null`, again if it hasn't ended):

- `engine/target/release/sansfiat sweep --judge --json > /tmp/judge.json`, once, with a timeout of 20 minutes.

When it has ended, so they don't share its cores, `trade.rs off on` three times: the seven maps, `SMALL=24` (20 to 43) and `FROM=60 SMALL=24` (60 to 83, which no step tuned on).

Write `relay/specs/554/judge.md`:

- each bound of AC3 in `checks.md`, its reading and whether it holds, on the seven maps, on 20 to 43 and on 60 to 83;
- AC3's figures for main beside today's: civ stores holding salt or obsidian, armies carrying obsidian, army-turns fed at a foreign market;
- clans trading, traders, routes cut, and the per-map table beside the control;
- the general scores beside the control's: Standing, lead changes, swings, land and clans changing hands, starving; panics and digest mismatches;
- anything that moved against the piece, plainly.

`engine/check.sh` passes: run it after the readings, in the background, and wait with one call.

**Yours from `checks.md`** (you measure; build-3 made it hold):

- AC3: In the sweep, against the control with trade off, goods are found further from their source at +200, and a larger share of trades cross from one market to another (motion). On main, 2 civ stores hold salt or obsidian, 7 armies carry obsidian, and 21 army-turns in 1,400 are fed at a foreign market.

Commit as `#554 build-4: the trade control and the readings`.
