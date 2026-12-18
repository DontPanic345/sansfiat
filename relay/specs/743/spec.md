# #743: a fast, cheap grader for benchmarks

## What it delivers

One GitHub Actions run grades one branch head of a benchmark and writes its results file and
screenshots, in under 15 minutes, by script. Only two steps use a model: a blind code review
(Opus medium, reported beside the scores, not counted) and a look at the page's screenshots
(Sonnet low). The first benchmark it grades is #547 (win a clan with a warrior). It replaces the
Opus high page sessions (`grade-page.md`), the model watch of the AI (P10) and the judged moments
(`judge-moments.md`); `grade.py`'s readings and D7 stay as supporting numbers.

The piece changes no game code and no Relay step. Everything new is under `relay/grade/` (the
grader, generic), `relay/bench/547/grade/` (#547's checks, positions and puzzles) and
`.github/workflows/grade.yml`, with one line of `ci.yml` to run the grader's own tests.

## The shape: Henry Ford

The piece's `Build: sol medium` line pins every build to Sol medium. So nothing the plan leaves
open can wait for an Opus canvas: this spec settles the formats, the check list, the puzzle
catalogue and the match method here, and each build is a `ford` with an exact done. Where a step
still meets something only running settles (the copy of a pick plays like the pick; a fact's
words on a build's page; how many match games fit), its brief names the proof and the fallback.

| Step | Area | Leaves for the next |
|---|---|---|
| build-1 | The harness under Node, the pick copier, #547's positions, the engine rule checks | `sim.mjs`, the position and check formats, `rules.json` |
| build-2 | The page checks in headless Chrome, the text view, the stage tests, the judge's Reach row; agreement with `bench/547-pages` | `page.mjs`, the page half of `rules.json`, `pages.md` |
| build-3 | The puzzles: format, runner, the 30, `puzzles.md` for the owner | `puzzles.mjs`, `puzzles.json` |
| build-4 | The matches, the graft of the base planner, the decoys, D7 and `grade.py` folded in, the AI line's bar | `matches.mjs`, `matches.rs`, `decoys.mjs` |
| build-5 | The workflow, the two model steps, the results file, the proving runs | `grade.yml`, `results.mjs`, `calibration.md` |

## What running settled here

- **The base planner grafts into a build.** `git show fe5fe53:engine/core/src/units/ai.rs` copied
  to `units/ai_base.rs` with `pub mod ai_base;` beside `mod ai;` in `units/mod.rs` passes
  `cargo check` on #647's head (e702fe6) and #648's (fc8e955). So a match can seat the build's
  planner against the base commit's in one world, under the build's rules.
- **Games are cheap.** `sansfiat bench --after 100` on #648's head, 4 cores: small 2 runs its
  pre-game in 0.66 s and 6 ms a turn; medium 8 1.2 s and 11 ms; large 8 3.6 s and 37 ms. Three
  hundred 200-turn games fit in a few minutes on four cores.
- **`sweep --judge --json` takes 211 s** on #648's head on 4 cores, so D8 of #547 (the Reach
  control) is checked by running it in its own job, reading `maps[].…reach` rows.
- **Positions can be staged on the page and under Node at the base.** `Sim.stage(spec)` builds a
  `StageSpec` world in wasm and the page's `game.stage(spec)` shows it (`www/main.js`); the AI
  plays every unled civ there (`Config.ai` defaults on). `Sim.stage_test(json)`, `test_step` and
  `test_state` play a stage test with the AI off; `Sim.tests()` lists the build's tests. A
  `StageSpec` with `retro` gives the real pick, but its `armies` and clans' `civ` index only the
  civs the spec itself founds, so a retro pick can't be given an army at the base. A position is
  therefore a **copy** of a retro pick as a `map` stage (below).
- **Orders go through `act` only for the led civ** (`world.rs` validate: "that civ is not
  yours"), which decides how a match seats its planners (build-4).

Spec-review ran these on the same runner (4 cores):

- **The `relay` environment deploys only from `main`** (its one branch policy is `main`). A run
  started by a push to `grade/**` can't read `CLAUDE_CODE_OAUTH_TOKEN`, and before this piece
  merges no run can come from `main`. So the proving runs grade with the model jobs off, and the
  two model steps are proved by build-5 running the same script locally (decision 13).
- **`grade.py`'s probe takes 22 s on small 2 and 39 s on large 8** on #648's head (300 turns
  from the pick, the example compiled), one map after another, so the seven maps are about
  3 minutes alone. It also plays D7's 42 games itself unless given `--no-rival`, and the staged
  trials unless `--no-stages`. Run as the brief first had it (D7 beside a whole `grade.py`), the
  matches job plays D7 twice and can't fit 6 minutes. Decision 14 now splits it per map.
- **A release build of `sansfiat` on #648 takes 61 s** with the cargo registry warm. The wasm
  build is about as long, so the `build` job's 6 minutes hold with `rust-cache`.
- **Every decoy on the base's rules is a habit in a world where no army wins a clan.** On the
  base the take puzzles score poor for every AI, and calibration.md has the base at 0 of 8 on
  the staged trials, so a rush planner there can't show whether the grader would reward rushing.
  Decisions 10 and 16 grade the decoys on the planner fix as well.

## Decisions (the owner can overrule each on the PR)

1. **A position is a `StageSpec` copy of a retro pick, made on the base commit.** `relay/grade/pick.mjs`
   runs the base's wasm (`new Sim(seed, radius)` to the pick, `state()`), and writes the map's
   text (`map::ascii`'s glyphs), its food, rivers, sources and trails, each clan's home, tiles,
   people, market and civ, and each civ's capital (spec `civs`, in civ id order, so the page names
   them Red, Blue, Gold as at the pick), then the position's own armies, scouts and stores. Design
   says a fixed start is "built by script from the base commit": this is that script. What the
   copy loses (leanings, settlements, the pre-game's history) is measured once in build-1.
2. **Every build reads the base commit's `StageSpec`.** A build that breaks it fails every
   staged check, and the results say "the position didn't stage" with the error.
3. **Engine rule checks run as stage tests, the AI off** (`Sim.stage_test`), so no rival
   interferes with a rule. **Page checks stage the same position with the AI on**
   (`game.stage`), as a player meets it, at sites at least six steps from any rival capital so
   no rival army reaches them in the check's turns.
4. **The page is driven with live.mjs's own primitives, not live.mjs.** Design says page checks
   drive the page "through `www/play/live.mjs`"; live.mjs starts only from a seed or a save and
   has no way to stage a world. `relay/grade/page.mjs` imports the build's `www/play.mjs`
   (`open`, `click`, `command`, `button`, `stepper`, `press`, `shot`) and `game.stage`,
   `game.inspect`, `game.list`, `game.ui`, which is what live.mjs calls, and reads the panel, the
   feed, the bar and the alerts as live.mjs prints them.
5. **A fact is a value, then words.** A check names its fact as data: a clan's civ, an id, a
   civ's page name, a number. It looks for that value in `game.inspect`'s JSON (any field) or the
   text (the panel, the feed, the text view), never a sentence. Where a benchmark issue names a
   field or words, the check uses them (`"field"`, `"words"`); #547's checks look for values,
   with a short synonym list only where the fact is a phrase ("one more turn": `turn` beside the
   clan and the civ). A fact not found is not met, and the results give what was looked for and
   where.
6. **Line verdicts.** Each owner line has one or more scripted checks. Met 2 when every check is
   met, partly 1 when some are, not met 0. This matches `results.md`'s scale.
7. **Puzzles have fixed deadlines.** Each puzzle carries its own deadline, set once from a
   scripted run on #547's merge with the planner fix (stages.rs's reference plus its slack of 4),
   so a build's score doesn't move the bar. The eight trials of `stages.py` keep their worlds
   and are the first eight; the other 22 are on the retro maps (build-3's catalogue).
8. **The owner's sign-off is a field.** `puzzles.json` has `"signed": null`; the owner writes the
   date there on the PR. Until then every results file prints "puzzles not signed off" beside the
   puzzle score, and nothing is added to `relay/bench/547/results.md`. The piece's own runs on
   the base, the decoys, #647 and #648 prove the grader; they are not the benchmark's grades.
9. **Matches are duplicate games.** On each retro map, for each seat and each of a fixed list of
   salts (one extra roll of the world's rng at the pick, as `sweep --judge --floor` does), two
   games 200 turns past the pick: the seat on the build's planner, and the same seat on the base
   planner (every other seat is on the base planner in both). A seat scores 1 when its Standing
   share at the end beats its share in the twin by more than 0.005, 0 when it falls short by as
   much, 0.5 between. The rating is the mean score with a 90% interval by bootstrap over
   (map, salt), also given as an Elo gap, `400·log10(p/(1−p))`. The base graded against itself
   plays identical twins and rates exactly 0.5, which is the method's own check.
10. **A decoy is a planner swapped into any head**: do-nothing (every decision dropped: no
    gift, claim, muster or order), random (each army to a random tile within its march, by a hash
    of turn, civ and unit, never `w.rng`), and rush (each army, every turn, to the nearest clan
    home not its civ's, away from capitals, as `rival.rs`'s `nearest`). Random and rush keep the
    planner's gift, claim and muster and replace only the armies' moves, so they differ from the
    planner only where the armies go. `relay/grade/decoys.mjs apply NAME ENGINE_DIR` wraps the
    head's `plan_with` (renamed, with a `plan_with` that filters its decisions through the decoy),
    so one decoy serves the base and the planner fix alike; a head with no `fn plan_with(` in
    `units/ai.rs` gets "the decoy doesn't apply". The workflow's `decoy` input applies it. The
    do-nothing decoy fails the AI floor check (E10: an AI army one step from an open clan wins it).
11. **Determinism.** "The same scores" means the scripted scores: rule and page check verdicts,
    puzzle outcomes, the match rating and its interval, D7 and `grade.py`'s readings. The two
    model scores are reported beside them and may differ between runs.
12. **Results.** The workflow commits `relay/bench/<n>/grades/<sha>[-<patch>][-<decoy>]/`
    (`results.json`, `results.md`, `shots/`, the code review, the look's ratings) to the branch
    `bench/<n>-grades`, and uploads the same folder as the run's artifact. Runs finish side by
    side, so the commit rebases and retries its push (each run writes its own folder). The base
    commit is graded first: its screenshots are what the look compares each build's with.
13. **Triggers.** `workflow_dispatch` with inputs `bench`, `head` (a ref or SHA), `patch` (a
    path in the grader's tree applied to the head with `git apply`, or empty), `decoy` (`none`,
    `nothing`, `random`, `rush`) and `models` (on by default), for use from main; and `push` to
    `grade/**` branches, reading the same fields from `relay/grade/request.json` in the pushed
    commit, so the piece can run the workflow before it merges (a dispatch needs the file on the
    default branch). The model jobs run only on a dispatch from `main`, since the `relay`
    environment that holds the token deploys only from `main`; on any other run they are skipped
    and `results.md` says "model steps not run: the run is not from main". `patch` is how the
    planner fix (`61af582` with `relay/bench/547/planner-fix.diff`) is graded as a head.
14. **D7 of `rubric.md` and `grade.py`'s readings run in the matches job**, as supporting
    numbers, with `grade.py` itself unchanged: one `grade.py --maps SIZE:SEED --no-rival
    --no-stages` per map in parallel (the probe example compiled once first), D7's 42 `rival.rs`
    games in the grader's own pool beside the matches, and one `grade.py --read … --rival-read …`
    to score them. Its staged trials are puzzles 1 to 8, so it doesn't play them again. The judged
    moments and the model page session are gone.
15. **The text view half of #547's D7 line** (each clan's civ, the freed clan's one more turn) is
    read from `sansfiat play` on small 2 with `--no-fight`, Red's army sent from the capital to the
    nearest rival home its supply reaches (found on the base, as the #648 page grade did). A text
    view can't show a staged world, since a stage isn't a save. Where the build's game never frees
    the clan, the check is "not reached" and the results say so; it doesn't count as not met.
16. **Design says the decoys score below "the base commit".** Read literally, on the base's own
    rules, that comparison can't tell a rushing build from a good one: no army wins a clan there,
    so a rush planner only walks. The Goal asks that "a build can't score well by rushing armies
    at clans", which bites only where an army does win a clan. So each decoy is graded twice: on
    the base (the literal comparison of AC4, kept and reported) and on the planner fix (the
    `patch` of decision 13), where it replaces a planner that wins clans. AC4 and the Goal are met
    when every decoy scores below the planner fix on the puzzles and the matches (and do-nothing
    fails E10 on both), and below the base commit on every score where the base isn't already at
    the floor; where the base scores 0 on a part, the results say the comparison is a tie at the
    floor rather than hide it.
17. **#547's AI line (its D6) takes its verdict from the scripted parts**, since P10's watch is
    gone. Not met when E10 (the floor) isn't met. Met when E10 is met, the puzzle score is at
    least the bar and the match interval's low end is above 0.5; partly when E10 is met and only
    one of those holds. `grade.py`'s D6 readings can then lower it, as `rubric.md`'s "The line's
    verdict" has support lower a page check. The bar starts at 0.75 of the puzzles; build-4 sets
    it from the controls' scores (the planner fix met, the merge below met, every decoy below) and
    writes it in `bench.json` (`verdicts.puzzles`).

## Unsettled, and who holds it

| What | Proof | Step |
|---|---|---|
| The pick copy plays like the pick | On the base, the copy and the real pick 50 turns all-AI on small 2 and medium 8: clan people within 10%, no clan starves in the copy that doesn't in the pick by turn 10 | build-1 |
| Each page fact's text on #647 and #648 | The page checks agree with `bench/547-pages`' verdicts on both heads, or the difference is named and explained | build-2 |
| The 22 new puzzles' sites and deadlines | Each plays to a different outcome on the planner fix and on the rush decoy, or is replaced | build-3 |
| Salts that fit the time | The matches job ends in 6 minutes on a 4-core runner; the 90% interval on the planner fix excludes 0.5 | build-4 |
| The AI line's puzzle bar | The planner fix meets #547's AI line, the merge doesn't, and no decoy does (decision 17) | build-4 |
| Whether rushing pays in the matches | Rush on the planner fix rates below the planner fix; if it doesn't, the results say the puzzles alone hold the Goal | build-4 |
| The whole run under 15 minutes | The workflow's wall time on #648's head, run alone, plus the look's minutes from build-5's local run | build-5 |

## The play step

The piece has no `Play` line. The map where its checks bite is small 2: the page checks, the
text view and the positions the page grades used all sit there.

## Files

| Path | Holds | Step |
|---|---|---|
| `relay/grade/README.md` | How to grade a head; the formats; what a benchmark supplies | 1, grown by each |
| `relay/grade/sim.mjs` | Load a build's wasm under Node; stage, step, inspect, list, test | 1 |
| `relay/grade/facts.mjs` | Find a value in JSON or text; the synonym list | 1 |
| `relay/grade/pick.mjs` | A retro pick as a `StageSpec`, from the base's wasm | 1 |
| `relay/grade/rules.mjs` | Run a benchmark's engine checks | 1 |
| `relay/grade/grade.mjs` | The entry: `rules`, `page`, `puzzles`, `matches`, `results` | 1, grown by each |
| `relay/grade/grade.test.mjs` | The grader's own tests (facts, formats, scoring) | 1, grown by each |
| `relay/grade/page.mjs` | The page checks | 2 |
| `relay/grade/puzzles.mjs` | The puzzle runner and scoring | 3 |
| `relay/grade/matches.mjs`, `matches.rs` | The match runner and its rating | 4 |
| `relay/grade/decoys.mjs`, `relay/grade/decoys/*.rs` | The three decoy planners, applied to any head | 4 |
| `relay/grade/look.md`, `results.mjs` | The look's prompt; the results file | 5 |
| `.github/workflows/grade.yml` | The run | 5 |
| `relay/bench/547/grade/positions.mjs`, `positions/*.json` | #547's positions and the script that makes them | 1, 3 |
| `relay/bench/547/grade/rules.json` | #547's checks, engine and page | 1, 2 |
| `relay/bench/547/grade/puzzles.json`, `puzzles.md` | The 30 puzzles, and their sheet for the owner | 3 |
| `relay/bench/547/grade/bench.json` | The benchmark's base commit, maps, issue lines, opponent and the patch's paths | 1 |

## What the review plays and measures

- Reads `calibration.md` and opens the committed results of the eleven proving runs on
  `bench/547-grades`: the times, the two #648 runs' scripted scores, the decoys beside the base
  and beside the planner fix, the AC5 table.
- Grades one head no build graded, on the workflow, by pushing a `grade/` branch (#547's merge
  `61af582`, with no patch), and checks it lands where #547's `calibration.md` says: every rule
  line met, the AI line below met (the planner fix's run, already made, meets it).
- Opens three screenshots and build-5's local look ratings, and the review's prompt folder, to
  see that neither model step was told the build's name. The model jobs' first run on the
  workflow is the owner's first dispatch from `main` after the merge; the PR says so.
