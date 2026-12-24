# #554 probe

A sketch of the whole trading rule on `263a1d2` (`probe.diff`), every civ on the AI, from the pick to +200. To run it: apply the diff in a
detached worktree, copy `sketch-*.rs` to `engine/core/examples/`, `cargo build --release -p engine --examples`, then from `engine/`:

```
SK="LEARN=5 REST=10" target/release/examples/sketch-trade off on        # the seven retro maps, about 20 s; V=1 adds a line a map
SMALL=24 SK="LEARN=5 REST=10" target/release/examples/sketch-trade off on   # small maps 20 to 43, about 35 s
SK="LEARN=5 REST=10" target/release/examples/sketch-who small2          # who trades where, and what cuts it
```

`off` is `Config.trade` off. It was **not** checked against main's output: build-1 does that.

**Columns.** `salt`, `obsidian`: mean steps from a store holding it to its nearest source at +200 (`judge_goods`, a mean of the maps).
`cross`: of the rows that sold a ware, the share that sold some last traded at another market, by its lot's chain, over the 200 turns; `cross200` at +200 alone, which
is a few rows a map, so noisy. `volume`: the same by amount. `trading`: clans on a route, a mean turn, summed over the maps. `starve`: starving clan-turns.

## The 24 small maps (seeds 20 to 43)

| Setting | salt | obsidian | cross | cross200 | volume | trading | starve | people |
|---|---|---|---|---|---|---|---|---|
| off | 3.12 | 2.67 | 3.6% | 1.6% | 4.6% | 0 | 5.23% | 17526 |
| **the start** (LEARN 5, REST 10) | 3.53 | 3.30 | 12.9% | 9.3% | 8.6% | 57 | 5.66% | 17369 |
| notch 0.02, margin 0.01 | 3.64 | 3.41 | 17.7% | 18.5% | 9.3% | 99 | 5.72% | 17441 |

Earlier forms, whose share grew whether or not the loads were full (`FULL=0`):

| Setting | salt | obsidian | cross | cross200 | trading | starve |
|---|---|---|---|---|---|---|
| no rest | 3.66 | 3.14 | 17.5% | 14.8% | 124 | 5.69% |
| never learns | 3.62 | 3.06 | 17.0% | 11.8% | 121 | 5.92% |
| rest 20 | 3.57 | 3.09 | 11.2% | 5.7% | 42 | 5.71% |

## The seven retro maps

| Setting | salt | obsidian | cross | cross200 | trading | starve | people |
|---|---|---|---|---|---|---|---|
| off | 2.99 | 3.11 | 3.9% | 2.4% | 0 | 4.65% | 10862 |
| **the start** | 3.84 | 3.52 | 14.6% | 12.1% | 53 | 5.79% | 10949 |
| the start, `FULL=0` | 3.63 | 3.39 | 14.8% | 10.7% | 50 | 5.93% | 10841 |
| notch 0.02, margin 0.01 | 3.63 | 3.53 | 20.2% | 20.0% | 82 | 5.80% | 10931 |

## What it says

- **AC3's direction held in every setting on the 24 maps**, and for salt and crossing on the seven. Obsidian on the seven went as low as 3.05 in a few settings.
- **Starving rises**: about 0.45 of a point on the 24 maps, 1.1 on the seven. Settings that differ little read 0.5 apart on the seven, so trust the 24. People hold level.
- **A whole walker a year can't be the least a route costs.** The nearest pairs of markets are 16 to 45 labour apart there and back, and a clan has half a unit
  to a few units of ware to send, where a walker carries ten. With at least one walker, clans carried almost nothing and starving went to 6%. So a walk may be made every few years: its cost scales with the load.
- **An estimate is not a return.** Clans that trade on the estimate alone keep routes that bring nothing. What the route brought, at home prices, corrects it.
- **Many markets trade no salt or obsidian at all, beside ones where salt is worth 0.01 of a food.** So a price has to be guessed where a good isn't traded: from what those there want and the food they bring.
- **No clan gives all its days.** The most any gave: 0.40 at the start on small 2, 0.20 on small 9. With `FULL=0`, 0.70.
- **Routes are cut in ordinary play**: seven times on small 2 in 200 turns, twice on small 9.
- **Clans take routes up and drop them often**: 664 starts on small 2 in 200 turns, 496 on small 9, most lasting under ten turns.
- **It costs time**: large 8 past the pick, three alternating runs each: main 19.8 ms a turn, the sketch 26.1 (median 26.2). The sketch clones every clan and weighs its land up to five times.

## Small 2 from the pick (turn 281; Red 453 capital 166, Blue 454 capital 506 market 451, Gold 455 capital 69), no civ led

- **Clan 278**, of no civ, home 739, goes to festival 273. At +9 it takes up a route to 291 (tiles 738, 717, 694, 671, 646, 621), salt out and food back.
  Its share goes 0.05, 0.10, 0.15, 0.20 by +12, when it sends 3.05 salt and brings back 2.7 food. Fed 0.89 before it, 1.12 at +12. It trades 85 of the 200 turns.
- **Clan 461** trades to 451, Blue's market, at +4, joins Gold at +5, and its route is cut: a rival's market.
- **Clan 134**, route 35 to 451, is cut at +30 by Blue's land on tile 381.
