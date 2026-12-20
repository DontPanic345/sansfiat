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
random draw. Later steps add `page`, `puzzles`, `matches` and `results`.

| File | What |
|---|---|
| `sim.mjs` | Loads a build's wasm; `stage`, `test`, `state`, `view`, `inspect`, `list`, `events`, `act`, `endTurn`. A call that can throw returns `{error}`, so one broken build fails one check |
| `facts.mjs` | `findValue`, `findField`, `findWords`, and `resolve(fact, sources)`: a fact to `{met, looked, found}` |
| `pick.mjs` | `copyPick(engineDir, size, seed)`: a retro pick as a `StageSpec` |
| `geo.mjs` | Distances, neighbours, land and paths over a `layout()` |
| `rules.mjs` | Runs a benchmark's `engine` checks |
| `grade.mjs` | The entry |
| `fidelity.mjs` | Plays a pick and its copy side by side: `node fidelity.mjs ENGINE_DIR small:2 medium:8` |
| `test/` | A mock engine and a toy benchmark for the grader's own tests |

## What a benchmark supplies

Under `relay/bench/<n>/grade/`:

- `bench.json`: `{base, maps, baseTests, lines, synonyms, patch}`. `base` is the commit the positions are
  built on; `maps` are the retro maps `[size, seed]`; `baseTests` the stage tests the base has (the
  new ones are a build's); `lines` the owner's lines word for word (`Goal`, `AC1…`, `D1…`); `synonyms`
  the words a phrase fact may take; `patch` the paths a benchmark's diff may touch.
- `positions.mjs` and `positions/*.json`: each check starts from a position built by script from the
  base commit (below).
- `rules.json`: the checks (below).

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
