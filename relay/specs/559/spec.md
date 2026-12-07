# #559 Tests that prove behaviour

## The question

What do the checks cost, in minutes, once the tests left are the ones that prove what a rule
promises: `cargo test`'s build and run on the runner, and the CI job, with the mutants the tests
catch held within the floor? The control is `main` at `9632c05`.

## What it delivers

1. `core/tests/properties.rs`: five properties over random seeds, sizes and order sequences
   (Decided): no panic; a save replays to the same digest; food and people are neither made nor
   lost outside the rules; no store goes negative; `validate` refuses whatever `act` would break.
2. A cull of `core/tests/`, `cli/tests/` and `relay/relay.test.mjs`, in two passes:
   - **By reading**: a test goes when it pins how the code does it, pins a tuned number from
     `core/src/data/`, repeats another test, or is one example of what a property now holds.
     `cli/tests/inspect.rs` goes first.
   - **By the matrix**: a test file that catches no mutant of the sample the others don't, the
     pins set aside, goes, unless reading finds a promise in it that no mutant reaches. That
     promise is written down in `culled.md` beside the file it keeps.
3. The evidence: `timing-main.md` (done, by this spec), `mutants/main.jsonl` and
   `matrix-main.md` (main's sample), `properties.md`, `culled.md`, `mutants/branch.jsonl` and
   `answer.md` (the numbers the PR gives).

No cull is an answer (Decided): if nothing goes, the properties are the piece.

## How it is measured

| Score | How | Control |
|---|---|---|
| `cargo test` build | `cargo test --no-run` wall after `cargo clean -p engine -p sansfiat` (same runner, back to back) | main's worktree |
| `cargo test` run | `cargo test` wall after the build; `cargo nextest run --workspace` wall and each test's time beside it | main's worktree |
| CI | The PR's last CI run: the `engine` job, and the `cargo test` part of its `check.sh` log (build and run) | main's run 47802729330: 11 m 59 s in all, 2 m 15 s build, 3 m 32 s run (`timing-main.md`) |
| The floor | The sample's mutants main catches with a test outside the pins; the branch must catch every one | `mutants/main.jsonl` |
| Health | `engine/check.sh` passes; no digest moves (the piece changes tests, not rules) | the save pins |

This piece doesn't touch a rule, so Standing, Doubt, Decisions and Motion can't move, and no sweep
is run: the save pins in `cli/tests/save.rs` stay and prove it. If the clay finds the engine
breaking a property and fixes it, that fix's step runs `sansfiat sweep --judge` and gives the
digests' parting turn and the scores beside main.

### The mutants method (settled by the spec)

Running settled it (`timing-main.md`): main has 8,276 mutants outside `core/src/data/`, and on
the runner one mutant costs about 75 s to rebuild the tests and 60–120 s to run them all. One
pass over all of them is two to three weeks; a run per test file, as the goal says, is sixty
times that. So:

- **One run, every test on every mutant.** `cargo mutants` with nextest's `--no-fail-fast`
  logs every test that fails on a mutant. That gives what each file catches, and what it alone
  catches, from one run. It is the per-file run the goal asks for, done once instead of sixty
  times.
- **A sample.** Round-robin shard `0/83` of `cargo mutants --list` outside `core/src/data/`: 100
  mutants, every 83rd, spread over the source in list order. The floor and the matrix are both
  read on the sample. The piece changes no source, so main and the branch have the same
  mutants by name.
- **The pins set aside.** `cli/tests/save.rs` and `cli/tests/digest_game.rs` pin digests, so
  they catch any change, wanted or not. Counted in, every other file would look redundant. The
  matrix asks what a file alone catches with the pins aside, and the floor is what main catches
  with a test outside the pins. Both counts go in the evidence, with the pins and without.
- **The tools**: `relay/specs/559/mutants.sh LABEL SECONDS ENGINE [-- nextest args]` runs the
  sample's pending mutants for a time limit and appends to `mutants/LABEL.jsonl`. Each record
  holds the mutant, its outcome and every test that caught it. `mutants.py matrix LABEL [--drop
  binaries]` prints the table: what each file catches, what it alone catches, and what a set of
  dropped files loses. Each step runs it in a worktree of the tree it measures, never the
  checkout it edits, since cargo-mutants mutates the tree in place.
- **The branch's check is targeted.** A mutant main caught is still caught on the branch if
  some test that caught it is still there unchanged. So the branch re-runs only those whose
  every killer outside the pins was culled or changed, plus main's missed mutants with only the
  properties running, to count what the properties add.

The spec ran the first 14 of main's sample while it wrote this: 10 caught, 4 missed, about
3 minutes each (73 s build, ~110 s tests; a mutant that breaks the map fails in 2 s). They're in
`mutants/main.jsonl` and `matrix-main.md`. A fresh worktree's first build takes about 8 minutes,
so each of build-2 to build-4 runs about 20, and build-6 tops up for 30 minutes. Expect about
85 of the 100; build-6 names what's missing, and the floor is read on what ran.

What the 14 already show: the pins caught 7 of the 10, and 58 binaries each caught at least
one. Only `claim` and `markets` caught one alone. On a sample this size nearly every file
catches nothing alone. So the matrix is a filter, not a verdict: it names the candidates, and
reading decides (build-6).

## Shape: Clay and Kiln

As the piece says. The clay is the properties: new, the hard part, and what the cull leans on
when it drops an example test for a property. The kilns are settled once the clay and the
matrix exist. One measures main's sample, which waits on runs and needs no judgment. One culls
by reading against written criteria. One culls by the matrix and measures the answer. Each
kiln keeps the clay's properties. Where one doesn't hold (a property too slow, or one that
fails on a case the kiln finds), the kiln makes the smallest fix that works and records it as
a decision.

## Decided here (the owner may overrule on the PR)

1. **No new crate for properties.** The cases come from a small generator in the test file,
   seeded per case, not from `proptest`. A dependency adds build minutes, which is what the
   piece asks to cut. A failing case prints its seed, size and actions, and the game's own
   replay is the repro, so shrinking isn't needed.
2. **What "outside the rules" means for food and people.** Each `TURN` step is run one at a
   time, and the world's totals are compared before and after it. A step whose rule only moves
   things (walking, levy, barter, joining, muster, `clear`) keeps each total exactly. A step that
   makes or uses things moves each total only the way its rule says: harvest and foraging add
   food, eating and spoiling take it, births add people, and hunger and fighting take them.
   The clay writes the table of steps and directions in `properties.md`.
3. **The properties' time.** The file runs in under 30 s of test time on the runner, mostly on
   the small map, with medium and large in fewer cases. An env var (`PROPERTY_CASES`) widens a
   run by hand, and the clay records one wide run in `properties.md`.
4. **The pins stay.** `cli/tests/save.rs` is Health's "a build gives the digest it gave
   before", and `engine/AGENTS.md` requires it. It is neither culled nor counted in the matrix.
5. **The floor is read with the pins aside.** With them, nearly every mutant is caught by the
   pins alone and no cull could ever drop the floor.
6. **Stage tests are the stage's.** `core/stage/*.json`, their runner in `core/src/stage_test.rs`
   and the `core/tests/stage*.rs` that play them are kept (Decided: T's tests are T's). The
   matrix still counts what they catch, so they can make another file redundant.
7. **`relay/relay.test.mjs` is culled by reading only.** cargo-mutants is Rust's, and the Relay
   tests take seconds under `node --test`. They are read against the same rule: a test that pins
   a prompt's wording or a constant goes, and one that proves what Relay does stays.
8. **CI keeps `cargo test`.** CI could run nextest, which runs the test binaries in parallel
   where `cargo test` runs them one after another. But installing it is a change to
   `.github/workflows/ci.yml`, and the crew's App can't push workflow files: the spec's push of
   one was refused. Nextest times tests on the runner, and the idea goes to the owner.
9. **No test merging.** Merging the test files into one binary per crate would cut link time.
   But it changes how the code is laid out, not what the tests prove, and it breaks
   `check.sh`'s per-file minute. It's a note for the next designer.
10. **Main's missed mutants are listed, not fixed** (Decided). A missed mutant the properties
    catch counts as the piece's gain.

## Unsettled, and which step holds it

| What | Step | Proof |
|---|---|---|
| The properties' generators and the table of steps and directions | build-1 (clay) | Each property fails on a planted break, recorded in `properties.md`; the file's time |
| What the properties catch that main doesn't | build-6 | main's missed sample mutants re-run on the branch with only the properties |
| Which tests go by reading | build-5 | `culled.md`, a row a test: why it goes and what holds its promise now |
| Which files go by the matrix | build-6 | `matrix-main.md` with `--drop`, and `mutants/branch.jsonl`: no mutant of the floor lost |
| The minutes | build-6 | `answer.md`: the table above, main beside the branch |

## The review

It reads `answer.md`, `culled.md` and `properties.md`. Then:

- It runs `cargo nextest run -E 'binary(properties)'` with `PROPERTY_CASES` raised once.
- It picks three culled tests at random and checks what holds their promise now.
- It runs two mutants from `mutants/branch.jsonl` again with `mutants.sh`.

The PR description gives the minutes: `cargo test`'s build and run, and the CI job, main beside
the branch. It also gives the floor (caught on main, caught on the branch, pins aside), what the
properties add, and how many tests and lines went. It lists main's surviving mutants by file,
from `matrix-main.md`. No play script and no new button: the piece changes nothing a player meets.

## The ideas before us

None of the three open ideas (a raise refused with an empty store, won far clans starving,
armies starving silently) is a test's job. All are rules, so none is taken.
