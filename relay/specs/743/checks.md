# #743 checks

This piece is a grader, not a game change, so its "page" is the grader's own run: the workflow's
log and wall time, its results file, and the screenshots its page checks take of the game's page.
Each line's check is read on the runs build-5 makes (`calibration.md`), beside the controls the
lines name.

## Goal

A benchmark arm is graded in minutes on a GitHub runner, by script, with model judging
kept to one code review and one look at the page's screenshots. The same build graded twice gives
the same numbers, and a build can't score well by rushing armies at clans.

- **Step:** build-5, on build-1 to build-4.
- **Page:** the `grade` workflow run on #648's head (fc8e955): its jobs, their minutes, and the
  results file it commits to `bench/547-grades` with its `shots/`.
- **Support:** AC1 to AC5's checks below, read together in `calibration.md`. The rushing half is
  read where rushing can pay: the rush decoy on the planner fix (`61af582` with
  `planner-fix.diff`, spec decisions 10 and 16), beside the planner fix itself, since on the
  base's rules no army wins a clan and rushing only walks.
- **Met:** one run under 15 minutes, only the review and look jobs call a model, a second run's
  scripted scores equal the first's, and the rush decoy on the planner fix scores at most half on
  the mirrored puzzle pairs and below the planner fix on the puzzles and the matches. Partly when
  rush on the fix sits below it on the puzzles but not the matches (the results say the puzzles
  alone hold it). Not met when any of the rest fails.

## AC1

One workflow run grades one branch head and writes its results file, with its screenshots,
with no model step but the code review and the screenshot look.

- **Step:** build-5.
- **Page:** a `grade` run for #648's head: its job list, and the folder
  `relay/bench/547/grades/fc8e955…/` on `bench/547-grades` holding `results.json`, `results.md`,
  `shots/*.png` (one per page check, named by check id), `review.md` and `look.jsonl`.
- **Support:** `grep -n 'claude' .github/workflows/grade.yml` finds it only in the `review` and
  `look` jobs; the results file lists every check of `rules.json`, every puzzle and the match
  rating. The `relay` environment deploys only from `main` (spec decision 13), so the proving
  runs, pushed to `grade/` branches, skip the model jobs: build-5 runs the same model script
  locally on the #648 and base folders and commits its `review.md` and `look.jsonl` beside the
  run's results, and the owner's first dispatch from `main` after the merge is the whole run.
- **Met:** the folder exists with a screenshot for every page check and a verdict for every
  owner line of #547. Not met if a check is missing from the results, a screenshot is missing, or
  any other job calls a model.

## AC2

Grading one build takes under 15 minutes on a GitHub runner.

- **Step:** build-5 (each earlier step keeps its own job within the budget its brief gives).
- **Page:** the run's wall time, from the first job's start to the results commit, on #648's head
  and on #647's, each pushed when no other grade run is queued, so the time is the run's own and
  not the queue's.
- **Support:** each job's minutes in `calibration.md`, beside its budget: build 6, rules 2,
  page 5, puzzles 3, matches 6, judge 5, review 8, look 3 (the build first, the rest in parallel).
  The look runs after the page and isn't on the proving runs (models off), so its minutes from
  build-5's local run are added to the page job's end to give the critical path.
- **Met:** both runs, with the look's minutes added, end under 15 minutes. Not met when either
  takes 15 or more.

## AC3

Grading the same head twice gives the same scores.

