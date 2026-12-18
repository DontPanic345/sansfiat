# build-4: the matches, the decoys, D7 and the readings

You build the matches: the build's planner against the base commit's on the seven retro maps,
rated with a 90% interval; the three decoy planners; and you fold D7 (`rival.rs`) and
`grade.py`'s readings into the same job. Read `relay/specs/743/spec.md` (its "What running
settled here" and decisions 9, 10, 14, 16 and 17), `relay/grade/README.md`, then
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
the decoys and show the match half, on the base and on the planner fix (spec decision 16):
random's and rush's ratings lie below the planner fix's on the fix, and below 0.5 on the base
where the base planner is above the floor.

The Goal's part: "a build can't score well by rushing armies at clans." Rush on the planner fix
rates below the planner fix in the matches; if it doesn't, say so plainly in `matches.md` (the
puzzles then hold the Goal alone, and the results say so). Never tune the matches to make it so.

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
5. **The readings** (spec decision 14): `grade.py` unchanged, one `grade.py ENGINE --maps
   SIZE:SEED --no-rival --no-stages --out DIR/SIZE-SEED` per map in parallel, after the probe
   example is compiled once (parallel `cargo run`s of a built example share the target); then one
   `grade.py --read DIR/*/*.jsonl --rival-read rival.jsonl` scores the probes and D7's games
   (step 4 writes `rival.jsonl` in `rival.rs`'s lines). Fold only its output in; don't rewrite it.
   Spec-review timed its probe at 22 s on small 2 and 39 s on large 8.
6. **The decoys** (spec decision 10): `relay/grade/decoys.mjs apply NAME ENGINE_DIR` and one
   Rust file a decoy under `relay/grade/decoys/`. It copies the decoy's file into `units/` and
   renames the head's `fn plan_with(` to the planner's own name, adding a `plan_with` with the
   same signature that calls it through a `give` the decoy filters: nothing drops every decision;
   random and rush keep the gift, claim and muster, replace each army's move, and give a move to
   each army the planner left without one. Random picks a tile within the army's march by a hash
   of turn, civ and unit id (never `w.rng`, so the world's rolls stay the head's); rush picks the
   nearest clan home not its civ's, away from capitals, as `rival.rs`'s `nearest`. It must apply
   and build on the base `fe5fe53` and on the planner fix (`61af582` with `planner-fix.diff`);
   a head without `fn plan_with(` in `units/ai.rs` gets "the decoy doesn't apply". build-3 may
   have left first versions in `relay/grade/decoys/`: keep their behaviour.
   The graft (step 1) copies `BASE`'s `ai.rs` unpatched, so in a decoy's matches every other
   seat still plays the true base planner.
7. **`grade.mjs matches`** runs all three (matches, D7, readings) in parallel across the cores and
   prints JSON lines and a summary. The two twins of a game share everything to the pick: where
   `World` clones, play the pre-game once and fork at the pick, which saves about a third of the
   games' time.
8. **The AI line's bar** (spec decision 17): with build-3's puzzle table and your ratings on every
   control, set `verdicts.puzzles` in `bench.json` so the planner fix meets #547's AI line, the
   merge doesn't, and no decoy does, and write the rule in `relay/grade/README.md`. Start at
   0.75. If no bar does all three, say which control lands wrong and why in `matches.md`, and
   keep 0.75.

## What works, and how you prove it

- **The salts that fit.** The matches job, with the build compiled (count the compile), D7 and
  the readings, ends within 6 minutes on a 4-core runner (this runner is one: time it). Start
  with salts 0 to 3 and add while it fits; fix the list in the benchmark's `bench.json`
  (`matches: {salts: [...], after: 200}`) so every build plays the same games.
- **The method's own checks**, on the base `fe5fe53`, #547's merge `61af582`, the planner fix
  (the merge with `relay/bench/547/planner-fix.diff`), #647 `e702fe6`, #648 `fc8e955`, and the
  three decoys on the base and on the planner fix: the base rates exactly 0.5 with every game a
  tie; the planner fix's interval excludes 0.5 (if it doesn't, add salts until it does or the
  time runs out, and say which); on the fix, random's and rush's ratings lie below the fix's; on
  the base, their intervals lie below 0.5, or the table says the base planner is at the floor
  there. Twice on #648: identical. Write the table, a row a build (rating,
  interval, Elo, games, D7's two readings, minutes), in `relay/specs/743/matches.md`.

## Size and what the next steps rely on

About 7 files and 700 lines. build-5 runs `grade.mjs matches` in its own job and runs
`decoys.mjs apply` when the workflow's `decoy` input names one, after any `patch`; `bench.json`
holds the salts and the AI line's bar.
