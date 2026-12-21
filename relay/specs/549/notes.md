# #549 notes

## spec → next designer
- With the guard and the sowers index, large 8's turn is `go` (the festival search, 8.7 ms on the
  spec's runner) before `move` (about 5 ms, inferred: 9.5 ms with the guard, less the 4.3 ms the index saved on the bench). `go` is the next place a turn gets cheaper.
- `eat` grew 1 ms between Y and the M5 retro and is 2.1 ms on main, still not read.
- `prof.rs` (`relay/retro/m5/architecture/prof.rs`) still builds against main as
  `core/examples/prof.rs`. `perf` can't open events on the runner.
