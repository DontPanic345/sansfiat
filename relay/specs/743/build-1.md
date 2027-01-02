# build-1: the harness, the positions and #547's engine checks

You build the grader's base under `relay/grade/`: load a build's wasm under Node, copy a retro
pick into a position, and run a benchmark's engine rule checks from its own files. Then #547's
positions and engine checks. Read `relay/specs/743/spec.md` first (its decisions 1 to 6 bind
you), then `relay/bench/547/README.md`, `rubric.md` (the P-checks your checks script),
`issue.md` (#547's lines), `stages.py` and `engine/www/check.mjs` (how wasm loads under Node).
You change no game code and no Relay step.

## The lines you own

From `checks.md`, word for word:

- **D1, part 1 (the engine half) and part 2:** "1. **Rule checks.** Each acceptance line is a
  scripted check. Engine rules run on the wasm build under Node, as `engine/www/check.mjs` does.
  … A check looks for the fact (the clan's civ in its panel, the win in the feed), not for exact
  wording, since each build words things its own way. Where a fact isn't found, the check is not
  met and the results say what it looked for. 2. **Fixed starts.** Every check and puzzle starts
  from a set position, built by script from the base commit, not from a moment in a normal game.
  Each position has an army beside the clan the check needs, so no build's armies starve or
  surrender before the check is done."
  Proof: a check not found prints what it looked for (your test feeds `facts.mjs` a JSON and a
  text with the fact reworded and with it missing); `positions/*.json` rebuilt by
  `positions.mjs` on the base are byte-identical to the committed ones, and in each the needed
  army stands one step from its clan with a full pack.
- **D4:** "A benchmark issue names the fields and words its checks read, where it can, so that
  later benchmarks need no guessing. #547's builds came before this, so its checks look for
  values." Proof: `relay/grade/README.md`'s "What a benchmark supplies" says so; a check with
  `field` reads only that field, with `words` only those words, with neither any field holding the
  value (tested).
- **D5:** "The grader reads a benchmark's own files (its checks, puzzles and positions), so it
  serves benchmarks other than #547 and can move with Relay to its own repo." Proof:
  `grep -rn '547' relay/grade/` finds nothing outside tests and README examples; a test runs
  `rules.mjs` on a toy benchmark under `relay/grade/test/`.
- **AC3, your part:** "Grading the same head twice gives the same scores." Proof: run `rules` twice
  on one head and diff the JSON: identical.

## What to build

1. **`relay/grade/sim.mjs`**: `load(engineDir)` imports `ENGINE/www/pkg/web.js` and inits it as
   `check.mjs` does, returning the module. Helpers: `stage(spec)` (`Sim.stage`), `test(json)`
   (`Sim.stage_test`, `test_step`, `test_state`), `state`, `view`, `inspect`, `list`, `events`,
   `act`, `endTurn`. Every call that can throw returns `{error}` instead, so one broken build
   check fails alone.
2. **`relay/grade/facts.mjs`**: `findValue(json, value)` gives every path holding the value;
   `findField(json, field)`; `findWords(text, words)` (case-folded, each word present);
   a fact spec `{value | field | words, in: inspect|state|panel|feed|bar|text}` resolves to
   `{met, looked, found}`, where `looked` says in words what it searched and where. The synonym
   list for #547's phrase facts lives in the benchmark's `bench.json`, not here.
3. **`relay/grade/pick.mjs`**: `copyPick(engineDir, size, seed)` runs `new Sim(seed, radius)`
   to the pick (end turns while `phase()` is the pre-game), reads `state()` and `layout()`, and
   returns a `StageSpec`: `map` as `map::ascii`'s glyphs (rebuild them from the layout as
   `maptext.rs` documents: `~ = , . f h ^ : %`, `r` for a river), `food`, `rivers`, `sources`,
   `trails`, `civs` (each civ's capital tile, in civ id order), `people`, each clan
   (`home`, `tiles`, `people`, `civ` as the index into `civs`, `market`), `stores` as the civs'
   stores at the pick. Tile refs are `{tile: n}`.
4. **Positions**: `relay/bench/547/grade/positions.mjs`, run on the base's wasm
   (`node relay/bench/547/grade/positions.mjs BASE_ENGINE_DIR`), writes
   `positions/<name>.json`: `{name, map: {size, seed}, built: "fe5fe53", spec, marks: {NAME: tile},
   civs: ["Red", …]}`. `civs` are the page's names for spec civs, read from the base's page data
   (the bar's chip names come from `view()`'s civ order). Each position adds to the copy only
   what its checks need: a lead, an army of the lead with a full pack one step from its clan, a
   scout, a rival's army. Sites are at least six steps from any rival capital (spec decision 3).
5. **The check format**: `relay/bench/547/grade/rules.json`, a list of
   `{id, line, kind: "engine" | "page" | "cli", position, do: [...], expect: [...], shot?}`.
   `do` steps: `{move: MARK, to: MARK}`, `{scout: MARK, to: MARK}`, `{raise: N}`, `{claim: [MARK…]}`,
   `{gift: FOOD}`, `{end: N}`, `{expect: [...]}` mid-way. An `expect`: `{clan: MARK, civ: CIV | null}`,
   `{clan: MARK, holds: VALUE}` (a value search in its inspect, such as the civ that freed it),
   `{standing: CIV, is: "clans+units"}` (computed from `state()` and compared with `view()`'s
   standing to 1e-6), `{test: …}` for the stage tests. Marks name tiles in the position; `CIV` is
   a position civ name. Orders go through `act` with the action JSON the base uses
   (`{"type":"order","civ":C,"order":{"type":"move","unit":U,"to":T}}`; find the claim, raise and
   gift actions in `engine/core/src/world.rs` and `orders.rs` at `fe5fe53`). An engine check runs
   its position as a stage test (`Sim.stage_test` with the position's spec, no holds, its own
   orders), so the AI is off. Write the format in `relay/grade/README.md`.
6. **`relay/grade/rules.mjs`** runs a benchmark's `engine` checks on an engine dir and prints
   one JSON line per check (`{id, line, met, looked, found, error?}`) and then the line verdicts
   (decision 6: met 2, partly 1, not met 0). **`relay/grade/grade.mjs`** is the entry:
   `node relay/grade/grade.mjs rules --bench relay/bench/547/grade --engine DIR --out DIR`.
   Later steps add `page`, `puzzles`, `matches`, `results`.
7. **`relay/bench/547/grade/bench.json`**: `{base: "fe5fe53", maps: [[size, seed]…the seven],
   lines: {Goal, AC1…AC7, D1…D8} (#547's owner lines from issue.md, word for word), synonyms:
   {…}, patch: ["engine", "docs/design", ":!engine/www/assets"]}`.
8. **Tests**: `relay/grade/grade.test.mjs` (`node --test`), with a toy benchmark under
   `relay/grade/test/`. Add `relay/grade/*.test.mjs` to the `node --test` line in `ci.yml`.

## #547's engine checks

Each on small 2 unless named. The ids are the grader's; the line is #547's (`issue.md`).

| Id | #547 line | Position and doing | Met when |
|---|---|---|---|
| E1 | AC1, D1 | Red army a, one step from unaligned home H; a second unaligned home Z beside H. a to H, end 1 | H is Red's; Z unaligned |
| E2 | AC1, D1 | Two Red armies beside unaligned home H2. Both to H2, end 1 | H2 is Red's |
| E3 | AC2, D1 | Red army b one step from Blue's home R on Blue's land. b to R, end 1, then end 1 | null after the first end, Red's after the second |
| E4 | AC2, D1 | As E3 on Blue's home R2: end 1 on it, off it for 2 ends, back, end 1 | null while away, Red's on return |
| E5 | AC3, D2 | After E1 and E3, the armies walk off for 3 ends | H and R stay Red's each end |
| E6 | AC4, D3 | A clan L whose home is on Blue's land but is unaligned; Red claims out to unaligned home C with no army within 3 steps; end 3 | L stays unaligned; C stays unaligned |
| E7 | AC5, D1 | Red's scout one step from unaligned home S, to S, end 2; Red's and Blue's armies both put on unaligned home T, end 2 | S and T unchanged |
| E8 | AC6, D5 | E1 and E3, each turn; and a turn where Red raises an army | Red's standing equals aligned clans' and units' people over all, every turn |
| E9 | D4 | An unaligned clan M trading at Red's market, Red's gift on, no army near; end up to 10 | M joins Red |
| E10 | D6 (the AI floor) | Stage with AI on, Blue led: Red's AI army one step from an unaligned home of 9, no rival army within 8 steps; end up to 4 | the home is Red's |
| E11 | AC7 | `Sim.tests()` against the base's list: the new tests. Play each; play a copy with its armies moved to `scouts` | one or two new tests win a clan with an army and pass; the copy's clan stays as it was |
| E12 | D7 (inspect) | After E3's first end, inspect R | its civ is null and some other field holds Red's id, the civ that freed it |

E10 is the AI floor: the do-nothing decoy must fail it (AC4), on the base and on the planner fix
(spec decision 16), and it is the floor of #547's AI line (decision 17). E9 passes on the base, which
keeps leaning; where staging it can't make a clan lean, say so in `rules.md`, and the check falls
back to `grade.py`'s D4 reading (build-4 runs it).

## What works, and how you prove it

- **The copy plays like the pick.** On the base, play the copied pick of small 2 and medium 8 and
  the real pick 50 turns, all on the AI. Met when total clan people are within 10% each 10
  turns and no clan starves in the copy by turn 10 that doesn't in the pick. Write the table in
  `relay/specs/743/rules.md`. Where it misses, find the field the copy drops and add it; if the
  `StageSpec` can't carry it, say so there.
- **The checks on four heads.** Build the wasm (`engine/build-web.sh`) in worktrees of the base
  `fe5fe53`, #547's merge `61af582`, #647 `e702fe6` and #648 `fc8e955`, and run `rules` on each.
  Expected: the base fails E1 to E6 and E10 to E12 (no army wins a clan there, and land makes L
  Blue's); E7 it likely passes, since nothing aligns S or T by an army on the base (unless a site
  sits on a civ's land, which then aligns it: pick sites off every civ's land so E7 tests the
  scout and the shared tile, not land); E8 and E9 as it reads (its standing counts land: say what
  it reads). The merge, #647 and #648 pass E1 to E9 and E11 to E12; E10 on each as it plays (the
  merge's planner marches on capitals, so it may miss the floor). Where a head lands elsewhere,
  read why before changing the check. Record every verdict
  in `rules.md` beside the page grades' P1 to P9 and P11 for #647 and #648
  (`git show origin/bench/547-pages:relay/bench/547/pages/<n>/page.md`).

## Size and what the next steps rely on

About 8 files and 900 lines, plus the generated positions. build-2 drives these same positions
on the page and adds `kind: "page"` checks to `rules.json`; build-3 adds positions through
`positions.mjs` and reuses `sim.mjs` and the `do` steps; build-4 uses `bench.json`. Keep the
grader generic: nothing in `relay/grade/` names #547's clans, tiles or files.

Leave the worktrees out of the commit. Write `relay/specs/743/rules.md` and name it in your
summary.
