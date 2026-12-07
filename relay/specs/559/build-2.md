# #559 build-2, build-3 and build-4: main's mutants sample (each step has this same brief)

You run part of main's mutants sample and commit what it found. Every mutant takes 2–3 minutes,
so the step is mostly waiting on one command. `spec.md`'s "The mutants method" says why the
run takes this shape. The tools are written and tested: don't change them unless they fail.

## Do

1. Make a worktree of the control (`main` at `9632c05`, not the branch), with its own build:

   ```
   git worktree add /tmp/main 9632c05
   ```

2. Run the sample's pending mutants for 70 minutes, in one call in the background, and wait for
   it to finish (it re-invokes you). Don't poll it.

   ```
   relay/specs/559/mutants.sh main 4200 /tmp/main/engine
   ```

   It builds the worktree's tests (a few minutes the first time), runs every test on each
   mutant, and appends each finished mutant to `relay/specs/559/mutants/main.jsonl`. It skips
   the mutants already there, so each step carries on where the last one stopped. If it
   prints "every mutant of the sample is in mutants/main.jsonl", the sample is done: go to 3.

3. Write the matrix: `python3 relay/specs/559/mutants.py matrix main > relay/specs/559/matrix-main.md`.

4. Commit `mutants/main.jsonl` and `matrix-main.md`, and push.

## Done

`mutants/main.jsonl` holds more records than when you started, committed. Your summary says how
many of the sample's 100 are done, and the caught, missed and timed-out counts, from
`matrix-main.md`'s first table.

If a record has `outcome` other than caught, missed, timeout or unviable, or a caught mutant
has no `killers`, the log parser missed a line. Fix the regex in `mutants.py` (`FAIL`), say so
in your summary, and run `mutants.py record` again on the run's output folder.
