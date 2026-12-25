# The matches on eleven heads (build-4)

`node relay/grade/grade.mjs matches --bench relay/bench/547/grade --engine DIR`, salts 0 to 3, 200 turns past the pick, seven retro maps, every seat (21 seats, 84 twin pairs, 168 games). Rating: mean twin score (1 / 0.5 / 0 by 0.005 of Standing share), 90% interval by bootstrap over 28 (map, salt) clusters. Minutes include the compile (30 to 34 s), the probes, D7's 42 games and the readings. 4-core runner. "Share" is the build seat's mean Standing share against the base twin's.

| head | rating | 90% interval | Elo | games | share, build vs base twin | D7: AI beats script / median edge | minutes |
|---|---|---|---|---|---|---|---|
| base fe5fe53 | 0.500 | [0.500, 0.500] | 0 | 168 (84 of 84 tied, all identical) | 0.426 vs 0.426 | 0.214 / 0.000 | 3.9 |
| merge 61af582 | 0.369 | [0.292, 0.446] | -93 | 168 (14 tied) | 0.319 vs 0.407 | 0.412 / -0.003 | 4.7 |
| planner fix | 0.458 | [0.399, 0.518] | -29 | 168 (7 tied) | 0.294 vs 0.407 | 0.667 / 0.046 | 11.0 |
| #647 e702fe6 | 0.762 | [0.696, 0.821] | +202 | 168 (12 tied) | 0.538 vs 0.399 | 0.381 / -0.047 | 4.5 |
| #648 fc8e955 | 0.536 | [0.506, 0.571] | +25 | 168 (70 tied) | 0.406 vs 0.399 | 0.235 / -0.053 | 4.0 |
| do-nothing on fix | 0.155 | [0.107, 0.202] | -295 | 168 (10 tied) | 0.175 vs 0.407 | n/a | 3.6 |
| random on fix | 0.530 | [0.464, 0.601] | +21 | 168 (9 tied) | 0.340 vs 0.407 | 0.286 / -0.061 | 8.6 |
| rush on fix | 0.577 | [0.494, 0.667] | +54 | 168 (7 tied) | 0.409 vs 0.407 | n/a | 7.1 |
| do-nothing on base | 0.095 | [0.059, 0.131] | -391 | 168 (12 tied) | 0.127 vs 0.426 | n/a | 3.6 |
| random on base | 0.339 | [0.274, 0.411] | -116 | 168 (11 tied) | 0.261 vs 0.426 | 0.550 / 0.050 | 3.8 |
| rush on base | 0.268 | [0.208, 0.327] | -175 | 168 (11 tied) | 0.203 vs 0.426 | n/a | 3.8 |

D7 "n/a": the decoys never redirect a clan move for `rival.rs`'s script, so no seat's two games differ and the reading has nothing to read. The twin games on #648 played twice give the same matches line (see the end). The puzzle means beside them (build-3's table, plus random and bar runs here): fix 0.617, merge 0.583, rush on fix 0.600, random on fix 0.133, do-nothing on fix 0.150, base 0.45, rush on base 0.27.

## Lines

- **The base against itself rates 0.5 exactly:** MET. 84 of 84 pairs tied and identical, interval [0.5, 0.5].
- **The planner fix's interval excludes 0.5:** NOT MET. 0.458 [0.399, 0.518] with 4 salts. With 12 salts (252 pairs, 11.7 min, matches only) it is 0.512 [0.474, 0.552], still over 0.5 on the low side. The fix's planner wins clans, and its share (0.294) is below the base planner's (0.407) on the same rules, so by this measure the fix is no better than the base planner. The salts stay 0 to 3.
- **`rival.rs`'s D7 readings print beside the rating:** MET (the table; `grade.mjs matches` prints them marked supporting).
- **AC3, twice on one head:** MET for the fix (run twice, identical rating, interval and games) and for #648 (below).
- **AC4, the decoys below the base commit:** on the base, MET: do-nothing 0.095, random 0.339, rush 0.268, each interval below 0.5 (the base planner is not at the floor in the matches). On the planner fix: do-nothing 0.155 is below the fix (0.458); **random 0.530 and rush 0.577 are not below the fix** (their intervals cover it).
- **The Goal's "a build can't score well by rushing armies at clans":** NOT MET in the matches. Rush on the planner fix rates 0.577 [0.494, 0.667], above the fix's 0.458. The matches don't hold the Goal; the puzzles must (rush on fix 0.600 against the fix's 0.617, close, and the results should say so). I did not tune the matches.
- **Time, 6 minutes on 4 cores:** MET for the base, merge, #647, #648 and do-nothing (3.6 to 4.7 min with four salts). NOT MET for the planner fix and the decoys on it (7.1 to 11.0 min): the fix planner is slow (a probe of large 8 takes 103 s and one D7 game there 69 s, against 29 s and 9 s on #648), so the probes and D7 alone take about 8 minutes of the pool; two salts take 9.2 min on the fix and no salt count fits. The matches themselves cost about 0.9 min a salt on the fix.
- **The AI line's bar:** `verdicts.puzzles` is 0.61 (README): the fix (0.617) meets it, the merge (0.583) and every decoy (at most 0.600) miss. The margin is one defensible puzzle. The match half of the AI line (interval above 0.5) is met by #647 and #648 only, not the planner fix.

## Notes for build-5

- The planner fix isn't a good "positive control" for the match interval: #647 (0.762) and #648 (0.536 [0.506, 0.571]) are above 0.5, the fix and the merge below it. #648 ties 70 of 84 pairs: its planner mostly plays the base's games.
- The led seat has an edge over an AI seat (the base twin's mean share is 0.426 against 0.333 for an even split), the same as D7's: a led civ is planned by `units::plan` alone.
- The decoys rise on the fix because the base planner the others play doesn't defend clans; rush then takes them.

## Twice on #648

Two runs of the whole job on #648 gave the same `matches` object (rating, interval, Elo, games, shares, per-map) and the same D7 readings: identical. 3.9 minutes each.
