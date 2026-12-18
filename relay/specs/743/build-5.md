# build-5: the workflow, the two model steps, the results and the proving runs

You put the grader in one GitHub Actions run: build the head once, run the scripted parts in
parallel, run the two model steps, write the results file with its screenshots, and commit it.
Then you prove it on the base, the three decoys, #647 and #648, and grade one head twice. Read
`relay/specs/743/spec.md` (decisions 8, 11, 12, 13, 16 and 17), `checks.md` whole, every earlier step's
summary, `relay/grade/README.md`, then `.github/workflows/ci.yml` and `relay.yml` (the toolchain
steps, the `relay` environment that holds the secrets, how the CLIs are installed),
`relay/vendors/claude.mjs` (how `claude -p` is given a model and effort) and
`relay/bench/547/code-review.md`. You change no game code and no Relay step.

## The lines you own

From `checks.md`, word for word:

- **Goal:** "A benchmark arm is graded in minutes on a GitHub runner, by script, with model judging
  kept to one code review and one look at the page's screenshots. The same build graded twice
  gives the same numbers, and a build can't score well by rushing armies at clans." Met: one run
  under 15 minutes, only the review and look jobs call a model, a second run's scripted scores
  equal the first's, and the rush decoy on the planner fix scores at most half on the mirrored
  pairs and below the planner fix on the puzzles and the matches.
- **AC1:** "One workflow run grades one branch head and writes its results file, with its
  screenshots, with no model step but the code review and the screenshot look." Met: the folder
  holds `results.json`, `results.md`, `shots/*.png` (one per page check, named by check id),
  `review.md` and `look.jsonl`, with a verdict for every owner line of #547; only the `review` and
  `look` jobs call `claude`.
- **AC2:** "Grading one build takes under 15 minutes on a GitHub runner." Met: the runs on
  #648's and #647's heads, each run alone, end under 15 minutes from the first job's start to
  the results commit, with the look's local minutes added after the page job.
- **AC3:** "Grading the same head twice gives the same scores." Met: two runs on #648's head give
  byte-identical scripted scores (rule and page verdicts, puzzle outcomes, the match rating and
  interval, D7, the readings); the model scores may differ.
- **AC4:** "The decoy AIs score below the base commit: a do-nothing AI fails the rule checks, and
  a random AI and a rush-every-clan AI score lower on the puzzles and the matches." Met (spec
  decision 16): the do-nothing decoy fails E10 on the base and on the planner fix; on the fix,
  random and rush score below the fix on the puzzles and the matches; on the base, below the
  base on every part where the base is above the floor, with any tie at the floor named.
- **AC5, confirmed:** "On the heads of #647 and #648, the page checks agree with their page grades
  on `bench/547-pages`, or the results say where and why they differ." Each run's `results.md`
  carries build-2's agreement table for its head, with the reasons.
- **D1, part 5:** "**Code review and the page's look.** One blind model read of the build's diff,
  as `code-review.md` has it, at medium effort, reported beside the scores but not counted in them.
  The page checks save a screenshot at each check's moment, the same moments for every build, and
  keep them with the results. A cheap model, Sonnet at low effort, looks at each build's
  screenshots beside the base commit's and rates whether each shows its fact clearly: clear 1,
  there but hard to find 0.5, missing or wrong 0. It sees the screenshots and the check's line,
  never the build's name, and its score is reported beside the others."
- **D2:** "The grader proves itself before it grades: it runs on the base commit, on three decoy
  AIs (do-nothing, random, and one that sends every army at the nearest clan), and on #647 and
  #648." Met: the six runs, in one table with the planner fix's four.
- **D3:** "Grading replaces the model page sessions, the model watch of the AI (P10) and the
  judged moments. `grade.py`'s readings stay as supporting numbers." Met: `README.md` and
  `rubric.md` of `relay/bench/547/` name the workflow as the grader, `grade-page.md` and
  `judge-moments.md` open with a line saying the workflow replaced them, and the workflow runs
  neither.

## What to build

