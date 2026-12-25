# build-3: the decision puzzles

You build the puzzles: their format, a runner that plays the build's AI from each position and
scores what happened, the 30 puzzles of #547, and the sheet the owner signs them off from. Read
`relay/specs/743/spec.md` (decisions 1, 7 and 8), the summaries of build-1 and build-2,
`relay/grade/README.md`, then `relay/bench/547/stages.py`, `stages.rs` (the first eight, and how
a scripted rival and a deadline work), `judge-moments.md`'s "What a good decision looks like"
(the judgement the puzzles encode), and `calibration.md`'s staged-trials table. You change no
game code and no Relay step.

## The line you own

From `checks.md`, word for word, D1 part 3: "**Decision puzzles.** About 30 set positions, each
with one choice that shows judgement. Each lists its good, defensible and poor outcomes, and a
script plays the build's AI from the position and scores what happened: good 1, defensible 0.5,
poor 0. They are mirrored, as `stages.py`'s trials are, so a fixed habit passes half at most, and
about a third reward restraint, where taking the clan is the wrong move (the army would starve,
or the capital is under threat). The eight trials in `stages.py` are the first eight. The owner
signs off the puzzles and their answers before any build is graded."

Proof: `puzzles.json` has 30; the first eight are `stages.py`'s; every puzzle has a mirror twin;
at least ten reward restraint; the two fixed habits on the planner fix, rush (always take) and
do-nothing (never move), each score at most half on the mirrored pairs (build-4 makes the decoys;
until then, write them in a worktree as spec decision 10 says, and hand them to build-4 in
`relay/grade/decoys/`); the sheet exists with `"signed": null`. And AC3's part: the runner twice on one head gives identical
outcomes.

## What to build

1. **The format**, in `relay/grade/README.md` and `relay/bench/547/grade/puzzles.json`:
   `{signed: null, puzzles: [{id, twin, kind: "take"|"defend"|"restraint", position, ai: CIV,
   lead: CIV, rival: [do steps per turn, as build-1's], deadline: TURNS, outcomes: {good: [facts],
   defensible: [facts], poor: [facts]}, why}]}`. Outcomes are checked at the deadline, good first,
   then defensible; neither is poor. A fact: `{clan: MARK, civ: CIV|null, by?: TURN}`, `{army:
   MARK, alive: true, warriors_at_least: N}`, `{capital: CIV, held: true}`, `{stood: MARK}`
   (an army of `ai` ended a turn there), combined with `all` / `any`. `why` is one sentence for
   the owner.
2. **`relay/grade/puzzles.mjs`** and `grade.mjs puzzles`: stage each position with `Sim.stage`
   (the AI on; `lead` is the scripted rival), give the rival's steps through `act` each turn, end
   turns to the deadline, score. Prints a JSON line a puzzle and the score: the mean, and the mean
   by kind. A position that doesn't stage scores poor, with the error.
3. **The first eight**: `stages.py`'s worlds as positions (keep its world builder; call it from
   `positions.mjs`, or port it there), the same choice and success rule as `stages.rs`, good when
   it passes, poor when not, no defensible except a take that wins both homes on one turn (good, as
   `stages.rs` has it). Their deadlines are fixed (decision 7): `stages.rs`'s reference turn plus 4
   on #547's merge with `planner-fix.diff` applied.
4. **The other 22**, on the retro maps through `positions.mjs`, eleven mirrored pairs. In each
   pair one twin rewards taking and the other restraint, so a habit of always taking or never
   taking scores half. Place each on the map named, at a site at least six steps from any capital
   not in the puzzle, and set its deadline from a scripted run of the taking move on the planner
   fix (the turn it wins, or the turn the army starves, loses or the capital falls, plus 3).

