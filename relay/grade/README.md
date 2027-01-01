# The grader

Grades one build of the game against a benchmark's owner lines, by script. It reads a benchmark's own
files (its checks, positions and later its puzzles), so it serves any benchmark, and holds nothing of
one: `grep -rn '547' relay/grade/` finds only tests and the examples below. A benchmark is a folder
(`relay/bench/<n>/grade/`); the first is `relay/bench/547/grade/`.

```
node relay/grade/grade.mjs rules --bench relay/bench/547/grade --engine DIR [--out DIR]
```

`DIR` is a checkout's `engine/`, built with `engine/build-web.sh` (so `DIR/www/pkg` exists). `rules`
prints one JSON line per engine check, `{id, line, met, looked, found, error?}`, then
`{"lines": {…}}`, the verdict of every owner line the checks touch (met 2, partly 1, not met 0), and
writes both to `OUT/rules.json`. The same head twice gives the same JSON: nothing in it is a time or a
random draw. The other commands are below.

| File | What |
|---|---|
| `sim.mjs` | Loads a build's wasm; `stage`, `test`, `state`, `view`, `inspect`, `list`, `events`, `act`, `endTurn`. A call that can throw returns `{error}`, so one broken build fails one check |
| `facts.mjs` | `findValue`, `findField`, `findWords`, and `resolve(fact, sources)`: a fact to `{met, looked, found}` |
| `pick.mjs` | `copyPick(engineDir, size, seed)`: a retro pick as a `StageSpec` |
| `geo.mjs` | Distances, neighbours, land and paths over a `layout()` |
| `rules.mjs` | Runs a benchmark's `engine` checks |
| `puzzles.mjs` | The decision puzzles: stage, play, score (`node grade.mjs puzzles --bench DIR --engine DIR [--only ids] [--out DIR]`) |
| `shots.mjs` | One screenshot of each puzzle's position on a build's page, for the owner's sheet |
| `matches.mjs`, `matches.rs` | The matches, D7 and `grade.py`'s readings (below) |
| `decoys.mjs`, `decoys/*.rs` | `node decoys.mjs apply nothing\|random\|rush ENGINE_DIR` swaps a decoy planner into a head's `units/ai.rs` |
| `grade.mjs` | The entry |
| `fidelity.mjs` | Plays a pick and its copy side by side: `node fidelity.mjs ENGINE_DIR small:2 medium:8` |
| `test/` | A mock engine and a toy benchmark for the grader's own tests |

## How to grade a head

One run of the `grade` workflow (`relay/grade/grade.workflow.yml`, which lives in `.github/workflows/grade.yml`) grades one
head and writes its results folder.