1. **`.github/workflows/grade.yml`** (spec decision 13): `workflow_dispatch` with inputs `bench`
   (default `547`), `head`, `patch` (default empty), `decoy` (`none`, `nothing`, `random`, `rush`)
   and `models` (default on); and `push` to `grade/**`, reading the same fields from
   `relay/grade/request.json`. Jobs:
   - `build`: check out the grader (this repo at the run's commit) and the head into `head/`;
     `git apply` the `patch` if one is named, then `decoys.mjs apply` the decoy; build the wasm (`engine/build-web.sh`) and `sansfiat --release` with
     ci.yml's toolchain steps and `Swatinem/rust-cache`; upload `head/engine/www` (with `pkg/`) and
     the binary as an artifact.
   - In parallel after `build`: `rules`, `page` (Chrome is on the runner), `puzzles`, `cli` (the
     text view and `sweep --judge`), `matches` (it compiles its own examples).
   - `review`, from the start, beside `build`: `git diff BASE HEAD -- <bench.json's patch paths>`
     into a folder holding only that patch, the base tree at `BASE`, `code-review.md` and the
     issue's lines (`bench.json`); `claude -p --model opus --effort medium` with
     `code-review.md`'s prompt, the patch named `blind/change.patch`. No branch, issue, arm or
     decoy name reaches it.
   - `look`, after `page`: a folder holding the head's `shots/` and the base's (from
     `bench/<n>-grades`, the base's own run; the base grades first), each renamed by check id
     only, and each check's line; `claude -p --model sonnet --effort low` with
     `relay/grade/look.md`. It writes `look.jsonl`: a line a check, `{id, rating: 1|0.5|0, why}`.
   - `results`, after all: `relay/grade/results.mjs` joins the parts into `results.json` and
     `results.md`, commits `relay/bench/<n>/grades/<sha>[-<decoy>]/` to `bench/<n>-grades`
     (create it from the base on first use; `permissions: contents: write`), and uploads it.
   The two model jobs run in the `relay` environment for `CLAUDE_CODE_OAUTH_TOKEN`. That
   environment deploys only from `main` (spec-review read its branch policy), so they run only
   when `models` is on and the run is a dispatch from `main`
   (`github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/main'`); otherwise
   they are skipped and `results.md` says "model steps not run: the run is not from main". Put
   what each model job does in one script, `relay/grade/models.mjs review|look`, so the same
   commands run locally. The `results` job pushes with a rebase-and-retry loop, since runs end
   side by side and each writes only its own folder; the `matches` job applies the same
   `patch` and decoy before it compiles. Each job has a `timeout-minutes` of its budget plus two.
2. **`relay/grade/look.md`**: the look's prompt. For each check id: the base's screenshot, the
   build's, and the line the check proves; rate clear 1, there but hard to find 0.5, missing or
   wrong 0, by whether the build's screenshot shows the fact a player needs. It never names the
   build.
3. **`relay/grade/results.mjs`** and `grade.mjs results`: `results.md` opens with the head, the
   base, the patch, the decoy, the run's link and minutes, then: the owner lines of the
   benchmark, a verdict each (spec decision 6; the AI line by decision 17, with the bar from
   `bench.json`) with the checks under it and, for a check not met, what it looked for;
   the agreement table (AC5) where the bench has a page grade for the head; the puzzles (score,
   by kind, a line each, and "puzzles not signed off" while `signed` is null); the matches
   (rating, interval, Elo) and D7; `grade.py`'s readings as supporting; then, apart, the look's
   score and the code review's score, each marked "model, not counted".
4. **The docs** (D3): `relay/bench/547/README.md`'s "The grader" and `rubric.md`'s opening say
   the `grade` workflow grades each head and point at `relay/grade/README.md`; `grade-page.md`
   and `judge-moments.md` open with one line saying the workflow replaced them. Finish
   `relay/grade/README.md`: how to grade a head (dispatch, or push a `grade/` branch), what each
   job does, the results folder, and "What a benchmark supplies".

## The proving runs

Push `grade/743-<name>` branches from this branch's head, each with its `request.json`, and wait
on the runs with `gh run watch` (one call a run). Eleven runs, models off (they can't reach the
token): the base `fe5fe53` first, alone; then side by side `nothing`, `random` and `rush` on the
base, the planner fix (`61af582` with `patch` `relay/bench/547/planner-fix.diff`), `nothing`,
`random` and `rush` on the planner fix, and #648 `fc8e955` for the second determinism run; then,
once those end, #647 `e702fe6` alone and #648 alone, which are AC2's timed runs, so the queue of
the others doesn't count against them. Delete the `grade/743-*` branches when they end.

Then run the two model steps here, as the jobs would: `node relay/grade/models.mjs review` on
#648's patch and `node relay/grade/models.mjs look` on #648's and the base's committed shots,
timing each, and commit `review.md` and `look.jsonl` into #648's results folder on
`bench/547-grades` with a line in its `results.md` saying they were run locally. The look's
minutes go on AC2's critical path (`checks.md`, AC2).

If a push can't start a run (the token can't trigger workflows), say so in `calibration.md` and run the same jobs'
commands here in order, timing each, and leave the workflow's first real run to the owner's
dispatch after the merge; that is a stopgap, and the result names it.

Write `relay/specs/743/calibration.md`: a row a run (its link, minutes, each job's minutes,
the line verdicts, the puzzle score, the rating and interval, D7, the look and review scores),
the two #648 runs' scripted scores diffed, AC4's table (each decoy beside the AI it replaces, on
the base and on the planner fix, with the ties at the floor named), and the AC5 table for both
heads. Fix what the runs
show is wrong in the earlier steps' code at its root, and say what you fixed.

## Size

About 6 files and 700 lines, plus the docs (`models.mjs` is the sixth). The runs take most of
the session's time: start each group together and wait once a run.
