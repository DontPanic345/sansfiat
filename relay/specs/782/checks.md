# #782 checks

The piece has no Decided lines. F1 to F7 are its findings, in the piece's order.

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
