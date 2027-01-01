# #549 notes

## spec → next designer
- With the guard and the sowers index, large 8's turn is `go` (the festival search, 8.7 ms on the
  spec's runner) before `move` (about 5 ms, inferred: 9.5 ms with the guard, less the 4.3 ms the index saved on the bench). `go` is the next place a turn gets cheaper.
- `eat` grew 1 ms between Y and the M5 retro and is 2.1 ms on main, still not read.
- `prof.rs` (`relay/retro/m5/architecture/prof.rs`) still builds against main as
  `core/examples/prof.rs`. `perf` can't open events on the runner.

## review → next designer
- A pack animal changes `Actor::carry` alone: the line, the pay, the walk to a festival and both kinds'
  packs (`units::cap_of`) read it. The ring (`line::ring`) has no army in it, so it stays the base.
- A new job is a `Job` variant and a row in `defs` in `jobs::jobs`. It gives up `d` to the dig job as
  the others do; the gathering base (`1 - f`) is where its own share comes out.
- `Civ.levied` and `World.settle_levied` are one tally in two places, the last capital-or-settlement
  choice in the levy. One tally on the store would remove it.
