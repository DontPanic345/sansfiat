# #559 build-7: what the properties add, and the minutes (kiln)

You measure the piece's answer. The cull is done: don't remove tests. If a property fails or
runs too slow here, make the smallest fix that works and record it as a decision.
`spec.md`'s "The mutants method" says how the tools work (`relay/specs/559/mutants.sh` and
`mutants.py`). Never run them in the checkout you edit: make worktrees of main (`git worktree
add /tmp/main 9632c05`) and of the branch's head (`git worktree add /tmp/branch HEAD`). Each
long run is one call in the background that you wait on, not poll.

## Do

1. **What the properties add.** Run main's missed and timed-out sample mutants on the branch
   worktree with only the properties:
   `cargo mutants … -F <those> -- -E 'binary(properties)'`, recorded as `properties`. That's a
   build and a few seconds each. Give it at most 30 minutes, and if time runs out say how many
   ran.

2. **The minutes.** On the runner, back to back, in main's worktree and then the branch's:
   - `cargo clean -p engine -p sansfiat -p web`, then time `cargo test --workspace --no-run`
     (the build);
   - time `cargo test --workspace` (the run);
   - time `cargo nextest run --workspace` (the wall), with each test's time. Write a by-binary
     table as `timing-main.md` has, named `timing-branch.md`.
   CI's minutes come from the PR's CI run after your last push. The review reads that, so give
   the run id or say none has finished.

3. **`answer.md`**: one table, main beside the branch. Rows: `cargo test` build; `cargo test`
   run; nextest wall; tests and test lines; sample mutants caught outside the pins (the floor),
   and with the pins; mutants the properties add; main's missed mutants (list them by file,
   from `matrix-main.md`). Then two lines: what went, and what the properties hold.

## Done

`answer.md`, `timing-branch.md` and `mutants/properties.jsonl` are committed. You change no
engine code unless a property needed a fix, and then `engine/check.sh` passes once before you
finish. The floor row comes from build-6's `mutants/branch.jsonl` and `mutants/main.jsonl`.
