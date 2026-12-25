# #554 notes

## spec → builders
- The sketch's `k("NAME", default)` reads `SK="NAME=value"` from the environment. The start is `SK="LEARN=5 REST=10"`; every other default is the start's.
- Set the control before world creation. Cloning a trade-on pick and clearing routes later diverges from main (spec-review.md).
- `Config` is built field by field in `cli/src/retro.rs`; `Market` in `markets::raise` and `stage::open_market`.
- `sketch-gap.rs` prints each market's ware prices and its neighbours' distances on main: it needs no diff.
- Main's `bench` reads 19.8 ms a turn here; `probe.md` has the sketch's.

## build-2 → builders
- Readings and what the page reads are in `job.md`. Churn and hunger are the glaze's first questions.
- `engine/AGENTS.md` has 34 bytes spare.
