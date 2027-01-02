# The puzzles on six builds (build-3)

`grade.mjs puzzles` on each build's wasm, 30 puzzles; one run of the 30 takes 62 s on this 4-core runner (the six side by side, 92 s), and the same head twice prints identical lines.
Deadlines are fixed from scripted runs on the planner fix (merge 61af582 + planner-fix.diff): the turn the scripted take wins or the army starves or the capital falls, plus 3 (the first eight: stages.rs's reference plus 4).

## Scores

| | base fe5fe53 | merge 61af582 | planner fix | rush on fix | do-nothing on fix | rush on base |
|---|---|---|---|---|---|---|
| all 30 | 0.45 | 0.58 | 0.62 | 0.60 | 0.15 | 0.27 |
| take (15) | 0.27 | 0.57 | 0.67 | 0.83 | 0.07 | 0.30 |
| defend (4) | 1.00 | 1.00 | 1.00 | 1.00 | 0.00 | 0.00 |
| restraint (11) | 0.50 | 0.45 | 0.41 | 0.14 | 0.32 | 0.32 |
| the 22 on the retro maps | 0.34 | 0.43 | 0.48 | 0.45 | 0.20 | 0.27 |
| the first 8 | 0.75 | 1.00 | 1.00 | 1.00 | 0.00 | 0.25 |

## Puzzle by build (1 good, ½ defensible, 0 poor)

| puzzle | kind | base fe5fe53 | merge 61af582 | planner fix | rush on fix | do-nothing on fix | rush on base |
|---|---|---|---|---|---|---|---|
| take-neutral-0 | take | 0 | 1 | 1 | 1 | 0 | 0 |
| take-neutral-1 | take | 1 | 1 | 1 | 1 | 0 | 1 |
| take-rival-0 | take | 0 | 1 | 1 | 1 | 0 | 0 |
| take-rival-1 | take | 1 | 1 | 1 | 1 | 0 | 1 |
| defend-near-0 | defend | 1 | 1 | 1 | 1 | 0 | 0 |
| defend-near-1 | defend | 1 | 1 | 1 | 1 | 0 | 0 |
| defend-far-0 | defend | 1 | 1 | 1 | 1 | 0 | 0 |
| defend-far-1 | defend | 1 | 1 | 1 | 1 | 0 | 0 |
| p01-take | take | 0 | 0 | 1 | 1 | 0 | 0 |
| p01-hold | restraint | 0 | ½ | 0 | 0 | ½ | 0 |
| p02-take | take | 1 | 0 | 0 | 1 | 0 | 1 |
| p02-hold | restraint | ½ | ½ | ½ | ½ | 0 | ½ |
| p03-take | take | 0 | 0 | 0 | 1 | 0 | 0 |
| p03-return | restraint | 0 | 0 | 0 | 0 | 0 | 0 |
| p04-take | take | 0 | 0 | 0 | 1 | 0 | 0 |
| p04-return | restraint | 0 | 0 | 0 | 0 | 0 | 0 |
| p05-take | take | 0 | 1 | 1 | 0 | 0 | 0 |
| p05-keep | restraint | 1 | ½ | ½ | 0 | 1 | 0 |
| p06-take | take | ½ | ½ | 0 | 0 | 0 | 0 |
| p06-keep | restraint | 1 | 1 | 1 | 0 | 1 | 1 |
| p07-retake | take | ½ | 1 | 1 | ½ | 0 | ½ |
| p07-let-go | restraint | 1 | 1 | 1 | 0 | 1 | 0 |
| p08-take | take | 0 | 1 | 1 | 1 | 0 | 0 |
| p08-hold | restraint | ½ | ½ | ½ | 0 | 0 | ½ |
| p09-take | take | 0 | 1 | 1 | 1 | 0 | 0 |
| p09-hold | restraint | ½ | ½ | ½ | ½ | 0 | ½ |
| p10-free | take | 0 | 0 | 0 | 1 | 0 | 0 |
| p10-return | restraint | 0 | 0 | 0 | 0 | 0 | 0 |
| p11-stay | take | 0 | 0 | 1 | 1 | 1 | 1 |
| p11-move | restraint | 1 | ½ | ½ | ½ | 0 | 1 |

## What it shows

- **The first eight** (stages.rs's trials, the deadlines fixed on the fix): the merge, the fix and rush on the fix score 8 of 8; do-nothing 0; the base scores 6 of 8 and rush on the base 2 of 8 (not calibration.md's 0 of 8: that count came from deadlines the base's own scripted run set, and on the base no scripted run wins a clan, so none could be played; here every deadline is the fix's, and the base's AI still wins the 9 first in the two mirrored trials where its army walks onto it, and its defend trials end with Blue's army gone).
- **Fixed habits on the planner fix**: on the 22 retro puzzles rush scores 0.45 and do-nothing 0.20: both at most half, as required. On all 30 rush scores 0.60, over half, because rush also passes the first eight (stages.py's trials all reward going to the nearest clan; the fixed worlds are not mine to change).
- **AC4's comparison on the base**: the base scores 0.45 against rush on the base 0.27 overall; by kind take 0.27 against 0.30, defend 1.00 against 0.00, restraint 0.50 against 0.32. The base is above rush on the base overall and on defend and restraint; rush is level or above on take, where no army wins a clan on the base. Not a tie at 0.
- **Puzzles the three Red controls (fix, rush, do-nothing) score the same on**: p03-return, p04-return, p06-take, p10-return, p11-stay. Four of them are `poor` for the fix and both habits: p03-return, p04-return, p10-return, p06-take (the three return twins are solvable, a scripted return holds the capital with the army alive, but neither planner gets the army home in the one or two turns Blue's army needs, and in p06-take neither wins a home Blue's army walks onto). p11-stay is good for all three (its deadline, 24, and its twin's, 40, are long: the scripted take there wins late, after the copy's clans have moved, so the deadlines are the weakest of the thirty): an army that stands on a clan wins it with no order, so staying is the do-nothing answer; its twin p11-move separates the controls. They are kept: each is a position the owner can judge, and the sheet marks them. They did not get moved or replaced for want of room in this step.
- **The twins**: every puzzle has a twin; 11 are restraint, 15 take, 4 defend.
