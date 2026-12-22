# #558 checks

The piece changes no game, so no line has a page moment of its own. Each line's page check is
that the page still plays: `node www/play/all.mjs`, run by `check.sh`, passes unchanged.

## Goal

A change that breaks the code's dependency rules fails the checks, and the failure names the rule it breaks: `data/` depends on nothing; `judge*.rs` and `inspect.rs` read the world and never change it; the page draws from the view model; the CLI and the page are front ends over `core`.

- **Step:** build-1.
- **Page:** none of its own; `www/play/all.mjs` passes within `check.sh`.
- **Support:** `relay/specs/558/plant.sh` plants one breach of each of the four rules in turn on
  a clean tree, runs `engine/check.sh`, and records in `plant.md` the exit code and the first
  error line, then restores the file.
- **Met:** each of the four plantings exits non-zero with a line starting `rule 4.N (` naming
  the right rule; not met if any passes, or fails without naming its rule.

## AC1

`engine/check.sh` passes on main.

- **Step:** build-1.
- **Page:** `www/play/all.mjs` passes within `check.sh`.
- **Support:** the build runs `engine/check.sh` whole once on its final commit; CI runs it on
  the push. `cargo test`'s digest pins pass unchanged after the `World::roll` move.
- **Met:** `check.sh` exits 0 with `rules.sh` in it; not met if it fails, or if `rules.sh` isn't
  run by it.

## AC2

A planted breach of each rule fails `engine/check.sh`, and the message names the rule.

- **Step:** build-1.
- **Page:** none.
- **Support:** `plant.sh` and `plant.md`, as under Goal, with at least these plantings:
  4.1 `use crate::world::World;` added to `core/src/data/goods.rs`; 4.2 a `fn f(w: &mut World)`
  added to `core/src/judge_goods.rs`; 4.3 `const x = sim.view();` added to a file in
  `www/map/layers/`, and `import { build } from '../../model.js';` added to another; 4.4
  `w.turn = 0;` added to a non-test function in `cli/src/`, the old `rng::rand(&mut w.rng)` put
  back in `sweep_judge.rs`, and `rng::rand(&mut g.rng);` in a `web/src/lib.rs` method. And
  main's own breach: with the sweep files as on main, `rules.sh` fails naming rule 4.4.
- **Met:** all exit non-zero naming `rule 4.N`; not met otherwise.

## AC3

The rules are numbered in `docs/architecture.md`.

- **Step:** build-1.
- **Page:** none.
- **Support:** `docs/architecture.md` has `## 4. What may depend on what` with rules 4.1–4.4,
  each saying what it forbids as `rules.sh` checks it; `rules.sh`'s messages use the same
  numbers and words.
- **Met:** the section and four numbered rules exist and match the messages; not met if a
  number or rule differs between the doc and the script.

## D1

The rules are written in `docs/architecture.md`, numbered, and the check names the rule a breach breaks.

- **Step:** build-1.
- **Page:** none.
- **Support:** as AC2 and AC3.
- **Met:** as AC2 and AC3.

## D2

A breach on `main` today is fixed at its root in this piece, or named as a rule to change.

- **Step:** build-1.
- **Page:** none.
- **Support:** the one breach on main (the sweeps' `rng::rand(&mut w.rng)`, rule 4.4) moves into
  `World::roll` in core; `rules.sh` passes on the branch with no exemption list; the sweep's
  digests and `cargo test` pins are unchanged.
- **Met:** `rules.sh` has no allow-list of files or lines and passes; not met if a breach is
  skipped by name rather than fixed.
