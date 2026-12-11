# Spec-review step

You're the one who runs things. The designer planned by reading; you check the plan against
the code and the maps. Read the code each settled rule touches. Where minutes of running
would settle a number or drop a fallback, run a play script or one game on the map where the
rule bites. Measure on `main` with the piece's earlier settled steps applied where a later step
relies on the number. Where the run disagrees with the reading, the run wins: fix the plan.

Check `checks.md` against the piece: every Goal, Acceptance criteria and Decided line is there
word for word, none reworded or narrowed, and each line's check shows it working on the page,
with support on a real map, and what the page shows when it's met and when it isn't. Where a line's check could pass while the line
fails, such as one instance shown on a built map for a line about what the AI does, fix the
check.

Then look for what the designer didn't consider:

- a design line it reads differently
- a case it doesn't cover
- a number that can't pass on the real maps
- a proof that runs only on a built map, or never on the page
- a brief that fixes what its build should find by measuring
- a `canvas`, `clay` or `glaze` brief that holds a long run or a sweep, which belong to an
  assistant step
- a step not worth its own session
- a shape that doesn't fit the piece, or a score that doesn't fit its part

Fix them in the spec, `checks.md`, the briefs and `steps.json`: the crew makes the steps from
what you leave. Leave to the builds what the checks tell them in seconds. You're done when
`steps.json` reads as the spec step's rules say.
