# build-1 · Easel · The Reach control

Build the fourth comparison on the branch's unchanged main rules (fe5fe53). `probes.md`
in this directory contains the three measured control games and exact action-log hashes.

## The player

Port `relay/retro/m5/game/reach.py` as a player with per-game state alongside
`script::Auto`. The Python reader searches a batch of offers. A fresh recommendation
every turn gives a different player (57.55% on small 6 instead of 49.97%).
Use structured offers from the world. The policy must still work after the page and text
stop recommending claims.

- The first batch is the pick's view after choosing a civ. Each following batch comprises
  the world before sending that turn's orders, the world after each **accepted** order
  in sequence, and the world after End turn. This batch supplies the *next* decision.
  A refused order has no offer. Accumulate the first match of each kind across these
  observations. The player needs only the offers, never a copied world or a rendered view.
- Use the first positive guard line's displayed warrior count (one decimal), else zero.
  Below four, send one warrior into the first accepted reinforcement offered anywhere in
  the batch (units in id order within a view). If the batch offered no reinforcement, send
  its first new-army-at-capital offer, if any. Keep the threshold with the judge's numbers
  in `core/src/data/` and a note identifying the M5 script.
- Send the first entire “claim in reach” order offered, after the raise. Preserve the
  snapshot's full sorted tile list even if a newer claim would differ. Mirror the legal
  list's gates in `cli/src/view.rs` and construction in `view_land.rs`, using
  `outlook::claim_to`. Validate/apply through `act` like the CLI. A stale order may
  repeat or be refused. Neither failure nor success changes what the batch already selected.
  Stop at the led game's declared end.
- Write a seconds-long regression for the lagged claim and reinforcement preference. For
  port parity, compare the three current-main accepted-action logs with `probes.md` in
  a one-off run. Writing a save from the runner for this comparison does not require a
  new CLI flag. Check the log first if an ending differs.

## The report

Extend `cli/src/sweep_led.rs` and the report assembly in `sweep_judge.rs`. Keep planner
and idle runs and existing comparable JSON keys. Add Reach for each civ and the watched
result to each row, both text and JSON. For the watched result use the existing base world's
`standing[over.turn]` and `judge::rank_of`. Do not start a fourth *led* game for it. `over` is the
watched world's own end (its `Phase::Over`, the same turn for every civ on a map), not the Reach
run's end: the Reach run on small 6 ends at the +200 limit, the watched world at conquest +35.
Give Standing, place, and end turn for all four. The watched small 6 Red row reads 23.74%,
first at conquest +35. The version that reports 24.83% used +200 by mistake.

Include Reach's rank changes, lead changes, early/fell/won and mean Standing alongside the
existing led totals. Make the Reach run's rival tiles won by fighting available at its end
(sum the other civs' `army.taken`). Also count claimed tiles lost to rivals taking land
during that run from `ClaimTaken` amounts and identify the taker (`other`). They measure
different things. Preserve `--floor`'s draw handling, the no-claims and other controls,
and generic `judge --compare` compatibility. Exercise text formatting on the measured
rows or a small report fixture.

Run the release `sweep --judge --json --floor` once into `relay/specs/547/judge-main.json`.
With the fourth run and the floor's second pass it takes over ten minutes (the plain sweep
took about four in #546): start it with `run_in_background` and wait for its notification
rather than a foreground call, which stops at ten.
Write `relay/specs/547/control.md` with the revision, three parity results, four-column
table, means over 21 civs, doubt, medium 8 tile counts and health. Include the old M5
figures as historical context. The source JSON and a table suffice. Run `engine/check.sh`
once. Keep the engine's turn rules, planner and player-facing advice for the later easels.
