# #558 checks

## Goal
A change that breaks the code's dependency rules fails the checks, and the failure names the rule it breaks: `data/` depends on nothing; `judge*.rs` and `inspect.rs` read the world and never change it; the page draws from the view model; the CLI and the page are front ends over `core`.
- **Step:** build-1.
- **Page:** none: the piece changes no game behaviour (Play: none). The page scripts in `check.sh` (`www/play/all.mjs`) still pass.
- **Support:** each of the four plants in `relay/specs/558/plants.md` fails `engine/check.sh` with `rule 4.N`.
- **Met:** four plants, four failures each naming its rule. Not met: a plant passes, or fails without the rule's number.

## AC1
`engine/check.sh` passes on main.
- **Step:** build-1.
- **Page:** none.
- **Support:** `engine/check.sh` run whole on the branch (which is main plus this piece) exits 0; CI green.
- **Met:** exit 0. Not met: any rule fires on unplanted code.

## AC2
A planted breach of each rule fails `engine/check.sh`, and the message names the rule.
- **Step:** build-1.
- **Page:** none.
- **Support:** `relay/specs/558/plants.md`: for each rule, the line planted (file and text), the command (`engine/check-deps.sh`, then `engine/check.sh` stopping at it), the exit code and the message, then the plant reverted. Plants: 4.1 `use crate::world::World;` in `core/src/data/game.rs`; 4.2 a `fn f(w: &mut World)` in `core/src/judge_goods.rs`; 4.3 `sim.view()` in `www/map/view.js`; 4.4 a `w.clans.clear()` in non-test code in `cli/src/run.rs`. The review plants one of its own choosing.
- **Met:** each exits non-zero with `rule 4.N` and the file and line. Not met: a plant passes or the message lacks the rule.

## AC3
The rules are numbered in `docs/architecture.md`.
- **Step:** build-1.
- **Page:** none.
- **Support:** `docs/architecture.md` section 4 lists 4.1–4.4, and the check's messages use those numbers and words.
- **Met:** the doc's numbers match the messages. Not met: unnumbered, or the numbers differ.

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
- **Support:** `relay/specs/558/breaches.md` lists every hit the script found on main before any fix, and for each the root fix (commit) or the rule narrowed in the doc with its reason. The spec's read found none.
- **Met:** every hit accounted for, and `check.sh` passes without an allow-list of files. Not met: a hit silenced by excluding its file with no doc line.
