# build-1: the seven fixes and their tests

Seven findings of M6 get a test each. Three need code, which `relay/specs/782/sketch.diff` holds, already run on 16 maps. Four hold on main and need only the test. `spec.md` says why for each.

## 1. The code

`git apply relay/specs/782/sketch.diff`, then make it yours: read it, finish it, keep its behaviour.

- **F1** `herds.rs`: `take` is 0 when `carry` is 0. Correct the docs of `breed` and `take` ("the whole stock is there to take") and the module's.
- **F6** `markets/clearing.rs`, `clear_within`: one `clear` with every visitor's whole offer; then each visitor too heavy leaves at home what it doesn't sell, and only the part of its exchange whose return fits its walkers stands. The rest is handed back among the other rows by what each holds of the ware sold, at the clearing's prices, so goods balance exactly and nobody gains. `m.prices` are the first clearing's. Split the undoing into its own function. `VISIT.trim` has no reader: remove it, and rewrite the notes on `VISIT` and `VisitRules` in `data/goods.rs`. `VISIT.rounds` stays at 12.
- **F7** three places:
  - `clearing.rs`, `clear_at`: a clan's row at its own festival holds back the load it is about to carry (`visit_row`), unless its trip has already cleared this turn.
  - `clans.rs`, `harvest`: a trader with nothing to carry (`trading::laden`) is reaped again with no trading days, and `trading::stay` marks its route empty, so the next `go` ends it.
  - `civs.rs`, `levy_room`: what the levy at its festival will take first. `laden` counts it when that festival clears before the second market (the lower id). `levy` itself doesn't change.
- In `trading::record` the sketch only moves the `days <= 0` check up; drop that if nothing needs it.

F2, F3, F4 and F5 need no code: `fight::fall` and `muster::disband_kind`, `units::route_turns` in `cli/src/view.rs`, `gifts::gift_near`, `trading::empty` and `learned`.

No new number, rule, lever or design prose. If a step seems to need one, stop and record why.

## 2. The tests

On a staged world (`Stage`, `core/tests/common`, or a `core/stage/*.json` where its facts already say it). Seconds each.

- **F1** `core/tests/herds.rs`: a herder whose routes or children take every day of a turn keeps its animals, and breeds again when its days return. Two tests there pin the old rule and change with it: `a_herd_breeds_by_the_logistic_step…` (its `take(7, 0, 0)` line) and `a_clan_whose_herd_is_gone…` (set the herd to 0 by hand; the rest still holds).
- **F2** `core/tests/pack.rs`: an army at one animal a person loses people to hunger over several turns of `units::step`, and never leads more than one a person. `core/tests/fight.rs` covers a fight.
- **F3** the tests in `cli/src/view.rs`: on the stage of `scout-crosses-a-pass`, after its route order, `text` returns and names the route's turns. Run it on a thread with a time limit, so a hang fails.
- **F4** `core/tests/gifts.rs`: two markets with visitors, the nearer across water. `gift_near` names the one that can be walked to, with the steps of that walk.
- **F5** `core/tests/trading.rs`: a clan on a route whose wares run out. Over the next turns its share never rises, and the route ends.
- **F6** `core/tests/trading.rs`, with `scene`: the far market has plenty of food and two clans that want the ware. Its prices after a trip with a small `capacity` equal those after the same trip with room for everything, and both loads still fit.
- **F7** `core/tests/trading.rs`, two tests. A trader whose home festival clears first and wants its ware still carries it to the far market. A trader whose household or levy takes every ware has no trading days that turn and its harvest is what it would be with no route.

For each, run it with its fix undone (F1, F6, F7: main's code; the others: put the fault back by hand) and put the failing assertion in the table below. Undo that before you commit.

## 3. The rest

- The world moves: `SAVE_VERSION` to 52, its pins in `cli/tests/save.rs`, and the led game's baseline in `cli/tests/digest_game.rs`. Update any page script whose staged numbers move; change what it expects only where one of these fixes is the reason.
- `engine/AGENTS.md` is 8,171 bytes of 8,192. Nothing here needs a line in it.
- `engine/check.sh` whole, once, before you finish. Run it in the background and wait with one call.

## 4. The readings

In `relay/specs/782/readings.md`:

1. The table of the seven tests: name, what was undone, the assertion that failed.
2. The page readings below, main's number beside each where it is given.
3. `cases.rs` on the 16 maps of `cases.txt`, four at a time: copy it to `engine/core/examples/qa_cases.rs`, and delete that copy before you commit. It takes about two minutes.
4. `sansfiat sweep --judge --json`, once, in the background, saved as `judge.json.gz`, and its `judge --compare` with `relay/specs/554/judge.json.gz`. Report panics, digest mismatches, starving and the scores. It is a check of health: don't tune to it.

## Lines you own, from `checks.md`

Page games are watched: `node www/play/live.mjs start "?size=medium&seed=9&run=1"`, then `lead watch`, `end N`, `inspect '#ID'`. Turns and IDs are the sketch's. If they have moved, run `cases.rs` and use the ones it names. Readings go in `relay/specs/782/readings.md`.

## Goal

Every `fix` finding of M6 below works as the line it names says.

- **Step:** build-1.
- **Page:**
  - F1, small 2: clan 449 at turn 286 and 287. It has no herding days at 287 (`carry` 0) and keeps its herd, 2.01 animals to 1.50. Main shows 0. Select it: the Herd row counts the animals.
  - F2, small 2: army 468 at turn 310 and 311 loses people (3.8 to 3.1) and leads no more than one animal a person.
  - F3: `www/play/route.mjs` passes: a scout's route across a pass shows its turns. The text view prints the same route and returns (test).
  - F4: `www/play/gift.mjs` passes: the Gift row skips the nearer market across the sea.
  - F5, medium 9: every clan whose trip offered nothing, or who stayed home, has no larger share the next turn.
  - F6, medium 9: market 350 at turns 295 and 297. Obsidian reads about 1.6 and 1.7; main reads 239.7 and 26,667.7. Clans 387 and 400 stand in its panel as visitors with obsidian brought.
  - F7, medium 9: clan 557 at turn 297 has a trading share, 0 trading days and its days in its other jobs. Clan 75 at turn 295 walks to market 160 with an offer above 0.
- **Support:** `cases.rs` on the seven retro maps and small 48, 200 to 207, main beside the branch; `sweep --judge` for health.
- **Met:** herders with no animals 0; armies over one animal a person 0; offered nothing under 1% of route-turns (main 4.9%); obsidian past 100x with a visitor's obsidian there under 20 market-turns over the 16 maps (main 116). Not met: any page reading above shows main's number, or a count stays near main's.

## AC1

Each finding's repro is a test on the stage that fails on main and passes here.

- **Step:** build-1.
- **Page:** nothing of its own: the Goal's page readings show the same seven behaviours.
- **Support:** the seven tests, and `readings.md`'s table of each test's failure. F1, F6 and F7 are run against c55761c's code. F2, F3, F4 and F5 already hold there, so each is run with its fix undone.
- **Met:** seven tests pass on the branch, and the table quotes each one's failing assertion. Not met: a test that passes with its fix undone, or a finding with no test.
