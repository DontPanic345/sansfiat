# QA runs (#743)

All on this 4-core machine, while two player sessions ran beside them.

## The grader on #547's merge 61af582 (no build graded it), twice

`BENCH=547 /tmp/qa/run-local.sh 61af582 - - /tmp/qa/grade`: a copy of `relay/grade/run-local.sh` with one apostrophe taken out
of line 10 (`the benchmark's number` → `the benchmark number`), since the committed script fails `bash -n` (bug 1). Then the
same command again with `SUFFIX=-second`.

| Job | Run 1 (s) | Run 2 (s) |
|---|---|---|
| build (cold target, wasm and CLI) | 81 | 94 |
| rules | 2 | 3 |
| page | 27 | 32 |
| puzzles | 27 | 36 |
| cli (text view and sweep --judge) | 469 | 493 |
| matches | 402 | 280 |
| sum / critical path (min) | 16.8 / 9.2 | 15.1 / 9.8 |

`results.json` `scores` from the two runs: `JSON.stringify` equal, 17,643 characters each (AC3).

Run 1's results.md is `results-61af582.md`. Every rule line is met except D6 (E10 not met, puzzles 0.583 against a bar of 0.61,
match interval [0.286, 0.446]) and D7, which is partly (P8 not met: the freed clan's panel has no "turn" beside Red). P7t and P8t
are "not reached: the army is gone: nothing has id 459 at turn 291". Matches: 0.369 [0.2857, 0.4464], Elo -93. That is where
#547's calibration says the merge lands.

## Rush on the same merge

`grade.mjs prepare --decoy rush` on a 61af582 worktree, then `build-web.sh`, `grade.mjs puzzles` and `grade.mjs matches --matches-only 1`.

| | puzzles (30) | matches [90%] |
|---|---|---|
| merge 61af582 | 0.583 | 0.369 [0.286, 0.446] |
| rush on 61af582 | **0.600** | **0.577 [0.500, 0.655]** |
| planner fix (build-5) | 0.617 | 0.458 [0.399, 0.512] |
| rush on planner fix (build-5) | 0.600 | 0.577 [0.500, 0.655] |

Rush on the merge reproduces build-5's rush on the fix exactly: the decoy replaces the whole planner. It beats the merge on both
parts, and in the matches the two intervals don't overlap. So a build that only rushes every clan grades above #547's own merge,
and only E10 (met by both) stands between them on the AI line.

## The blind model inputs (GRADE_DRY=1)

- Review, fc8e955: the folder holds `blind/change.patch`, `base/`, `code-review.md`, `issue-lines.md` and `prompt.txt` ("opus
  medium"). A grep for 647/648/fc8e955/e702fe6/issue/ finds none of them; the base sha fe5fe53 and a code note citing
  relay/specs/157 appear, and neither names the arm.
- Look, 61af582's page part against the base's shots: `build/P*.png`, `base/P*.png`, `checks.md` and `prompt.txt` ("sonnet low").
  None of them names the build.

## Grader tests

`node --test relay/grade/{grade,matches,page,positions,puzzles,results}.test.mjs`: 41 pass, 0 fail, 2 skipped. None of them
parses `run-local.sh`.
