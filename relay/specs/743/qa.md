# #743 QA

The piece is a grader for benchmarks; it changes no game code (`git diff --stat origin/main...relay/743 -- engine` is
empty), so the game the two players and the AI runs play is `main`'s, and the "map" each line is watched on is the
grader's own run on real heads. Lines are the owner's; numbering is the owner's (D1-D10), which is not checks.md's
(its D1 is the owner's D1-D6, its D2-D5 the owner's D7-D10).

## Verdicts

| Id | Verdict | Evidence |
|---|---|---|
| Goal | unmet | No workflow run exists on GitHub (the file is `relay/grade/grade.workflow.yml`, not under `.github/workflows/`), so "on a GitHub runner" is unshown. Rushing pays: on #547's merge 61af582, the rush decoy scores 0.600 on the puzzles against the merge's 0.583, and 0.577 [0.50, 0.65] in the matches against 0.369 [0.29, 0.45] (`qa/runs.md`). Same scores twice: held (AC3). |
| D1 | partly | My run on 61af582 has parts 1 to 4 in one results.md, and only `review` and `look` call `claude` (grep of the workflow). Part 5 has never run through a model: "model steps not run". |
| D2 | partly | `rules` ran on wasm under Node in 2 s, with no Chrome; `page` drove headless Chrome through the build's `www/play.mjs` (clicks, right-clicks, End turn) and saved 10 shots; every #547 AC/D line has at least one check; a not-met check prints what it looked for (E10, P8 in `qa/runs.md`). "Nothing downloaded on ubuntu-latest" is unshown because no runner has run it; the workflow does download the Rust toolchain, wasm-bindgen and the Claude CLI, though not Chrome. |
| D3 | partly | Positions are scripted copies of base picks (build-1, byte-identical). But the text-view checks P7t and P8t start from a normal game's pick, not a set position, and their army dies before the check: "not reached: the army is gone: nothing has id 459 at turn 291" on 61af582, the base and the planner fix. That is exactly what the line forbids. build-1 also found that the copy does not play like the pick. |
| D4 | partly | 30 puzzles, 11 restraint, the first 8 from stages.py, 1/0.5/0 scoring: all held. The rush habit scores 0.600 of 30 on 61af582 and on the planner fix, more than half, and higher than the merge it replaces (0.583). `signed` is null in puzzles.json, yet builds are graded. |
| D5 | partly | Seven maps × salts 0-3, 168 games; a base self-match rates exactly 0.5 (build-4); D7's rows print beside the rating (my run). The salts are fixed at 4, not "as many as fit": the planner fix's matches take 11-13 min against a 6-min budget. The intervals do separate rush (0.577 [0.50, 0.65]) from the merge (0.369 [0.29, 0.45]). |
| D6 | unmet | Neither model step has ever run through `claude` (build-5's stand-ins were subagents at default effort). The blind inputs hold: my GRADE_DRY review folder for fc8e955 and look folder for 61af582 name no arm, branch or issue (`qa/runs.md`). |
| D7 | partly | Base, three decoys on the base, #647 and #648 are graded, but by `run-local.sh` on one machine, not by the grader's workflow. As committed, `run-local.sh` does not parse (bug 1), so those runs came from a version that is not on the branch. |
| D8 | met | `grade-page.md`, `judge-moments.md` and README name the grader; my results.md has grade.py's readings in a section marked "supporting", and no job runs a model page session. |
| D9 | met | README's "What a benchmark supplies" asks for fields and words; #547's rules.json looks for values (P8 looked for "turn" and synonyms beside Red). |
| D10 | met | `grep -rn 547 relay/grade/` finds only the README and tests; the workflow's `bench` is required with no default; the grader's tests pass (41 pass, 2 skipped). |
| AC1 | untestable | There is no workflow on any branch that GitHub runs (the App can't push workflow files), so no run has written a results folder. A local run writes the folder with 10 shots. |
| AC2 | unmet | Not measured on a GitHub runner. Locally, 61af582 took 16.8 min summed and 9.2 min on the critical path (cold build 1.35 min, cli 7.8 with two players sharing 4 cores). The planner fix's critical path is 20.5 min (build-5). |
| AC3 | met | Two of my runs on 61af582, a head no build graded, give byte-identical `results.json` `scores` (`qa/runs.md`). |
| AC4 | met | On the base commit, as the line says: do-nothing fails E10 and every decoy is below the base on puzzles (0.133/0.283/0.267 against 0.450) and matches (all intervals below 0.5). These are build-5's committed runs on bench/547-grades, and my rush build reproduces build-5's rush numbers exactly. Against the AI each decoy replaces on the fix or the merge, rush is above it (Goal). |
| AC5 | met | #647's and #648's results.md on bench/547-grades show every P agreeing except #647 P3 and #648 P7, each with its reason in agreement.json, and P10 marked replaced. |

## 1. The checklist

Numbers set before looking. "Put off" is what an earlier step wrote against the line.

| Id | Claim | Number accepted | Holds / fails (observable) | Proving step | Put off |
|---|---|---|---|---|---|
| Goal | a. graded in minutes on a GitHub runner | one run < 15 min wall | a GitHub run's wall time / no run, or ≥ 15 | the workflow on GitHub; else run-local.sh timed | build-5: never run on GitHub |
| | b. by script, models only for review and look | `claude` only in review, look | grep of the workflow / any other job calls a model | grep + read workflow | |
| | c. same build twice, same numbers | byte-identical `scores` | diff of two results.json / any difference | run-local.sh twice on a head nobody graded (61af582) | |
| | d. rushing can't score well | rush decoy below the AI it replaces on puzzles and matches, on a head where rushing can pay (the planner fix) | calibration tables / rush ≥ AI | read bench/547-grades results; my own re-read | build-5: NOT MET in matches |
| D1 | five parts, only the last two use a model | 5 parts present in one results.md; model calls only in parts 5 | results.md sections; grep `claude`/`ask(` | my run's results.md + grep | |
| D2 | a. each acceptance line a scripted check | every #547 AC/D line has ≥ 1 check | rules.json / a line with none | read rules.json against bench.json lines | |
| | b. engine rules on wasm under Node | rules run with no Chrome | `grade.mjs rules` output | my run | |
| | c. page checks in headless Chrome through the page's driver, as a player | page part clicks/presses, reads panel | page.mjs code + shots | my run's page part | |
| | d. nothing downloaded on ubuntu-latest | no Chrome install step in workflow | workflow read | read | never run on GitHub |
| | e. looks for the fact, not wording | a reworded fact still found | facts.mjs tests | node --test | |
| | f. fact not found → not met, says what it looked for | `looked` printed on every not met | results.md | my run | |
| D3 | a. every check and puzzle starts from a set position built by script from the base | positions rebuilt on the base byte-identical | positions.mjs rebuild + diff | rerun positions.mjs on fe5fe53 | build-1: copy doesn't play like the pick |
| | b. an army beside the clan each check needs, so no build's army starves first | 0 checks lost to a starved/surrendered army | checks "not reached" | my run on 61af582 + calibration | build-5: P7t/P8t "not reached" on base and fix (army dies) |
| D4 | a. ~30 puzzles, each one choice | 25-35 | puzzles.json | count | |
| | b. good/defensible/poor scored 1/0.5/0 by script | every puzzle has three outcomes | puzzles.json | read | |
| | c. mirrored so a fixed habit passes half at most | rush and do-nothing ≤ 0.50 on all puzzles | calibration | read + my run | build-3: rush 0.60 on all 30 |
| | d. about a third restraint | 9-11 of 30 | puzzles.json kinds | count | |
| | e. first eight are stages.py's | 8 | puzzle-trials.mjs | read | |
| | f. owner signs off before any build is graded | `signed` not null before grading | puzzles.json | read | not signed |
| D5 | a. build's AI v base AI on the 7 retro maps, fixed seeds | 7 maps × salts | matches.json | my run | |
| | b. as many seeds as fit the time limit | seed count set from budget | bench.json salts | read | build-4: salts fixed at 4, fix overruns |
| | c. rating with 90% interval that tells a real gap from luck | base v base exactly 0.5; a known better/worse AI excluded from 0.5 | ratings | calibration + my run | build-4: fix interval includes 0.5 |
| | d. rival.rs stays a second opponent | D7 row printed | results.md | my run | |
| D6 | a. one blind model review at medium, not counted | review job opus medium; prompt names no arm | dry-run folder grep | GRADE_DRY review on fc8e955 | never run through claude |
| | b. screenshot at each page check's moment, kept with results | one shot per page check | shots/ | my run | |
| | c. Sonnet low rates build v base, 1/0.5/0, blind, reported beside | look job sonnet low; folder blind | dry-run folder | GRADE_DRY look | never run through claude |
| D7 | runs on base, three decoys, #647, #648 | 6 runs exist | bench/547-grades | read | local runs only |
| D8 | replaces page sessions, P10 watch, judged moments; grade.py readings stay | docs say replaced; readings section | README/rubric + results.md | read | |
| D9 | issue names fields/words; #547 checks look for values | README section; rules.json uses values | read | read | |
| D10 | grader reads the bench's own files; serves others | no #547 name in grader code; toy bench test passes | grep; node --test | grep + tests | |
| AC1 | one workflow run → results file + shots, no other model step | a GitHub run's folder | bench/547-grades from a workflow run | GitHub run | never run |
| AC2 | under 15 min on a GitHub runner | < 15 | run wall time | GitHub run; else local cold run | not measured on GitHub |
| AC3 | same head twice same scores | byte-identical | diff | my two runs on 61af582 | |
| AC4 | do-nothing fails the rule checks; random and rush lower on puzzles and matches | below the base on both | calibration | read + re-derive | fix: NOT MET matches |
| AC5 | #647/#648 page checks agree with page grades or say why | each difference has a reason | agreement table | read results.md on both | |

### What each proving step showed

- Goal a, AC1, AC2, D2d: no GitHub run is possible from this branch. `ls .github/workflows` has ci, labels, relay-events, relay and
  site, and no grade. My local runs: 16.8 and 15.1 min summed, 9.2 and 9.8 min on the critical path, with a cold build of 81-94 s
  (`qa/runs.md`). On a 4-vCPU public runner the critical path should be similar plus artifact time. That is an estimate, not a
  measurement.
- Goal c, AC3: byte-identical `scores` on 61af582 twice.
- Goal d: rush is above the AI it replaces on both #547's merge and the planner fix, in the matches by a disjoint interval on the
  merge. Rush is below only the base, which has no clan rule.
- D1, D2a-c/e-f, D8-D10: read on my run's results.md and the code (verdicts above). The rules part takes 2 s and the page part
  27-32 s with 10 shots.
- D3: positions are fine where used. The text-view checks play from a normal pick and lose their army before the moment.
- D4: the counts hold; the habit bound and the sign-off don't.
- D5: the method holds and separates the decoys; the seed count is fixed rather than fitted.
- D6: GRADE_DRY folders are blind; no model run.

## 2. The two games

The engine on this branch is `main`'s: the piece adds no game code (`git diff origin/main...HEAD -- engine` is empty). Civ 3 (743 mod 3 + 1).

| Game | Turns | Standing at pick → end | AI control | Idle control | Orders | Idle turns |
|---|---|---|---|---|---|---|
| feature, small 2 (`qa/feature-small-2.json`) | 281-381 | 8.4% → 24.5%, rank 2 | 5.4%, rank 3 | 4.0%, rank 3 | 141 (move 102, raise 22) | 33 of 100, longest 3 |
| general, medium 8 (`qa/general-medium-8.json`) | 280-380 | 4.2% → 14.1%, rank 1 | 7.2%, rank 2 | 6.8%, rank 2 | 74 (move 45, claim 13, raise 8) | 62 of 100, longest 9 |

Judge output is in `qa/judge-*.txt`. Findings by kind:

- **Feature game: what the piece's subject showed a player.** The feature player reached every rule #547's checks test, through
  the text view: an unaligned clan won on one end; a rival's clan freed then won; a freed clan left after one turn stays unaligned;
  one army on a two-clan tile frees both; won clans stay after the army leaves; land alone wins nothing (clan 487); a contested
  tile aligns nobody (clan 617). Each is what the grader's E and P checks assert, so the grader's checks match what a player meets.
- **missed line, both games:** both players won most of their Standing by sending one-warrior armies at every clan home. A lost
  army costs nothing, because its warrior goes home. They finished at 4.5× and 2× the AI control. The AI never plays this way,
  which is the same gap the grader reports as D6 not met on the merge. The puzzles and matches do not reward an AI for this play
  either: the rush decoy is the nearest thing, and it beats the merge.
- **no result, general game, turns 333-378:** three signposts placed with nothing visible from them. The keep was changed three
  times with no change in raise refusals; the store was under 5 food each time (4.6 at turn 309, 4.8 at turn 310), so the refusals
  were right. The player read the store as 5.0.
- **idle, general game:** 62 of 100 turns had no order, the longest run 9 turns, while the store refilled for a raise. The levy
  reached one clan (only clan 163 trades at the capital's market).
- **reason, feature game:** armies 485, 642 and 645 left the army list with no line naming them (bug 2).

## 3. The AI's games

The piece changes no rule, so there is no lever to set beside a control. `main`'s engine is this branch's, byte for byte. I ran
the 500-turn all-AI games small 3, medium 9, large 8 and small 6 for the hunt. None panicked, and every game ran to turn 500.
Gold is eliminated on small 3 and large 8 (0 clans, camp none at turn 500), which is the war rule's capital fall. The stuck-unit
scan (`qa/stuck.mjs`, turns 260-500 every 10) found no unit with the same destination, tile and note for 50 turns on small 6.
The medium 9 scan was cut by the time limit. The grader's own "AI games" are the matches, in `qa/runs.md`.

## 4. The page

- Played on the page (`live.mjs`, small 2, led Gold): Raise… with Go raised army 459, right-click marched it to clan 19 (tile 44),
  and End turn ×3 (stopped by the cut-off alert). The feed read "Clan 19 joins Gold: won by Gold's army on its home". The page's
  `inspect #19` and `sansfiat inspect` on the page's save agree (civ 455, people 5.7396…). Screenshot: `qa/page-clan19-won.png`.
  The only alert was the game's own cut-off alert; there were no page errors.
- The grader's page part ran twice on 61af582 in headless Chrome, 10 shots each. `qa/shot-61af582-P1.png`, `-P5.png` and `-P8.png`
  are three of them, and `qa/shot-fe5fe53-P8.png` is the base's P8 for comparison. The shots are whole-page views at a fixed moment
  with the clan's panel open; the legend covers the lower half of the map in each.
- No disagreement in state between page and engine.

## 5. Bugs

1. **`relay/grade/run-local.sh` does not parse** (fix; D7, AC2's local stopgap). Line 10's `${BENCH:?set BENCH to the benchmark's number}`
   opens a quote at the apostrophe. Repro: `bash -n relay/grade/run-local.sh` prints "syntax error near unexpected token `('", and
   `BENCH=547 relay/grade/run-local.sh 61af582 - - /tmp/x` exits at once with the same error. Not on main (the file is new). The
   eleven proving runs came from an earlier version of the script.
2. **A rush-every-clan AI grades above #547's merge** (ask; Goal, D4). On 61af582 rush scores 0.600 on the puzzles against 0.583, and
   0.577 [0.50, 0.65] in the matches against 0.369 [0.29, 0.45] (`qa/runs.md`). The matches seat the build against the base's
   planner, which does not defend clans, so taking pays. Of the puzzles, 5 score alike for every planner, and stages.py's eight are
   all "take" wins for rush.
3. **The text-view checks P7t and P8t don't start from a set position, and never reach their moment** (fix; D3). They play
   `sansfiat play` from small 2's pick with two raised warriors marched at tile 107, and the army is gone by turn 291 on 61af582, the
   base and the planner fix. Repro: `node relay/grade/grade.mjs cli --bench relay/bench/547/grade --engine <61af582>/engine --only
   P7t,P8t` prints "not reached: the army is gone". The checks are then dropped from the verdicts, so D7's text half is never tested
   on those heads.
4. **The workflow has never run, and the model steps have never run through a model** (ask; AC1, AC2, D6, Goal). The App can't push
   `.github/workflows/grade.yml`. Someone with `workflows` permission must move `relay/grade/grade.workflow.yml` there (and add
   `relay/grade/*.test.mjs` to ci.yml) and dispatch it from main, before any of these lines can be seen.
5. **Builds are graded with the puzzles unsigned** (ask; D4). `relay/bench/547/grade/puzzles.json` has `"signed": null`, and the
   grader grades anyway, printing "Puzzles not signed off".
6. **An army killed in a fight leaves with no event of its own** (ask; game, outside the piece; main too). `units/fight.rs` `fall`
   removes a unit whose people reach 0, and records no event for it. The loser's civ sees only "Red and Gold fight at (-5, 1)",
   logged under the winner. Repro: `sansfiat inspect relay/specs/743/qa/feature-small-2.json '#485' --turn 325` shows 0.42 people
   and a march to (-5, 1). At turn 326 it gives "nothing has id 485". Red's unit 467's note reads "killed 0.42", and Gold's events
   for turn 325-326 list only the skirmish.