- **Dispatch** (from `main`, the only place the two model jobs can read the `relay` environment's token): Actions, `grade`,
  Run workflow, with `bench` (the number, required: the grader names no benchmark), `head` (a branch, tag or commit), `patch` (a path in the grader's
  tree, applied to the head with `git apply`, or empty), `decoy` (`none`, `nothing`, `random`, `rush`) and `models` (on).
- **Push a `grade/<name>` branch** whose `relay/grade/request.json` holds `{"bench": "547", "head": "SHA", "patch": "", "decoy": "none"}`.
  The same jobs run, with the model jobs skipped (a push can't read the token), and `results.md` says "model steps not run:
  the run is not from main". Delete the branch when the run ends.
- **Grade the base first**: the look compares each head's screenshots with the base's own run (`relay/bench/<n>/grades/<base>/shots/`
  on `bench/<n>-grades`).
- **On one machine**, when a run can't start: `BENCH=<n> relay/grade/run-local.sh HEAD PATCH|- DECOY|- ROOT` runs the jobs below in order,
  timed, and writes the same folder under `ROOT/out/`; `node relay/grade/models.mjs review|look` runs the two model steps.

| Job | Does | Budget (min) |
|---|---|---|
| `plan` | reads the inputs or `request.json`, resolves the head, names the results folder `<sha7>[-<patch>][-<decoy>]` | 1 |
| `build` | checks out the head into `head/`, `grade.mjs prepare` (the patch, then the decoy), `build-web.sh` and `cargo build --release -p sansfiat`; uploads `www/` and the binary | 6 |
| `rules`, `page`, `puzzles`, `cli` | `grade.mjs rules`, `page` (saves `shots/<id>.png`), `puzzles`, `cli` (the text view and `sweep --judge`) on the build | 2, 3, 3, 8 |
| `matches` | applies the patch and decoy to its own checkout, compiles the examples, plays the matches, D7 and `grade.py`'s readings | 6 (11 for the planner fix) |
| `review` | `models.mjs review`: Opus at medium effort reads `git diff BASE` of the patch paths in a folder that holds only that patch, the base tree, `code-review.md` and the lines | 10 |
| `look` | `models.mjs look`: Sonnet at low effort rates each page check's screenshot beside the base's, with `look.md`, as 1, 0.5 or 0 | 5 |
| `results` | `grade.mjs results` joins the parts; commits `relay/bench/<n>/grades/<folder>/` to `bench/<n>-grades` (rebase and retry) and uploads it | 3 |

Each job's `timeout-minutes` is its budget plus two. `review` and `look` run in the `relay` environment, only when `models` is on and the run is a
dispatch from `main`. Only those two call a model.

## The results folder

`relay/bench/<n>/grades/<folder>/` on `bench/<n>-grades`, and the run's artifact:

| File | Holds |
|---|---|
| `results.md` | The head, base, patch, decoy, run and minutes; the owner lines with a verdict each and what a check not met looked for; the agreement with the page grade where the bench has one for the head (`agreement.json`); the puzzles; the matches; D7 and the readings, supporting; then, apart, the look's score and the code review's, each "model, not counted" |
| `results.json` | `scores` (every verdict, puzzle outcome, the rating and interval, D7 and the readings: the same head graded twice gives the same `scores`), then `model` and `times`, which may differ |
| `shots/<id>.png` | One screenshot a page check, at its fixed moment |
| `review.md`, `look.jsonl` | The code review (its last line `Score: N/6`) and the look's `{id, rating, why}` a check |

A line's verdict is met 2, partly 1, not met 0 over its checks (decision 6); the Goal is the weakest of the other lines; the AI line
(`D6`) is E10 met, then the puzzle bar (`bench.json` `verdicts.puzzles`) and a match interval above 0.5, both met, one partly, neither
not met (decision 17), lowered by `grade.py`'s D6 readings.

## What a benchmark supplies

Under `relay/bench/<n>/grade/`:

- `bench.json`: `{base, maps, baseTests, lines, synonyms, patch}`. `base` is the commit the positions are
  built on; `maps` are the retro maps `[size, seed]`; `baseTests` the stage tests the base has (the
  new ones are a build's); `lines` the owner's lines word for word (`Goal`, `AC1…`, `D1…`); `synonyms`
  the words a phrase fact may take; `patch` the paths a benchmark's diff may touch.
- `positions.mjs` and `positions/*.json`: each check starts from a position built by script from the
  base commit (below).
- `rules.json`: the checks (below).
- `puzzles.json`, `puzzles.md`, and for the matches `rival.rs`, `probe.rs` and `grade.py` one folder up (named in `bench.json`'s `matches`).
- `agreement.json` (optional): a page grade of a head, `{heads: {SHA7: {verdicts, reasons}}}`, set beside the page checks in `results.md`.
- Beside `grade/`: `code-review.md` (the review's prompt, in a fenced block under `## The prompt`, and what it looks for).

**Name the field and the words, where you can.** A benchmark issue should say which field of
`game.inspect`, which words of the panel, feed or text view, its checks read, so that no check has to
guess. A fact is `{value | field | words, in: "inspect" | "state" | "panel" | "feed" | "bar" | "text"}`:

- `field` (with or without `value`) reads only that field, wherever it nests: `{field: "civ", value: 10}`
  is met only when a field named `civ` holds 10, and a value under `freed.by` doesn't count.
- `words` reads only those words, case-folded, each present, in a text source (`panel`, `feed`, `bar`,
  `text`): `{words: ["one more turn"], in: "panel"}`.
- with neither, any field of a JSON source holding the value, or the value in a text, meets it. A benchmark
  that came before the issue named its fields (#547's builds did) looks for values: the clan's civ, the id of
  the civ that freed it.

A fact not found is not met, and the result's `looked` says what it searched and where (`the value 10 in
any field in the clan on R (tile 505)'s inspect`) and `found` what turned up (`no field holds it`).

## Positions

`positions.mjs BASE_ENGINE_DIR [OUT]` writes `positions/<name>.json` from the base's wasm:
`{name, map: {size, seed}, built, spec, marks, units, civs}`.

- `spec` is a `StageSpec`: a **copy** of a retro pick made by `pick.mjs` (the pre-game run, then its
  map text, food, rivers, sources, trails, tame counts, civs, clans and stores read back), with the
  armies, scouts and edits the checks need. A retro `StageSpec` can't give a pick civ an army (its
  `armies` index only the civs the spec founds), which is why a position is a copy.
- `marks` name tiles (`{H: 57}`); `units` name the armies and scouts a check orders
  (`{a: {civ: "Red", kind: "camp"}}`); `civs` are the page's names for the spec's civs, in order.
- What the copy loses is in `relay/specs/743/rules.md`: festival markets and clan stores, which a
  `StageSpec` can't carry.
- Rebuilt on the base, the positions are byte-identical to the committed ones.

## Checks: `rules.json`

A list of `{id, line, kind: "engine" | "page" | "cli", position, do: […], expect: […], ai?}`. `line` is an
owner line or a list of them. `rules.mjs` runs `kind: "engine"`; later steps run the others. An engine
check stages its position as a **stage test** (`Sim.stage_test`, the AI off, a kept store kept) with the
position's lead civ, so no rival interferes with a rule. With `ai: true` it stages the position with
`Sim.stage`, and the AI plays every civ not led.

`do` steps, in order; orders go to the position's lead civ through `act`:

| Step | Does |
|---|---|
| `{move: UNIT, to: MARK}` / `{scout: UNIT, to: MARK}` | `{"type":"move","unit":ID,"to":TILE}` |
| `{raise: N, at?: MARK, as?: UNIT}` | `{"type":"raise","n":N,"at":TILE}` (the capital without `at`); `as` names the new army |
| `{claim: [MARK…]}` | `{"type":"claim","tiles":[…]}` |
| `{gift: FOOD}` | `{"type":"setGift","food":FOOD}` |
| `{end: N, each?: […], until?: […]}` | ends N turns; `each` is evaluated after every turn, `until` stops the turns early when every expect in it is met |
| `{expect: […]}` | evaluates its expects there, and keeps their results |

An `expect`, met or not, with `looked` and `found`:

| Expect | Met when |
|---|---|
| `{clan: MARK, civ: CIV \| null}` | the clan that lived on MARK's tile when the position staged belongs to the civ (`state.clans[id].civ`) |
| `{clan: MARK, holds: VALUE}` | its `inspect` holds the value in any field; VALUE is a number, a string or `{civ: CIV}`. Also `field`, `words`, `in` |
| `{standing: CIV, is: "clans+units"}` | `view().standing` equals the civ's aligned clans' and units' people over all clans' and units', to 1e-6 |
| `{unit: UNIT, at: MARK}` | the unit stands on the tile |
| `{tests: "new"}` | the build lists one or two stage tests the base doesn't, they pass and win a clan, and the same test with its armies as scouts leaves the clans as they were |

Marks name tiles in the position; `CIV` is a civ's name on the page. A check whose position can't stage
(a build broke the base's `StageSpec`) is not met and says "the position didn't stage" with the engine's
error; a step the engine refuses is not met and says why.

A check that is the same rule in two places is two checks with one `line`: its line is met when every
check of the line is, partly when some are, not met when none.

## Decision puzzles: `puzzles.json`

Set positions, each with one choice that shows judgement. `{signed: null, puzzles: [...]}`; the owner writes the date
in `signed`. Until then `grade.mjs puzzles` prints "puzzles not signed off". A puzzle:

```
{id, twin, kind: "take" | "defend" | "restraint", floor?, position, ai: CIV, lead: CIV, rival: [{move: UNIT, to: MARK}],
 deadline: TURNS, outcomes: {good: [FACT], defensible: [FACT], poor: []}, why, ref: {do, until, slack}}
```

- `position` is a position of the benchmark (`positions/<name>.json`, the format above). The runner stages it with the AI on
  (`Sim.stage`) with `lead` as the led civ, so the build's planner plays `ai` and every civ not led; `lead` is the scripted rival.
- `rival` steps are given to the lead civ's orders every turn before it ends (a move of a named unit to a mark; an army that is gone is
  skipped). Turns end to `deadline`, and the outcomes are read there.
- `outcomes` are checked at the deadline, good first, then defensible; neither is poor (`poor` is documentation). A list is any of its facts.
- A fact: `{clan: MARK, civ: CIV|null, by?: TURN, first?: true}` (the clan on the mark's home is the civ's at the deadline, or was
  when it left its home; `by`: it had the civ by that turn; `first`: won no later than any other clan the civ won),
  `{army: UNIT, alive?: bool, warriors_at_least?: N}` (UNIT names an army of the position's `units`), `{capital: CIV, held: true}`,
  `{stood: MARK}` (an army of `ai` ended a turn on it), combined with `all`, `any` and `not`. A clan is whatever lives on the mark's home tile, by its people.
- `ref` is how the deadline was set: the scripted take (`do` steps `{civ, move, to}` given to any civ through a stage test's orders,
  AI off) until the fact in `until` holds, plus `slack` turns. `puzzles-make.mjs BASE FIX` writes the positions, runs `ref` on a build
  with the planner fix and writes `deadline` and `refTurn`.
- The score: good 1, defensible 0.5, poor 0, per puzzle, as the mean and the mean by kind. A position that doesn't stage or play scores
  poor with `error`. Nothing is random: the same head scores the same.
- `puzzles-sheet.mjs RESULTS` writes the owner's sheet `puzzles.md` (with `shots.mjs`' pictures); a spec places one camp per civ, so a
  position has at most one army for the AI's civ.

## Matches: `matches.mjs`

```
node relay/grade/grade.mjs matches --bench relay/bench/547/grade --engine DIR [--out DIR] [--salts 0,1] [--matches-only 1]
```

`DIR` is a checkout's `engine/` (the Rust tree, built here by cargo; no wasm). The job grafts the base commit's
planner into the tree (`git show BASE:engine/core/src/units/ai.rs` as `units/ai_base.rs`, `pub mod ai_base;` after
`mod ai;`, the copy's `ai()` freed of the `config.ai` gate) and compiles `matches.rs` as an example. A tree that
doesn't compile with the graft prints "not played: the base planner doesn't graft" and the compiler's first error;
D7 and the readings still run. For each map, seat and salt it plays two games from one pre-game, forked at the pick:
the seat on the build's planner (`units::plan`) and on the base's, every other civ on the base's planner, the build's
`ai` step off. A twin scores 1 when the build's share of Standing at +200 beats the base twin's by more than 0.005,
0 when it trails by as much, 0.5 between. The rating is the mean, with a 90% interval by bootstrap over (map, salt)
clusters (2000 resamples, a fixed seed) and the Elo gap `400*log10(p/(1-p))`, capped at +-800. The salts are in
`bench.json` (`matches: {salts, after}`) so every build plays the same games. In one pool beside the matches it runs
D7 (`rival.rs`, every seat on `ai` and `greedy`) and `grade.py`'s probe per map, then scores them with
`grade.py --read ... --rival-read ...`; those lines print marked `supporting`.

A decoy is applied before the job (`decoys.mjs apply`); the graft takes the base's `ai.rs` unpatched, so the other
seats still play the true base planner.

## The AI line's bar

`bench.json` `verdicts.puzzles` is the share of puzzle points the AI line wants (spec decision 17), over the puzzles not
marked `floor`; `verdicts.floor` is the share the `floor` puzzles want. A floor puzzle is one any clan-taking AI passes, a
rusher too (#547's eight staged trials), so it gates the line and stays out of the mean. The AI line is met when the AI
floor check (E10) is met, the puzzle mean is at least the bar with the floor at least its share, and the matches' interval
lies above 0.5; partly when E10 is met and one of the other two holds. The retro puzzles are mirrored, so a habit scores
about half: the bar is 0.6, clearly above a habit. On #547's puzzles the planner fix scores 0.559, the merge and rush 0.529,
the base 0.412: none meets it. The puzzles are the owner's to strike or replace, so the bar moves with them.

The matches' other civs play the base planner with a defence on top (`matches.opponents`, `defend` by default, or `plain`):
each turn a civ's nearest army goes back to a clan it lost and to its own clans with another civ's army near
(`matches.rs`). The base planner alone never defends a clan, so without it any clan-taking planner rates above its twin.
