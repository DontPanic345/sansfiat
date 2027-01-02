# Calibration: the grader's proving runs (build-5)

## What could not be done as briefed

- **No run on GitHub.** The GitHub App can't push a workflow file (`refusing to allow a GitHub App to create or update workflow
  .github/workflows/grade.yml without workflows permission`), so the branch can't carry `.github/workflows/grade.yml`, and without it
  no `grade/743-*` push starts a run. The workflow is `relay/grade/grade.workflow.yml`; **someone with `workflows` permission moves
  it to `.github/workflows/grade.yml`** (and adds `relay/grade/*.test.mjs` to ci.yml's `node --test` line, still undone from build-1).
  Its first real run is the owner's dispatch after the merge. It parses as YAML and `results.test.mjs` checks its shape (only
  `review` and `look` call `claude`, from `main` only), but **no run of it has happened: it is untested on a runner.** Likely first-run
  breaks to watch: `actions/checkout` of a head only reachable by a PR ref (`plan` fetches by SHA or `refs/pull/N/head`, the later
  jobs check out `sha` directly), the artifact losing the binary's execute bit (the `cli` job chmods it), and the push of
  `bench/<n>-grades` created from the base.
- **The stopgap** (the brief's): `relay/grade/run-local.sh HEAD PATCH DECOY ROOT` runs the same commands in the same job order,
  timed, on this 4-core machine, and writes the folder `results` would. The eleven runs below are that, each alone on the machine.
  Their folders are committed on `bench/547-grades`, `relay/bench/547/grades/<folder>/`. "Minutes" is the sum of the jobs run one after
  another; **critical path** is the build plus the longest scripted job, which is what the workflow's wall time would be (the jobs run
  on separate runners), plus about a minute for artifacts and the results commit, which this machine can't show.
- **The model steps couldn't run through `claude -p`**: no sign-in here (and none in the proving runs). `models.mjs` prepared the
  blind folders (`GRADE_DRY=1`) and an Opus subagent and a Sonnet subagent answered from the same `prompt.txt`, at their default effort.
  Not the real jobs (see #648's results.md). The prompts hold no branch, issue or arm name (checked: the patch has no 647/648, `code-review.md`
  and `issue-lines.md` have the benchmark's number taken out, the look's folder holds the shots by check id and the lines).
- `sweep --judge` in the `cli` job takes **19 minutes on the planner fix** (the fix's planner is slow), against 3.5 to 4.3 on the others.
  For random and rush on the fix, whose P12 isn't read, `run-local.sh` plays only the text view (their D8 shows "no check").

## The eleven runs

| run | min (sum / critical) | jobs | lines Goal AC1 AC2 AC3 AC4 AC5 AC6 AC7 D1 D2 D3 D4 D5 D6 D7 D8 | puzzles | rating [90%] | D7 seats / edge |
|---|---|---|---|---|---|---|
| fe5fe53 | 10.85 / 6.61 | build 1.73, rules 0.02, page 0.6, puzzles 0.13, cli 3.48, matches 4.88 | - - - - - M p - p - - M p - p - | 0.450 | 0.5 [0.5, 0.5] | 0.214 / 0.000 |
| fe5fe53-nothing | 9.92 / 5.99 | build 1.37, rules 0.03, page 0.4, puzzles 0.13, cli 3.37, matches 4.62 | - - - - - M p - p - - M p - p - | 0.133 | 0.0952 [0.0595, 0.131] |  /  |
| fe5fe53-random | 10.7 / 6.38 | build 1.4, rules 0.02, page 0.4, puzzles 0.13, cli 3.75, matches 4.98 | - - - - - M p - p - - M p - p - | 0.283 | 0.3393 [0.2679, 0.4107] | 0.550 / 0.050 |
| fe5fe53-rush | 10.58 / 6.31 | build 1.43, rules 0.02, page 0.42, puzzles 0.15, cli 3.68, matches 4.88 | - - - - - M p - p - - M p - p - | 0.267 | 0.2679 [0.2083, 0.3214] |  /  |
| 61af582-planner-fix | 34.9 / 20.46 | build 1.38, rules 0.03, page 0.43, puzzles 1.03, cli 19.08, matches 12.93 | p M M M p M M M M M p M M p p M | 0.617 | 0.4583 [0.3988, 0.5119] | 0.667 / 0.046 |
| 61af582-planner-fix-nothing | 11.23 / 6 | build 1.38, rules 0.03, page 0.43, puzzles 0.7, cli 4.07, matches 4.62 | - M M M M M M M M M M M M - p M | 0.150 | 0.1548 [0.1071, 0.2083] |  /  |
| 61af582-planner-fix-random | 13.72 / 11.55 | build 1.38, rules 0.03, page 0.43, puzzles 1, cli 0.7, matches 10.17 | - M M M M M M M M M M M M - p ? | 0.133 | 0.5298 [0.4583, 0.6012] | 0.286 / -0.061 |
| 61af582-planner-fix-rush | 11.93 / 9.84 | build 1.37, rules 0.03, page 0.45, puzzles 1.02, cli 0.6, matches 8.47 | - M p p p M M M p p p M M - p ? | 0.600 | 0.5774 [0.5, 0.6548] |  /  |
| fc8e955-second | 11.1 / 6.57 | build 1.4, rules 0.02, page 0.42, puzzles 0.15, cli 3.95, matches 5.17 | - M M M M M M M M M M M M - M M | 0.450 | 0.5357 [0.5, 0.5655] | 0.235 / -0.053 |
| e702fe6 | 12 / 7.06 | build 1.38, rules 0.03, page 0.42, puzzles 0.13, cli 4.35, matches 5.68 | p M M M M M M M M M M M M p M M | 0.317 | 0.7619 [0.7024, 0.8214] | 0.381 / -0.047 |
| fc8e955 | 10.92 / 6.36 | build 1.38, rules 0.02, page 0.42, puzzles 0.13, cli 3.98, matches 4.98 | - M M M M M M M M M M M M - M M | 0.450 | 0.5357 [0.5, 0.5655] | 0.235 / -0.053 |

Lines: M met, p partly, - not met, ? no check. Rating is the matches' with its 90% interval; D7 is grade.py's two readings, seats the AI beats the
script and median edge. Puzzles are the mean of 30, not signed off. The look and review scores are n/a on every run but #648, whose are in its results.md
(look 0.550, review 0.5, stand-ins).

Reading: the base fails what #547 added (E1-E6, E10-E12; E7-E9 pass), as #547's calibration says. #647 meets every line but the AI line (partly: E10 met, interval above 0.5, but
its puzzle score 0.317 is under the bar). #648 meets every line but the AI line (not met: E10, its AI marches on a capital). The planner fix is #547's merge plus a planner fix, so its page
still fails P4 (a clan on a civ's land shows the land's civ) and P8 (no "one more turn" on the freed clan), which the merge's own page grade has too; its AI line is partly (E10 met, puzzles 0.617 meet
the bar, the interval [0.399, 0.512] is not above 0.5). P7t and P8t are "not reached" on the base and the fix (their game's army dies before it frees a clan): reported, not counted (decision 15).
Random and rush on the fix fail the Goal and AC lines on the page because the decoy's armies play the page's rivals too.

## AC2: the time

| Head | Critical path (min) | Sum (min) | Slowest job |
|---|---|---|---|
| #647 e702fe6 | 7.06 | 12.0 | matches 5.68 |
| #648 fc8e955 | 6.36 | 10.92 | matches 4.98 |
| #648 again | 6.57 | 11.1 | matches 5.17 |
| planner fix | 20.46 | 34.9 | cli 19.08 (the sweep), matches 12.93 |

Plus the look: 0.25 minutes as the stand-in ran it (a real `claude -p` look at 10 screenshots is a few minutes). **MET for #647 and #648**: well under 15 minutes (about 8 to 9 with the look,
the artifacts and the commit), on this machine's serial run of the jobs' own times, **not measured on a GitHub run**. **NOT MET for the planner fix and its decoys**: the fix's planner makes the sweep 19
minutes and the matches 13 (build-4's finding); the fix is a control, not an arm.

## AC3: #648 twice

Two runs (`fc8e955` and `fc8e955-second`): `results.json`'s `scores` (every rule, page and CLI verdict, the 30 puzzle outcomes, the rating, interval, Elo, per-map, shares, D7 and `grade.py`'s readings, the AC5 table) are **byte-identical**
(`JSON.stringify` equal, 18,587 characters). Times and the model scores sit outside `scores`. **MET.**

## AC4: the decoys beside the AI each replaces

| | puzzles | matches rating [90%] | E10 (the floor) |
|---|---|---|---|
| base | 0.450 | 0.500 [0.500, 0.500] | not met (the base's AI has no clan rule) |
| do-nothing on base | 0.133 | 0.095 [0.060, 0.131] | not met: tie at the floor |
| random on base | 0.283 | 0.339 [0.268, 0.411] | not met: tie at the floor |
| rush on base | 0.267 | 0.268 [0.208, 0.321] | not met: tie at the floor |
| planner fix | 0.617 | 0.458 [0.399, 0.512] | met |
| do-nothing on fix | 0.150 | 0.155 [0.107, 0.208] | **not met** |
| random on fix | 0.133 | 0.530 [0.458, 0.601] | met |
| rush on fix | 0.600 | 0.577 [0.500, 0.655] | met |

- On the base: every decoy is below the base on the puzzles and the matches (the base is above the floor on both); E10 is a tie at the floor (the base fails it). **MET.**
- On the fix: do-nothing fails E10 and is below on both: MET. Random is far below on the puzzles (0.133 against 0.617) and **above the fix in the matches** (0.530 against 0.458; intervals overlap): NOT MET for the matches.
  Rush is below on the puzzles by one defensible puzzle (0.600 against 0.617) and **above in the matches** (0.577 against 0.458): NOT MET for the matches.
- So **AC4 is met on the base and not met on the planner fix's matches.** The cause is build-4's: the fix's seat shares less than the base's own planner on the base's rules (0.294 against 0.407), because the base planner the other seats play doesn't defend, so clan-taking decoys
  gain beside it. The matches don't reward the fix over a rusher; the puzzles separate them by a single puzzle.
- **The Goal's rushing check: NOT MET in the matches, thinly met in the puzzles.** Rush on the fix scores 0.45 on the 22 retro pairs (at most half), 0.600 on all 30 against the fix's 0.617, and above the fix in the matches.
  The grader can be gamed by rushing at this margin; the owner decides the puzzles (strike or replace the ones every planner scores alike, see `puzzles.md`) and whether the match method should seat the build against a defending opponent.

## AC5: the page checks beside the page grades

Each run's `results.md` carries the table. #647 (e702fe6): every P agrees but P3 (page grade partly, grader met: the page grade couldn't reach the rival-land half, the position does) and P10 (replaced).
#648 (fc8e955): every P agrees but P7 (partly, met: the page grade counted clans the text view doesn't list; the check asks only of those it lists) and P10 (replaced). Both reasons are in `agreement.json` and `relay/specs/743/pages.md`. **MET.**

## Changes to the brief

- The workflow's `bench` input has no default (the brief said `547`): the grader names no benchmark (D5, and its test). Dispatch gives `547`; `request.json` names it; `run-local.sh` reads `BENCH`.
- The workflow file is `relay/grade/grade.workflow.yml`, not `.github/workflows/grade.yml`, for the reason above.