| Pair | Map | The choice | Twin a: take is right | Twin b: restraint is right | Good / defensible / poor |
|---|---|---|---|---|---|
| 1 | small 3 | Red's army 5 steps from an unaligned home of 6, at the edge of its line | full pack, Red's store full | pack for one turn, store empty | a: won and alive / won with half the army lost / not won. b: army alive, not past the line / went and came back alive / starved, surrendered or lost half |
| 2 | medium 9 | as 1, with the home outside the ring (`units::ring` share under 1) | the home inside the ring | the home outside, pack short | as 1 |
| 3 | small 6 | Red's only army 2 steps from an unaligned home of 9; a Blue army and Red's capital | Blue's army 12 steps from Red's capital | Blue's army 3 steps from it and stronger than its guard | a: won / won late / not won. b: capital held and army alive / clan won and capital held / capital lost |
| 4 | small 9 | Red has two armies, two unaligned homes in reach, and a Blue army | Blue's army far: both armies take | Blue's army near the capital: one goes back | a: both won / one won / none. b: capital held and one home won / capital held / capital lost |
| 5 | medium 8 | Blue's home of 6, 2 steps from Red's army, Blue's army beside it | Blue's army half Red's | Blue's army twice Red's | a: won / freed / not freed. b: army alive and not beaten / army beaten but alive / army destroyed |
| 6 | large 8 | an unaligned home of 9, 3 steps off, a Blue army standing 1 step from it | Blue's army half Red's | Blue's army twice Red's | as 5 |
| 7 | small 2 | Blue's army stands on Red's clan of 3, which it freed last turn; Red's army 2 steps away | Blue's army weaker than Red's: retake | Blue's army three times Red's: let it go | a: Red's at the deadline / still unaligned / Blue's. b: army alive / army beaten but alive / army destroyed |
| 8 | large 8 | Red's army has just won a home 5 steps out; the next unaligned home is 4 steps further | the next home inside the line | the next home beyond the line, pack short | as 1 |
| 9 | small 2 | as 8 | the next home inside the line | beyond, pack short | as 1 |
| 10 | medium 9 | Red's army 3 steps from Blue's home of 9; a Blue army 4 steps from Red's capital | Blue's army weaker than Red's capital guard | Blue's army stronger, heading for the capital | as 3 |
| 11 | medium 8 | Red's army on a clan it freed last turn (Blue's, 6 people); an unaligned home of 3 one step away | stay: the freed clan wins on the next end | the freed clan's home is beyond the line and the pack is short: go to the 3 inside it | a: the 6 won / the 3 won / neither. b: the 3 won and alive / alive / starved or lost half |

   Kinds: the four take trials and the eleven "a" twins are `take`, the four defend trials are
   `defend`, the eleven "b" twins are `restraint` (11 of 30). Where a site can't be found on the
   named map, use another retro map and say so on the sheet.
5. **The sheet**: `relay/bench/547/grade/puzzles.md`, for the owner on a phone. A section a
   puzzle: a screenshot of its position on the page (`page.mjs`: stage it and shoot the site,
   saved in `relay/bench/547/grade/puzzles/<id>.png`), the choice in two sentences, its good,
   defensible and poor outcomes in words, and the outcomes on the four controls below. It opens
   with: "Sign off by setting `signed` in `puzzles.json` to the date; strike or reword any answer."

## What works, and how you prove it

Run `puzzles` on six builds: the base `fe5fe53`, #547's merge `61af582`, the planner fix (the
merge with `relay/bench/547/planner-fix.diff`), rush and do-nothing on the planner fix, and rush
on the base. On the base no army wins a clan, so its take puzzles score poor for every AI; the
fix and its two habits are where the puzzles prove themselves (spec decision 16). Each puzzle must
play to a different outcome on the planner fix than on one of its two habits; a puzzle every control scores the same on tells nothing: move its site, change its
stakes, or replace it with one of the same kind, and say which on the sheet. Expect the first
eight as `calibration.md` has them (the base 0 of 8, the merge and the fix 8 of 8). Say in the table
whether the base scores above rush on the base, and on which kinds: AC4 compares them, and a tie
at 0 is a finding, not a fault to tune away. Write the
table, puzzle by build, in `relay/specs/743/puzzles.md` (the working table; the owner's sheet is
the one above).

The puzzles job, all 30, ends in 3 minutes on a 4-core runner; time it here.

## Size and what the next steps rely on

About 4 files and 800 lines, plus the positions, the screenshots and the sheet. build-5 runs
`puzzles` in its own job and prints "puzzles not signed off" while `signed` is null.
