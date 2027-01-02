# The puzzles, scored by Standing

Each puzzle plays every option for its army by script (hold, go home, go to a mark and stay, go and step back), with the
AI off, and reads Red's Standing at turn 15. The route the build's AI picks is then played in the same world. The score is
where its Standing lies between the worst option's and the best's. Local runs; the sheet is
`relay/bench/547/grade/puzzles.md`.

| Build | The twenty | Take | Restraint (5) | The floor |
|---|---|---|---|---|
| base fe5fe53 | 0.396 | 0.628 | 0.000 | 1.000 |
| merge 61af582 | 0.830 | 0.854 | 0.876 | 1.000 |
| planner fix | 0.839 | 0.869 | 0.854 | 1.000 |
| rush on the fix | 0.755 | 0.962 | 0.163 | 1.000 |
| random on the fix | 0.590 | 0.583 | 0.147 | 0.182 |
| do-nothing on the fix | 0.266 | 0.281 | 0.000 | 0.136 |
| rush on the base | 0.653 | 0.832 | 0.092 | 0.400 |
| random on the base | 0.678 | 0.662 | 0.200 | 0.031 |
| do-nothing on the base | 0.478 | 0.451 | 0.200 | 0.002 |

Take includes four of the floor's eight. Fixed habits on the planner fix, over the twenty: take and stay 0.630, take and step
back 0.560, go home 0.356, hold 0.267. The bar is 0.8: above every habit and decoy, below the merge and the planner fix. It was
set after seeing these scores.

- **Decoys on the planner fix** all score below it.
- **Decoys on the base** score above the base on the twenty, and below it on the floor. AC4's comparison with the base
  commit does not hold there. On the base's rules land an army holds aligns the clans on it, so an army that wanders
  gains Standing, and the base's planner loses its capital in four of the five restraint puzzles.
- **Most take-or-hold positions favour taking.** Of the eight hand-written restraint answers in use, `p07b` and `p11b`
  stand. The other four puzzles of restraint are positions where Red's capital falls unless the army goes home.
- **Two positions are struck**, `p03b` and `p04b`: the capital falls whatever the army does.
- **The reading turn.** Of the twelve small and medium puzzles read at turns 10, 12, 15, 18, 20 and 25, eight keep their
  best option throughout. `p01b`, `p02b`, `p05b` and `p09a` change it.
- The 28 positions are the ones the puzzles had; `p01-take` is `p01a`, its twin `p01b`, and so on.

## The sweep check

P12 reads the shape of each row of `sweep --judge --json`. The grader builds the CLI with the sweep's maps cut to the four
small ones: 30 s on the planner fix here against 19 minutes for all seven. P12 is met, 12 of 12 led civs. The
medium and large maps are not read.

# Challenging the rusher

Rush and the planner fix each play the matches under one change at a time (`rusher-options.patch`, on `61af582` with
`planner-fix.diff`; each change is off unless its variable is set). Seven retro maps, 200 turns past the pick, the
`defend` opponents. "Rush minus fix" is the mean difference in Standing share on the same seat of the same game, with a
95% interval by bootstrap over starts (a map and a seed, three seats each on average).

| Option | Starts | Rush minus fix | Rush rating | Fix rating | Capitals lost: rush, fix |
|---|---|---|---|---|---|
| Today | 42 | +0.105 [0.060, 0.151] | 0.583 | 0.476 | 50, 38 of 126 |
| Opponents raid an open capital within 10 steps | 42 | -0.082 [-0.126, -0.042] | 0.524 | 0.601 | 97, 70 of 126 |
| The same, within 6 steps | 28 | -0.070 [-0.120, -0.020] | 0.500 | 0.607 | 63, 42 of 84 |
| A won clan off its civ's land, no army near, goes free after 10 turns | 42 | -0.004 [-0.043, 0.035] | 0.530 | 0.441 | 51, 34 of 126 |
| An army needs 1 warrior for every 2 people to win a clan | 14 | -0.010 [-0.069, 0.052] | 0.464 | 0.417 | 18, 12 of 42 |
| An army needs 1 warrior for each person | 14 | +0.012 [-0.024, 0.049] | 0.333 | 0.310 | 14, 15 of 42 |
| Starved warriors die, not go home | 14 | +0.084 [-0.008, 0.165] | 0.631 | 0.512 | 14, 11 of 42 |

Ratings are against the base planner in the same seat: seeds 2 to 5 for the rows with 28 or 42 starts, 0 and 1 for the rows with 14.

- **Raiding opponents** are the only option that puts the rusher clearly behind. They change the grader, not the game.
  A rusher sends every army out, so its capital stands open.
- **Clans that drift or resist** take away the rusher's lead and don't put it behind.
- **A lost army costing its people** does not measurably help.
- Raiding is harsh: the base planner in the same seat loses its capital in 83 of 126 games, against 20 today.
- All of this is on the benchmark's commit, not `main`.
