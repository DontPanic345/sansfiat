# #743 review

Run on the same vendor as the work (Claude), because the other vendor was over its line or couldn't sign in.

## What I checked myself

- main has not moved; the engine is main's (no game code), so the judge is "not shown" (`judge.md`).
- `bash -n relay/grade/run-local.sh` failed (QA bug 1: an apostrophe inside `${BENCH:?…}`). Fixed by rewording the message;
  it now parses.
- Every `run:` block of `relay/grade/grade.workflow.yml` parses under `bash -n`. Jobs and gating read right: `plan` sets
  `models=true` only for a dispatch from `main`; `review` (opus, medium) and `look` (sonnet, low) are the only jobs that
  install or call `claude`, both in the `relay` environment; `results` runs when anything before it ends.
- `node --test relay/grade/*.test.mjs`: 40 pass, 3 skipped, 0 fail.
- calibration.md's AC4 table: rush on the planner fix meets #547's AI line (puzzles 0.600 against a bar of 0.61 is
  below, but the match interval's low end is 0.500, and calibration marks it "met"); random on the fix also reads "met".
  So the grader's verdict on the AI line can be won by a decoy. That is the Goal's "can't score well by rushing" failing in
  the place it matters most, not only in a rating.

## Why the merge waits for the owner

1. **The workflow can't land from Relay.** The GitHub App may not push `.github/workflows/`, so the grader sits as
   `relay/grade/grade.workflow.yml` and has never run on a GitHub runner. AC1, AC2 and D6 can't be shown until someone with
   `workflows` permission moves it to `.github/workflows/grade.yml`, adds `relay/grade/*.test.mjs` to ci.yml's
   `node --test` line, and dispatches it from main. This is a permission, not a build gap.
2. **Rushing pays.** On #547's merge 61af582 the rush decoy beats the merge on the puzzles (0.600 vs 0.583) and in the
   matches by a disjoint interval (0.577 [0.50, 0.65] vs 0.369 [0.29, 0.45]); on the planner fix it is above in the matches
   and one puzzle short on the puzzles. Two causes: the matches seat the build against the base's planner, which never
   defends a clan, so taking clans always pays; and stages.py's eight trials are all take wins, which rush gets for free,
   while five retro puzzles score alike for every planner. The fix is a design choice (a defending opponent in the
   matches, and puzzles retuned so restraint and take balance per habit), so it goes to the owner, not a quiet patch.
3. **D3:** P7t and P8t play from a normal pick and lose their army before the check on every head tried.
4. **D4:** the puzzles are unsigned, and builds are graded anyway.
5. **AC2:** locally the merge's critical path is 9.2 min, but the planner fix's is 20.5 min (its sweep is 19 min), and D5's
   salts are fixed at 4 rather than fitted to the time.

## Ledger

No line: the piece changes no rule of the game.
