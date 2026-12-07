# #559 build-6: the cull by the matrix and the floor (kiln)

You remove the test files that catch nothing the others don't, and check that the branch still
catches every mutant of main's floor. build-7 measures the answer after you. Keep the clay's shape:
`core/tests/properties.rs` stays. If a step here finds a property failing or too slow, make the
smallest fix that works and record it as a decision. `spec.md`'s "The mutants method" says how
the tools work. Never run them in the checkout you edit: use a worktree.

## Do

1. **Finish main's sample.** If `mutants/main.jsonl` holds fewer than the sample's 100, run the
   rest first, as `build-2.md` says, for at most 30 minutes:
   `relay/specs/559/mutants.sh main 1800 /tmp/main/engine`, with `/tmp/main` a worktree of
   `9632c05`. What's still missing after that stays missing. Say how many in `answer.md`.
   Then write `matrix-main.md` again.

2. **The matrix cull.** Read the matrix with build-5's removals already gone:
   `mutants.py matrix main --gone engine`, run from the repo root, sets aside every test the
   branch no longer has, so a file build-5 cut down counts as it is now. Its first table's
   "Caught by a test outside the pins" row is the floor the branch already holds. If that row
   is below the plain matrix's, build-5 lost a mutant: put back the smallest removed test that
   caught it, and note it in `culled.md`. A file whose "Alone (pins aside)" is 0 is a
   candidate. Take candidates one at a time, slowest first (`timing-main.md`), and check them
   together with `--drop a,b,…` (binary names, as the table prints them). A set of candidates
   can each be redundant only because of the others, and `--drop` shows what the set loses. A
   candidate goes when:
   - the drop loses nothing, and
   - reading finds no promise in it that the design makes or a player meets which no mutant
     of the sample reaches. Where reading finds one, the file stays, with that promise named
     in `culled.md`.

   Add a section to `culled.md`: each candidate, gone or kept, and why. `properties.rs`, the
   stage tests and the pins are not candidates (spec decisions 4 and 6).

3. **The floor on the branch.** Commit, then make a worktree of the branch's head. From
   `mutants/main.jsonl`, list the caught mutants whose every killer outside the pins was
   removed or changed by build-5 or here. A changed killer is a test whose body changed in
   `git diff 9632c05 -- engine/core/tests engine/cli/tests`. Run just those on the branch
   worktree, every test, into `mutants/branch.jsonl`. `mutants.sh` runs the whole pending
   sample, so run cargo-mutants directly with `-F` on the list, as `mutants.sh` does, then
   `mutants.py record branch`. Each one must come out caught by a test outside the pins. For a
   mutant that isn't, put back the smallest removed test that caught it on main, run it again,
   and note it in `culled.md`.

## Done

`culled.md`'s matrix section and `mutants/branch.jsonl` are committed, and `matrix-main.md`
is up to date. The floor holds: every mutant listed in step 3 is caught on the branch.
`engine/check.sh` passes once, before you finish. Your summary lists the files that went and
the count of floor mutants re-run.
