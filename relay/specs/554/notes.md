# #554 notes

## spec → builders
- The sketch's `k("NAME", default)` reads `SK="NAME=value"` from the environment. The start is `SK="LEARN=5 REST=10"`; every other default is the start's.
- Set the control before world creation. Cloning a trade-on pick and clearing routes later diverges from main (spec-review.md).
- `Config` is built field by field in `cli/src/retro.rs`; `Market` in `markets::raise` and `stage::open_market`.
- `sketch-gap.rs` prints each market's ware prices and its neighbours' distances on main: it needs no diff.
- Main's `bench` reads 19.8 ms a turn here; `probe.md` has the sketch's.

## build-2 → builders
- Readings and what the page reads are in `job.md`. Churn and hunger are the glaze's first questions.
- `engine/AGENTS.md` has 34 bytes spare.

## build-3 → builders
- **For build-5:** at turn 285 clan 292 sells 1.63 salt at festival 34 for about 0.02 food and reads −1.7 food for the trip, after expecting 5.2 (page/readings.json): the estimate and the clearing are far apart.
- **For the glaze:** overview routes and marks are thin on a whole small map; a cut's cross is drawn under clans and places, as a line's is; a trader's panel scrolls.
- The panels read trade from `Sim.inspect` for the selection (`rows`, `worked`, `trader`, `tradeShare`), so the view carries nothing new.
- On the cut stages led as Blue (lead 1), Blue falls at turn 2, so trade.mjs claims before the first turn.
- `route_end` is the last route lost: a later end that isn't a cut takes the last cut off the panel.

## build-5 → review
- Readings, alternatives and turn cost are in `glaze.md`; the replay is `page.md`. Four of the seven sweep maps were used in tuning (small 2, 3, 6, 9).
- `cargo build -p engine --example X -p sansfiat` builds only the example: build the binary on its own before comparing digests or a bench.
- What is left of the turn cost is `trading::near`, one search a festival a turn, and the clearing's repeat rounds (`clear_within`).

## Review → milestone fixes

- QA’s trace-sized offers and empty departures remain reproducible after the job-share fix. On medium 9, `review/prices.txt` records 241 empty offers in 1,856 paid trips. Obsidian clears outside 0.01–100 on 671 market-turns with trading and five with it off. Investigate the capacity-constrained clearing and the balance a clan can actually load after household keeping, levy and the earlier market. A change to what the panel rounds would leave both causes intact.
- The route search shares paths by festival and allegiance. Its price prefilter still scans all markets per eligible clan and the gift distribution searches its market’s rows once per recipient. Profile these on the larger maps before changing the reach of a route or how often clans can choose.
