# #743 judge

The piece changes no game code: `git diff --stat origin/main...HEAD -- engine` is empty, and main has not moved since QA.
`sweep --judge` on the branch is main's sweep, byte for byte, so no sweep was run and `judge --compare` would print zero moves.

**Verdict: not shown.** The piece's question is the grader, not a score; no score moves, and none is claimed to.

| Score | main | branch | floor |
|---|---|---|---|
| Standing | = | = | n/a (same engine) |
| doubt | = | = | n/a |
| decisions | = | = | n/a |
| motion | = | = | n/a |
| health | in band | in band | |

The piece's own numbers (the grader on the base, the merge, the planner fix, #647, #648 and the decoys) are in
`calibration.md` and `qa/runs.md`.
