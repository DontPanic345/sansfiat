# The owner's lines and their checks

The piece changes the checks, not the game, so most lines are proved by a run's receipt. What a player
meets is the salt repair and the exact gift, and those are proved on the page (D1).

**For QA and the review:** the crew reads a verdict as unmet when its evidence holds the word "missed",
"deferred" or "follow-up". Call a mutant no test catches a **survivor**.

## Goal

> The tests left prove what a rule promises, and property tests stand in for groups of example tests. A test that pins how the code does it, or a tuned number from `data/`, goes. `cargo-nextest` times every test, and `cargo-mutants`, run once per test file, finds what each file alone catches; a file that catches nothing the others don't goes. The question is the checks' cost: the minutes `cargo test` and CI take, with the mutants caught held within the floor. The control is `main`.

- **Step:** properties build-1; the cull build-14; the floor build-26; the minutes build-27.
- **Page:** `node www/play/all.mjs` passes on the final suite's engine.
- **Support:** `culled.md` (every test removed, its promise and what still holds it), `matrix-main.md` (what each
  file alone catches), `floor.md`, `timing-branch.md`, `answer.md`. One run of every test on each mutant gives
  the same table as a run per test file, for one rebuild a mutant in place of sixty.
- **Met:** `floor.md`'s main-only caught list is empty and `answer.md` gives main's and the branch's build, run
  and CI minutes. Unmet if one caught mutant is lost, or either side's minutes are absent. The minutes may rise:
  the line asks what they are.

## D1

> The properties, over random seeds, sizes and order sequences: no panic; a save replays to the same digest; food and people are neither made nor lost outside the rules; no store goes negative; `validate` refuses whatever `act` would break.

- **Step:** build-1; the wide run build-2.
- **Page:** `node www/play/win.mjs` on repaired small 2 wins a clan by army and meets the defended home;
  `node www/play/game.mjs` saves a led game that the native CLI replays to the page's digest. In
  `node www/check.mjs`, a gift of 29.609109433276842 saved and loaded in wasm keeps its value and digest.
- **Support:** `core/tests/properties.rs`; `properties.md` with one planted break a property, each caught, and the
  wide run on the seven retro maps.
- **Met:** all five pass and each fails on its planted break. Unmet if a store tolerates a negative, a seed is
  skipped, or a property passes on its break.

## D2

> A test T moved to the stage is the stage's, not culled here.

- **Step:** build-14.
- **Page:** the stages the page plays in `all.mjs` still pass.
- **Support:** `git diff --stat 517050fc56 -- engine/core/src/stage*.rs engine/core/tests/stage*.rs` shows no test removed.
- **Met:** the stage inventory is the control's.

## D3

> `cli/tests/inspect.rs` goes first: it repeats the core tests.

- **Step:** build-14.
- **Page:** none of its own; `game.inspect` is unchanged.
- **Support:** the file is gone and is `culled.md`'s first row. It was the only test to catch a deleted `--diff`
  arm, so a fast check of the CLI's own flags stands elsewhere in `cli/tests/` and fails on that mutant.
- **Met:** both halves hold.

## D4

> The floor is the mutants `main` catches outside `core/src/data/`: a changed number there is a retune, not a bug.

- **Step:** build-3 to build-13, build-15 to build-25 and build-26.
- **Page:** none.
- **Support:** both manifests reconciled by identity, 512 receipts each.
- **Met:** every identity has an outcome on both sides, and every one main catches the branch catches.

## D5

> The mutants that survive on `main` are listed in the evidence, not fixed here.

- **Step:** build-13, in `matrix-main.md`.
- **Page:** none.
- **Support:** the list's length equals main's MissedMutant count. No test is added only to catch one.
- **Met:** the counts agree.

## D6

> No cull is an answer: the properties may be what the piece gains.

- **Step:** build-14 and build-27.
- **Page:** none.
- **Support:** `answer.md` gives the survivors on main that a property now catches, whatever the cull removed.
- **Met:** the number is there, zero included.
