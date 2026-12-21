# #549 build-3: the bench (AC3)

`sansfiat bench --size large 8 --after 50`, five times each, alternating F then the branch, in one
session on this runner. F is `929b84a` (the turn before #156), built in its own worktree at `/tmp/f`
with its own target dir (`CARGO_TARGET_DIR=/tmp/f-target`). The branch is `relay/549` after build-3's
commit, `engine/target/release/sansfiat`. The number is ms a turn past the pick, the 50-turn mean.

| run | F (ms a turn) | branch (ms a turn) |
|---|---|---|
| 1 | 54.614 | 22.652 |
| 2 | 54.725 | 22.743 |
| 3 | 54.668 | 23.300 |
| 4 | 54.527 | 22.480 |
| 5 | 54.830 | 22.865 |
| **mean** | 54.673 | 22.808 |
| **median** | 54.668 | 22.743 |

Ratio of the medians: 22.743 / 54.668 = **0.416**. Ratio of the means: 22.808 / 54.673 = 0.417.

The bound is at most 0.45 (AC3), so **met**. The spec-review measured main at 0.556 of F and the guard alone at
0.490 on this runner (`bench.md`); the branch's jobs table, the turn and the sowers index give 0.416.