- **Step:** build-5; build-1, build-3 and build-4 each show it on their own part.
- **Page:** two `grade` runs on #648's head; `results.json`'s scripted scores side by side.
- **Support:** each build runs its part twice on one head and diffs the JSON (build-1's rules,
  build-2's page verdicts, build-3's outcomes, build-4's rating); the base graded against itself
  rates exactly 0.5 in the matches.
- **Met:** the two runs' rule and page verdicts, puzzle outcomes, match rating and interval, D7
  and readings are byte-identical (the model scores may differ, decision 11). Not met on any
  difference.

## AC4

The decoy AIs score below the base commit: a do-nothing AI fails the rule checks, and a random
AI and a rush-every-clan AI score lower on the puzzles and the matches.

- **Step:** build-4 makes the decoys; build-5 grades them.
- **Page:** `grade` runs with `decoy` `nothing`, `random` and `rush` on the base and on the
  planner fix (`patch` `relay/bench/547/planner-fix.diff` on `61af582`), and on the base and the
  planner fix themselves; their `results.md` side by side in `calibration.md`.
- **Support:** build-3's puzzle table and build-4's match ratings on the base, the planner fix
  and the decoys on both, run locally before the workflow exists.
- **Met:** the do-nothing decoy fails E10 (#547's AI floor) on both; on the planner fix, random
  and rush each score below the planner fix on the puzzles and their match intervals lie below
  the fix's rating; on the base, random and rush score below the base on every part where the
  base is above the floor, and where the base itself scores 0 the results say the tie is at the
  floor (spec decision 16). Not met when a decoy ties or beats the AI it replaces on a part where
  that AI is above the floor.

## AC5

On the heads of #647 and #648, the page checks agree with their page grades on
`bench/547-pages`, or the results say where and why they differ.

- **Step:** build-2 makes the agreement table; build-5 confirms it from the workflow's runs.
- **Page:** the page checks' verdicts for e702fe6 and fc8e955 beside
  `relay/bench/547/pages/647/page.md` and `…/648/page.md`'s verdict tables (P1 to P12), with the
  screenshots of the checks that differ.
- **Support:** `relay/specs/743/pages.md`: each check's verdict on both heads, what it looked
  for, and for each difference the page grade's own words and the grader's reason.
- **Met:** every P1 to P12 verdict agrees, or the differing ones each carry a reason in the
  results (such as P3's rival-land half, which the #647 session couldn't reach and the position
  reaches). Not met when a verdict differs with no reason given.

## D1

The grader has five parts, and only the last two use a model.
  1. **Rule checks.** Each acceptance line is a scripted check. Engine rules run on the wasm build
     under Node, as `engine/www/check.mjs` does. Page checks drive the page in headless Chrome
     through `www/play/live.mjs`, as a player does, and read what it shows. GitHub's
     `ubuntu-latest` runners ship Chrome, so nothing is downloaded. A check looks for the fact
     (the clan's civ in its panel, the win in the feed), not for exact wording, since each build
     words things its own way. Where a fact isn't found, the check is not met and the results say
     what it looked for.
  2. **Fixed starts.** Every check and puzzle starts from a set position, built by script from the
     base commit, not from a moment in a normal game. Each position has an army beside the clan
     the check needs, so no build's armies starve or surrender before the check is done.
  3. **Decision puzzles.** About 30 set positions, each with one choice that shows judgement.
     Each lists its good, defensible and poor outcomes, and a script plays the build's AI from the
     position and scores what happened: good 1, defensible 0.5, poor 0. They are mirrored, as
     `stages.py`'s trials are, so a fixed habit passes half at most, and about a third reward
     restraint, where taking the clan is the wrong move (the army would starve, or the capital is
     under threat). The eight trials in `stages.py` are the first eight. The owner signs off the
     puzzles and their answers before any build is graded.
  4. **Matches.** The build's AI plays the base commit's AI on the seven retro maps over fixed
     seeds, with as many seeds as fit the time limit. The result is a rating with a 90% interval,
     so a real gap can be told from luck. D7's scripted rival (`rival.rs`) stays as a second
     opponent.
  5. **Code review and the page's look.** One blind model read of the build's diff, as
     `code-review.md` has it, at medium effort, reported beside the scores but not counted in them.
     The page checks save a screenshot at each check's moment, the same moments for every build,
     and keep them with the results. A cheap model, Sonnet at low effort, looks at each build's
     screenshots beside the base commit's and rates whether each shows its fact clearly: clear 1,
     there but hard to find 0.5, missing or wrong 0. It sees the screenshots and the check's line,
     never the build's name, and its score is reported beside the others.

- **Step:** 1 rule checks: build-1 (engine) and build-2 (page). 2 fixed starts: build-1
  (`pick.mjs`, positions). 3 puzzles: build-3. 4 matches: build-4. 5 review and look: build-5.
- **Page:** the #648 run's `results.md`: a section per part, in this order, each with its
  scores; every page check's screenshot in `shots/`; `look.jsonl` rating each screenshot 1, 0.5
  or 0 beside the base's; `review.md` with its score marked "not counted".
- **Support:** each part's own proof: 1, a check not found prints what it looked for (build-1's
  test feeds it a page with the fact reworded and one with it missing); 2, `positions/*.json`
  rebuilt by `positions.mjs` on the base are byte-identical to the committed ones, and in each
  the needed army stands one step from its clan with a full pack; 3, `puzzles.json` has 30, the
  first eight are `stages.py`'s, mirrored pairs throughout, at least ten restraint, and the two
  fixed habits on the planner fix, rush (always take) and do-nothing (never move), each score at
  most half on the mirrored pairs; 4, the base against itself rates 0.5 exactly,
  the planner fix's interval excludes 0.5, and `rival.rs`'s D7 rows print beside the rating; 5,
  the review's prompt holds no branch, issue or arm name, and the look's input folder holds only
  the screenshots, renamed by check id, and the check lines (build-5 runs both locally, since the
  proving runs can't reach the token).
- **Met:** all five parts appear with their scores on one run, the scripted ones decide the line
  verdicts, and the two model scores are printed beside and not summed in. Not met if any part is
  missing or a model score enters the total.

## D2

The grader proves itself before it grades: it runs on the base commit, on three decoy AIs
(do-nothing, random, and one that sends every army at the nearest clan), and on #647 and #648.

- **Step:** build-5 (the decoys from build-4).
- **Page:** the `grade` runs on the base, the three decoys on the base, #647 and #648 (the six
  the line names), and beside them the planner fix and the three decoys on it (spec decision 16),
  listed in `calibration.md` with each run's link and its results folder.
- **Support:** the base's results fail the rule lines #547 adds, as `calibration.md` of #547 says
  the base must; #647 and #648 as AC5.
- **Met:** the six runs the line names exist and their results are summarised in one table with
  the planner fix's four. Not met if any of the six is missing.

## D3

Grading replaces the model page sessions, the model watch of the AI (P10) and the judged
moments. `grade.py`'s readings stay as supporting numbers.

- **Step:** build-5 (the docs), build-4 (the readings in the matches job).
- **Page:** `relay/bench/547/README.md` and `rubric.md` name the workflow as the grader;
  `grade-page.md` and `judge-moments.md` say they are replaced; the #648 run's results print
  `grade.py`'s readings in their own section, marked supporting.
- **Support:** the workflow has no job that runs `grade-page.md` or `judge-moments.md`.
- **Met:** as above. Not met if a replaced session still runs, or the readings are missing.

## D4

A benchmark issue names the fields and words its checks read, where it can, so that later
benchmarks need no guessing. #547's builds came before this, so its checks look for values.

- **Step:** build-1 (the format), build-2 (#547's page checks).
- **Page:** `relay/grade/README.md`'s "What a benchmark supplies" says a benchmark issue names
  each fact's field and words; `rules.json`'s checks carry `field` or `words` where given and
  `value` lookups for #547.
- **Support:** build-1's test of `facts.mjs`: a check with `field` reads only that field; with
  `words`, only those words; with neither, any field holding the value.
- **Met:** the format and the README say it, and #547's checks use values. Not met if #547's
  checks hard-code a build's wording.

## D5

The grader reads a benchmark's own files (its checks, puzzles and positions), so it serves
benchmarks other than #547 and can move with Relay to its own repo.

- **Step:** build-1, kept by every step.
- **Page:** `grep -rn '547' relay/grade/` finds nothing outside its tests and README examples;
  the workflow's `bench` input picks `relay/bench/<n>/grade/`.
- **Support:** build-1's test runs `rules.mjs` on a toy benchmark folder under
  `relay/grade/test/` with one position and one check.
- **Met:** as above. Not met when the grader names #547's clans, tiles or files in its code.
