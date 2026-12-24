# #554 notes

## spec → builders
- The sketch's `k("NAME", default)` reads `SK="NAME=value"` from the environment. The start is `SK="LEARN=5 REST=10"`; every other default is the start's.
- Routes set while a world founds its civs (`civs::found` calls `markets::go`) outlive a switch to `trade: false`: a harness that clones the pick and turns trade off must have `go` clear them, as the sketch does.
- `Config` is built field by field in `cli/src/retro.rs`; `Market` in `markets::raise` and `stage::open_market`.
- `sketch-gap.rs` prints each market's ware prices and its neighbours' distances on main: it needs no diff.
- Main's `bench` reads 19.8 ms a turn here; `probe.md` has the sketch's.
