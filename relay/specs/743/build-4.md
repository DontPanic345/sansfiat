# build-4: the matches, the decoys, D7 and the readings

You build the matches: the build's planner against the base commit's on the seven retro maps,
rated with a 90% interval; the three decoy planners; and you fold D7 (`rival.rs`) and
`grade.py`'s readings into the same job. Read `relay/specs/743/spec.md` (its "What running
settled here" and decisions 9, 10 and 14), `relay/grade/README.md`, then
`relay/bench/547/rival.rs`, `probe.rs`, `grade.py` (how it copies an example into a build and
runs it), `checks.json` (D7's thresholds) and `calibration.md`. You change no game code and no
Relay step.

## The lines you own

From `checks.md`, word for word, D1 part 4: "**Matches.** The build's AI plays the base commit's
AI on the seven retro maps over fixed seeds, with as many seeds as fit the time limit. The result
is a rating with a 90% interval, so a real gap can be told from luck. D7's scripted rival
(`rival.rs`) stays as a second opponent." Proof: the base against itself rates 0.5 exactly; the
planner fix's interval excludes 0.5; `rival.rs`'s D7 readings print beside the rating.

D3's part: "`grade.py`'s readings stay as supporting numbers." Proof: the matches job prints
`grade.py`'s readings, marked supporting.

AC4's part: "The decoy AIs score below the base commit: a do-nothing AI fails the rule checks,
and a random AI and a rush-every-clan AI score lower on the puzzles and the matches." You make
the decoys and show the match half: random's and rush's 90% intervals lie below 0.5.

AC3's part: the matches twice on one head give an identical rating and interval.

## What to build

1. **The graft**, done by `relay/grade/matches.mjs` in the build's worktree before it compiles:
   copy the base's planner, `git show BASE:engine/core/src/units/ai.rs`, to
   `engine/core/src/units/ai_base.rs`, add `pub mod ai_base;` after `mod ai;` in
   `units/mod.rs`, and in the copy only, drop `ai()`'s `!w.config.ai` gate so it runs when the
   build's `ai` step is off. Running settled that this compiles on #647's and #648's heads. Where
   a build's tree doesn't compile with it, the matches are "not played: the base planner doesn't
   graft", with the compiler's first error, and D7 still runs.
2. **`relay/grade/matches.rs`**, copied into the build's `engine/core/examples/` as
   `grade_match.rs` and run with `cargo run --release -p engine --example grade_match -- SIZE SEED
   SEAT SALT build|base AFTER`. From `World::new` to the pick; at the pick, `ChooseCiv` for the
   seat's civ (1-based, civ id order) and the salt's extra rolls of `w.rng` (as `sweep --judge
   --floor` adds one: read how in `engine/cli/src/sweep_judge.rs` at the base); set
   `w.config.ai = false`. Each turn: the seat plans with the build's `units::plan` (`build`) or
   `units::ai_base::plan` (`base`), its decisions given through `w.act` as `rival.rs` does; then
   `units::ai_base::ai(w)` plans every other civ with the base planner; then `EndTurn`. After
   AFTER turns, or the end, print one JSON line: the seat's civ, every civ's Standing, the seat's
   share and place.
3. **The rating**: for each map, seat and salt, the twin games `build` and `base` (the `base`
   twin is the same game for every build, but it runs under the build's rules, so run it per
   build). Score 1 when the `build` seat's share beats the `base` twin's by more than 0.005, 0 when
   it trails by as much, 0.5 between. The rating is the mean, with a 90% interval by bootstrap
   over (map, salt) clusters, 2000 resamples from a fixed seed, and the Elo gap
   `400·log10(p/(1−p))` (capped at ±800). Seven maps × each map's seats × the salts; AFTER 200.
4. **D7**: run `rival.rs` as `grade.py` does (every seat, `ai` and `greedy`, 200 turns) and
   report its two readings against `checks.json`'s thresholds, as now.
5. **The readings**: run `grade.py` on the build as it is run now, and keep its JSON. Fold only
   its output in; don't rewrite it.
6. **The decoys**: `relay/grade/decoys/nothing.diff`, `random.diff` and `rush.diff`, each a patch
   to the base's `engine/core/src/units/ai.rs` that replaces `plan_with`'s army orders (spec
   decision 10): nothing returns at once; random sends each army to a tile within its march, chosen
   by a hash of turn, civ and unit id (never `w.rng`, so the world's rolls stay the base's);
   rush sends each army to the nearest clan home not its civ's, away from capitals, as `rival.rs`'s
   `nearest`. Each applies with `git apply` on the base and builds.
7. **`grade.mjs matches`** runs all three (matches, D7, readings) in parallel across the cores and
   prints JSON lines and a summary.

## What works, and how you prove it

- **The salts that fit.** The matches job, with the build compiled (count the compile), D7 and
  the readings, ends within 6 minutes on a 4-core runner (this runner is one: time it). Start
  with salts 0 to 3 and add while it fits; fix the list in the benchmark's `bench.json`
  (`matches: {salts: [...], after: 200}`) so every build plays the same games.
- **The method's own checks**, on the base `fe5fe53`, the planner fix (#547's merge `61af582`
  with `relay/bench/547/planner-fix.diff`), #647 `e702fe6`, #648 `fc8e955` and the three decoys:
  the base rates exactly 0.5 with every game a tie; the planner fix's interval excludes 0.5 (if
  it doesn't, add salts until it does or the time runs out, and say which); random's and rush's
  intervals lie below 0.5. Twice on #648: identical. Write the table, a row a build (rating,
  interval, Elo, games, D7's two readings, minutes), in `relay/specs/743/matches.md`.

## Size and what the next steps rely on

About 6 files and 600 lines. build-5 runs `grade.mjs matches` in its own job and applies a decoy
patch when the workflow's `decoy` input names one; `bench.json` holds the salts.
