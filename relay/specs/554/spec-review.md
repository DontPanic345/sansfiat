# #554 spec-review · What the maps settle

All games use 263a1d2 (#553), native release, and the original sketch settings `SK="LEARN=5 REST=10"`. No production code changes in spec-review. The capped experiment adds only `spec-review-cap.diff` after `probe.diff`. It reduces an offer when the allocation would overload the return trip, and clears again before committing any row. It is a feasibility experiment. It does not settle the production implementation or its cost.

## Same seed, same turn, same control

On small 2, start main and a separate sketch world with trade off **from creation**, watch all three, pick at 281. At +0, +9, +12, +30 and +200 every main field of the serialised world compares equal after projecting the sketch onto main's keys. Main and off both have 33,606 trades over the watch and 181 at +200. This tests old state on one map. The sketch adds fields even with trade off; field projection is weaker than the refactor and final control digests required of build-4.

Switching off only after cloning a pick reached with trade on gives **330,890** ordinary trades and **54** foreign-market army-turns across the seven maps in the capped experiment. Starting off gives **335,053** and **56**, matching the committed #553 judge. Resetting the route on the next go is too late to undo the pick. Construct independent controls.

## What moved, and what the walkers could carry

- In the original sketch on small 2 at +12, clan 278 sends 3.051 salt and gets 2.689 food plus 0.009 unsold salt back. The capacity from days, round trip and load is **0.610 weight**. The allocation weighs **2.565**, including animals at half weight. Its fed ratio is 1.119, against 0.923 on the *same turn* with trade off. The 0.89 reading in probe.md is from an earlier turn.
- The primary market's tile is **758**. The saved path begins with **738**, its first step, and ends at 621. A flow renderer using the path alone drops the first segment.
- With both loads bounded, small 2 still trades. Watch all three at +9 and select clan 134. It spends 7.503 days, 30% on the sketch's scale, on 35 → 114 (350, 381, 413, 445, 444, 475, 505). It offers 1.268 salt and brings home 0.679 food. At +12 it spends 6.253 days (25%) and brings back 0.573 food. These are observations on the experiment. A later builder records the same facts on the finished balance.
- Lots in a store can survive as a trace too small to see. In the capped run at +200, the largest amount in a two-market salt/obsidian lot in a civ or settlement store on small 2 is about 3e−12. The seeded page proof follows a **material resale** from its clearing to the receiving owner. Inspect a clan if the buyer is a clan. A guessed turn and a vestigial store chain give a false pass.

## A land cut with both endpoints still eligible

The original +30 example is Gold's clan 134 losing a route to Blue's capital market 451. That destination itself is barred. The original scanner looks at the previous path after the turn and also counts cases like this. `TURN` clears markets before the AI, claim and allegiance steps. Read the route at decision time and change only the interior claim in the paired game.

**Small 2, lead Gold (455), starting claim intact, otherwise idle.** In the original sketch at +14, Blue's clan 531 trades from 35 to 499. Gold can extend its claim over the interior; the unclaimed branch brings back 0.646 food. On the capped sketch the following shorter replay settles the check.

1. At +41 Blue's clan **509** attends market **236** on tile **544**. It trades to market **258** on **239**. Both endpoints are eligible. The old path after 544 is 514, 483, 451, 418, 386, 355, 325, 295, 266, 239.
2. End the turn without an order. At +42 the same clan trades to the same market and receives **0.5274 food**.
3. Replay +41, preserve Gold's existing claim and add **185, 186, 212, 238, 266, 295, 325** through the claim order. The line rule gives no path within 20 DAY. The first blocked interior on the old outward path is **325**. At +42 the clan is still Blue's and attending 236, 258 is still eligible, and it has no trading route. This establishes the geometry and loss of trade. The sketch has no RouteCut event; build-2 and build-3 must prove the event and the visible cross.

To reproduce: apply probe.diff in a detached worktree at 263a1d2, then spec-review-cap.diff. Copy `spec-review-claim.rs` to `engine/core/examples/review_claim.rs`. From engine run `SK="LEARN=5 REST=10" cargo run --release -p engine --example review_claim -- cap`. The example applies a real Order::Claim and tests the unclaimed branch. Without the cap patch omit the final `cap` argument to exercise the +14 case.

## Motion with the paid return

Seven retro maps, no player, +1 through +200, independently from creation. The numerator counts a seller once when it sells more than 1e−9 of wares with a lot last traded elsewhere. The denominator is the judge's existing trades, including food-only exchanges. Per-good distance is the equal-map mean of the judge's means. These are paired watch readings, not a run of the sweep command.

| Reading | Trade off | Capped sketch |
|---|---:|---:|
| Mean steps to nearest salt source, +200 | 3.007 | 3.937 |
| Mean steps to nearest obsidian source, +200 | 3.193 | 3.570 |
| Crossing seller rows / all trades, watch | 1,439 / 335,053 (0.43%) | 11,269 / 345,355 (3.26%) |
| Crossing seller rows / all trades, +200 | 1 / 1,708 (0.06%) | 35 / 1,762 (1.99%) |
| Starving clan-turns, mean of map percentages | 4.77% | 6.32% |
| Distinct stores holding either good, +200 | 12 | 18 |
| Distinct armies with obsidian in the pack, watch | 6 | 11 |
| Foreign-market army-turns, watch | 56 | 86 |

Across the seven capped games the maximum homeward load/capacity is 1.00000000000005. Both source distances and the share of **all** trades improve with a bounded return. The extra hunger is the glaze's first question. The issue's 2 stores, 7 armies and 21 army-turns are M5 figures, quoted intact in checks.md. The off run uses the current predecessor. The trade and store totals can also be read from `relay/specs/553/judge.json.gz`. Its `goods.armies_armed` is a different measure from a pack containing obsidian.

The monitor sums `Market.crossed.1` turn by turn before dividing by `Watch::scores().trade.trades`; the +200 column uses only the last turn and `trades_200`. The two distances are `goods.goods[*].mean_steps_200`. Count a camp id once per map when its pack holds >1e−9 obsidian. `beer.total.wares_200` counts distinct stores; summing per-good stores double counts a store holding both. Use `spec-review-watch.rs` as an example on the two-patch sketch. It reads the final world at +200 and prints a row for each side of each map.

## Trade leaning

One further small 2 run applied the existing posted-capital nutrition gain to visiting clan rows as well as home rows. At turn 282's clearing, clan 134 (unaligned, 5.359 people) gains 0.110 nutrition at Blue's market 451 and 0.02053 leaning toward Blue before the lean step. Over 200 turns there are 97 positive visitor credits, 38 to unaligned clans. At +200 the set of clans and their civs agree with the capped game without visitor credit. This checks that the rule can act in play and that its units agree with the home calculation. It does not establish a general bound on allegiance changes.

## What the plan now leaves to the crew

The judge and long readings precede the glaze. The glaze has two balanced loads to value and a short replay to see their effect. Review runs the tuned sweep once. No engine CI ran for this documentation and experiment step.
